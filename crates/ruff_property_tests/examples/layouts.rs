use std::collections::{BTreeMap, HashSet};
use std::io::{self, BufRead, Write};

use anyhow::{Context, Result, ensure};
use proptest::prelude::{ProptestConfig, RngExt};
use proptest::test_runner::{RngSeed, TestRunner};
use rayon::prelude::*;
use ruff_python_ast::comparable::ComparableStmt;
use ruff_python_ast::token::{Tokens, parenthesized_range};
use ruff_python_ast::visitor::source_order::{SourceOrderVisitor, TraversalSignal};
use ruff_python_ast::{AnyNodeRef, Stmt};
use ruff_python_parser::parse_module;
use ruff_text_size::{Ranged, TextRange};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Seed {
    origin: String,
    source: String,
}

#[derive(Serialize)]
struct Case<'a> {
    origin: &'a str,
    family: &'a str,
    attempt: u32,
    /// The operand's UTF-8 byte range in the seed, including existing grouping parentheses.
    child_range: [usize; 2],
    layout: Layout,
    source: String,
}

#[derive(Clone, Copy)]
struct Site {
    seed: usize,
    parent: TextRange,
    child: TextRange,
}

/// Expression boundaries indexed by ancestor kinds, operand kind, and contact with enclosing edges.
struct Sites<'a> {
    seed: usize,
    tokens: &'a Tokens,
    ancestors: Vec<AnyNodeRef<'a>>,
    families: BTreeMap<String, Vec<Site>>,
}

impl<'a> SourceOrderVisitor<'a> for Sites<'a> {
    fn enter_node(&mut self, node: AnyNodeRef<'a>) -> TraversalSignal {
        if let Some(expr) = node.as_expr_ref()
            && let Some(&immediate) = self.ancestors.last()
            && let Some(parent) = self
                .ancestors
                .iter()
                .rev()
                .find(|node| node.is_expression() || node.is_statement())
            && let Some(statement) = self.ancestors.iter().rev().find(|node| node.is_statement())
        {
            let child =
                parenthesized_range(expr, immediate, self.tokens).unwrap_or_else(|| node.range());
            if parent.range().contains_range(child) {
                let family = format!(
                    "{:?}/{:?}/{:?}/{}:{}/{:?}",
                    statement.kind(),
                    parent.kind(),
                    immediate.kind(),
                    child.start() == parent.start(),
                    child.end() == parent.end(),
                    node.kind()
                );
                self.families.entry(family).or_default().push(Site {
                    seed: self.seed,
                    parent: parent.range(),
                    child,
                });
            }
        }
        self.ancestors.push(node);
        TraversalSignal::Traverse
    }

    fn leave_node(&mut self, _node: AnyNodeRef<'a>) {
        self.ancestors.pop();
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
enum Placement {
    Before,
    InsideStart,
    InsideEnd,
    After,
}

/// A layout change that varies grouping and trivia independently at an expression boundary.
#[derive(Clone, Copy, Debug, Serialize)]
struct Layout {
    parenthesize_parent: bool,
    child_parentheses: usize,
    placement: Placement,
    gap: &'static str,
}

impl Layout {
    fn all() -> Vec<Self> {
        let mut layouts = Vec::new();
        for parenthesize_parent in [false, true] {
            for child_parentheses in 0..=2 {
                for placement in [
                    Placement::Before,
                    Placement::InsideStart,
                    Placement::InsideEnd,
                    Placement::After,
                ] {
                    for gap in [
                        "\n    ",
                        "  # marker\n    ",
                        "\n    # marker\n    ",
                        " \\\n    ",
                        "  # marker\r\n    ",
                    ] {
                        layouts.push(Self {
                            parenthesize_parent,
                            child_parentheses,
                            placement,
                            gap,
                        });
                    }
                }
            }
        }
        layouts
    }

    fn apply(self, source: &str, site: Site) -> String {
        let open = "(".repeat(self.child_parentheses);
        let close = ")".repeat(self.child_parentheses);
        let child = &source[site.child];
        let gap = self.gap;
        let child = match self.placement {
            Placement::Before => format!("{gap}{open}{child}{close}"),
            Placement::InsideStart => format!("{open}{gap}{child}{close}"),
            Placement::InsideEnd => format!("{open}{child}{gap}{close}"),
            Placement::After => format!("{open}{child}{close}{gap}"),
        };
        let mut parent = format!(
            "{}{child}{}",
            &source[TextRange::new(site.parent.start(), site.child.start())],
            &source[TextRange::new(site.child.end(), site.parent.end())],
        );
        if self.parenthesize_parent {
            parent = format!("({parent})");
        }
        let mut result = source.to_owned();
        result.replace_range(std::ops::Range::<usize>::from(site.parent), &parent);
        result
    }
}

fn same_ast(left: &[Stmt], right: &[Stmt]) -> bool {
    left.iter()
        .map(ComparableStmt::from)
        .eq(right.iter().map(ComparableStmt::from))
}

fn sites(seed: usize, source: &str) -> BTreeMap<String, Vec<Site>> {
    let Ok(parsed) = parse_module(source) else {
        return BTreeMap::new();
    };
    let mut visitor = Sites {
        seed,
        tokens: parsed.tokens(),
        ancestors: Vec::new(),
        families: BTreeMap::new(),
    };
    visitor.visit_body(parsed.suite());
    visitor.families
}

fn search<'a>(
    family: &'a str,
    sites: &[Site],
    seeds: &'a [Seed],
    config: &ProptestConfig,
) -> Result<Vec<Case<'a>>> {
    let layouts = Layout::all();
    let mut runner = TestRunner::new(config.clone());
    let mut seen = HashSet::new();
    let mut cases = Vec::new();
    for attempt in 0..config.cases {
        // Cycle through every layout before repeating one.
        let layout = layouts[attempt as usize % layouts.len()];
        let site = sites[runner.rng().random_range(0..sites.len())];
        let seed = &seeds[site.seed];
        let source = layout.apply(&seed.source, site);
        let Ok(after) = parse_module(&source) else {
            continue;
        };
        let before = parse_module(&seed.source)?;
        if !same_ast(before.suite(), after.suite()) || !seen.insert(source.clone()) {
            continue;
        }
        cases.push(Case {
            origin: &seed.origin,
            family,
            attempt,
            child_range: [site.child.start().to_usize(), site.child.end().to_usize()],
            layout,
            source,
        });
    }
    Ok(cases)
}

