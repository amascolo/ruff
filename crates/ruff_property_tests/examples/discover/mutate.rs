use proptest::prelude::RngExt;
use proptest::test_runner::TestRng;
use ruff_diagnostics::Edit;
use ruff_python_ast::helpers::is_compound_statement;
use ruff_python_ast::visitor::{Visitor, walk_expr, walk_stmt};
use ruff_python_ast::{Expr, Stmt};
use ruff_python_parser::parse_module;
use ruff_text_size::{Ranged, TextRange, TextSize};

pub(super) struct Sites {
    offsets: Vec<TextSize>,
    target: TextRange,
    spans: Vec<TextRange>,
    statement: Option<TextRange>,
}

impl<'a> Visitor<'a> for Sites {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if self.target.intersect(stmt.range()).is_some() {
            if !is_compound_statement(stmt) {
                self.statement = Some(stmt.range());
            }
            walk_stmt(self, stmt);
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        if self.target.intersect(expr.range()).is_some() {
            if !matches!(expr, Expr::Starred(_) | Expr::Slice(_)) {
                self.spans.push(expr.range());
            }
            walk_expr(self, expr);
        }
    }
}

impl Sites {
    pub(super) fn new(code: &str, target: TextRange) -> Option<Self> {
        let parsed = parse_module(code).ok()?;
        let mut sites = Self {
            target,
            spans: Vec::new(),
            statement: None,
            offsets: parsed
                .tokens()
                .iter()
                .filter(|t| !t.kind().is_trivia() && target.intersect(t.range()).is_some())
                .map(Ranged::end)
                .collect(),
        };
        sites.visit_body(parsed.suite());
        Some(sites)
    }

    pub(super) fn mutate(&self, code: &str, rng: &mut TestRng) -> Option<Edit> {
        let edit = if rng.random_ratio(1, 12) {
            Edit::insertion("# café\n".to_owned(), TextSize::ZERO)
        } else if let Some(range) = self.statement
            && rng.random_ratio(1, if self.spans.is_empty() { 2 } else { 8 })
        {
            let old = &code[range];
            let replacement = match rng.random_range(0..3) {
                0 => format!("{old}; pass"),
                1 => format!("pass; {old}"),
                _ => format!("if flag: {old}"),
            };
            Edit::range_replacement(replacement, range)
        } else if self.spans.is_empty() || rng.random_ratio(1, 4) {
            let at = if self.offsets.is_empty() {
                self.target.end()
            } else {
                self.offsets[rng.random_range(0..self.offsets.len())]
            };
            let gaps = ["  ", " \\\n    ", "\n    ", "  # witness\n    ", "\t"];
            Edit::insertion(gaps[rng.random_range(0..gaps.len())].to_owned(), at)
        } else {
            let range = self.spans[rng.random_range(0..self.spans.len())];
            let old = &code[range];
            let replacement = match rng.random_range(0..14) {
                0 => format!("({old})"),
                1 => format!("(\n    {old}\n)"),
                2 => format!("({old}  # witness\n)"),
                3 => format!("(  # witness\n    {old})"),
                4 => format!("(\\\n    {old})"),
                5 => format!("({old} if flag else other)"),
                6 => format!("(lambda: {old})"),
                7 => format!("(x := {old})"),
                8 => format!("({old},)"),
                9 => format!("(not {old})"),
                10 => format!("({old} for _ in items)"),
                11 => format!("f'{{{old}}}'"),
                12 => "1".to_owned(),
                _ => r#""héllo" "世界""#.to_owned(),
            };
            Edit::range_replacement(replacement, range)
        };
        (edit.content() != Some(&code[edit.range()])).then_some(edit)
    }
}
