use proptest::prelude::RngExt;
use proptest::test_runner::TestRng;
use ruff_python_ast::helpers::is_compound_statement;
use ruff_python_ast::visitor::{Visitor, walk_expr, walk_stmt};
use ruff_python_ast::{Expr, Stmt};
use ruff_python_parser::parse_module;
use ruff_text_size::{Ranged, TextRange};

struct Sites {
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

pub(super) fn mutate(code: &str, target: TextRange, rng: &mut TestRng) -> Option<String> {
    let parsed = parse_module(code).ok()?;
    let mut sites = Sites {
        target,
        spans: Vec::new(),
        statement: None,
    };
    sites.visit_body(parsed.suite());
    let mut result = code.to_owned();
    if rng.random_ratio(1, 12) {
        result.insert_str(0, "# café\n");
    } else if let Some(range) = sites.statement
        && rng.random_ratio(1, if sites.spans.is_empty() { 2 } else { 8 })
    {
        let old = &code[range];
        let replacement = match rng.random_range(0..3) {
            0 => format!("{old}; pass"),
            1 => format!("pass; {old}"),
            _ => format!("if flag: {old}"),
        };
        result.replace_range(
            range.start().to_usize()..range.end().to_usize(),
            &replacement,
        );
    } else if sites.spans.is_empty() || rng.random_ratio(1, 4) {
        let offsets: Vec<_> = parsed
            .tokens()
            .iter()
            .filter(|t| !t.kind().is_trivia() && target.intersect(t.range()).is_some())
            .map(Ranged::end)
            .collect();
        let at = if offsets.is_empty() {
            target.end()
        } else {
            offsets[rng.random_range(0..offsets.len())]
        };
        let gaps = ["  ", " \\\n    ", "\n    ", "  # witness\n    ", "\t"];
        result.insert_str(at.to_usize(), gaps[rng.random_range(0..gaps.len())]);
    } else {
        let range = sites.spans[rng.random_range(0..sites.spans.len())];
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
        result.replace_range(
            range.start().to_usize()..range.end().to_usize(),
            &replacement,
        );
    }
    (result != code).then_some(result)
}