fn main() -> Result<()> {
    let mut config = ProptestConfig::default();
    if config.rng_seed == RngSeed::Random {
        config.rng_seed = RngSeed::Fixed(0);
    }
    ensure!(config.cases > 0, "PROPTEST_CASES must be positive");
    let mut seeds = Vec::new();
    let mut seen = HashSet::new();
    for (index, line) in io::stdin().lock().lines().enumerate() {
        let seed: Seed = serde_json::from_str(&line?)
            .with_context(|| format!("Invalid seed at input line {}", index + 1))?;
        if !seed.source.is_empty() && seed.source.len() <= 8192 && seen.insert(seed.source.clone())
        {
            seeds.push(seed);
        }
    }
    let mut families: BTreeMap<String, Vec<Site>> = BTreeMap::new();
    for (index, seed) in seeds.iter().enumerate() {
        for (family, sites) in sites(index, &seed.source) {
            families.entry(family).or_default().extend(sites);
        }
    }
    ensure!(!families.is_empty(), "No parseable expression boundaries");
    writeln!(
        io::stderr().lock(),
        "{} unique seeds, {} boundary families, {} attempts per family, seed {}",
        seeds.len(),
        families.len(),
        config.cases,
        config.rng_seed
    )?;
    let families: Vec<_> = families.iter().collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for batch in families.chunks(32) {
        let reports: Vec<_> = batch
            .par_iter()
            .map(|(family, sites)| search(family, sites, &seeds, &config))
            .collect();
        for ((family, sites), report) in batch.iter().zip(reports) {
            let cases = report?;
            writeln!(
                io::stderr().lock(),
                "{family}: {} sites, {} accepted",
                sites.len(),
                cases.len()
            )?;
            for case in cases {
                serde_json::to_writer(&mut out, &case)?;
                writeln!(out)?;
            }
        }
        out.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::{Context, Result};

    use super::{Layout, same_ast, sites};
    use ruff_python_parser::parse_module;

    #[test]
    fn comments_cross_grouping_boundaries() -> Result<()> {
        for expression in [
            "yield value",
            "yield from value",
            "await value",
            "not value",
            "-value",
        ] {
            let prefix = if expression.starts_with("await") {
                "async "
            } else {
                ""
            };
            let source = format!("{prefix}def f():\n    result = {expression}\n");
            let parsed = parse_module(&source)?;
            let (prefix, _) = expression.rsplit_once("value").context("Missing operand")?;
            let expected = format!("({prefix}  # marker\n    (value))");
            let found = sites(0, &source).into_values().flatten().any(|site| {
                Layout::all().into_iter().any(|layout| {
                    let candidate = layout.apply(&source, site);
                    candidate.contains(&expected)
                        && parse_module(&candidate)
                            .is_ok_and(|after| same_ast(parsed.suite(), after.suite()))
                })
            });
            assert!(found, "No boundary mutation for {expression}");
        }
        Ok(())
    }

    #[test]
    fn call_delimiters_are_not_operand_parentheses() {
        let source = "f(π)\n";
        let sites = sites(0, source);
        let sites: Vec<_> = sites
            .iter()
            .filter(|(family, _)| family.starts_with("StmtExpr/ExprCall/"))
            .flat_map(|(_, sites)| sites)
            .collect();
        assert!(sites.iter().any(|site| &source[site.child] == "π"));
        assert!(sites.iter().all(|site| &source[site.child] != "(π)"));
    }

    #[test]
    fn existing_grouping_is_included() {
        let source = "x = -(π + value)\n";
        let sites = sites(0, source);
        let sites: Vec<_> = sites
            .iter()
            .filter(|(family, _)| family.starts_with("StmtAssign/ExprUnaryOp/"))
            .flat_map(|(_, sites)| sites)
            .collect();
        assert_eq!(sites.len(), 1);
        assert_eq!(&source[sites[0].child], "(π + value)");
    }

    #[test]
    fn expression_roles_have_separate_budgets() {
        for (source, prefix) in [
            ("result = call(value)\n", "StmtAssign/ExprCall/"),
            ("result = value\n", "StmtAssign/StmtAssign/"),
        ] {
            let sites = sites(0, source);
            let families: Vec<_> = sites
                .keys()
                .filter(|family| family.starts_with(prefix))
                .collect();
            assert_eq!(families.len(), 2, "Roles share a budget in {source}");
        }
    }
}
