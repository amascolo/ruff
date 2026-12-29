use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, Expr, Keyword};
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{AlwaysFixableViolation, Fix};

use crate::rules::flake8_comprehensions::fixes;

use crate::rules::flake8_comprehensions::helpers;

/// ## What it does
/// Checks for unnecessary generators that can be rewritten as dict
/// comprehensions.
///
/// ## Why is this bad?
/// It is unnecessary to use `dict()` around a generator expression, since
/// there are equivalent comprehensions for these types. Using a
/// comprehension is clearer and more idiomatic.
///
/// ## Example
/// ```python
/// dict((x, f(x)) for x in foo)
/// ```
///
/// Use instead:
/// ```python
/// {x: f(x) for x in foo}
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe, as it may occasionally drop comments
/// when rewriting the call. In most cases, though, comments will be preserved.
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.61", category = Category::Complexity)]
pub(crate) struct UnnecessaryGeneratorDict;

impl AlwaysFixableViolation for UnnecessaryGeneratorDict {
    #[derive_message_formats]
    fn message(&self) -> String {
        "Unnecessary generator (rewrite as a dict comprehension)".to_string()
    }

    fn fix_title(&self) -> String {
        "Rewrite as a dict comprehension".to_string()
    }
}

/// C402 (`dict((x, y) for x, y in iterable)`)
pub(crate) fn unnecessary_generator_dict(
    checker: &Checker,
    expr: &Expr,
    func: &Expr,
    args: &[Expr],
    keywords: &[Keyword],
) {
    let Some(argument) =
        helpers::exactly_one_argument_with_matching_function("dict", func, args, keywords)
    else {
        return;
    };
    let Expr::Generator(generator) = argument else {
        return;
    };
    let Expr::Tuple(tuple) = &*generator.elt else {
        return;
    };
    if tuple.len() != 2 {
        return;
    }
    if tuple.iter().any(Expr::is_starred_expr) {
        return;
    }
    // Even where an async comprehension is legal, `dict()` can't consume an async generator.
    if is_async_generator(generator) {
        return;
    }
    let mut diagnostic = checker.report_diagnostic(UnnecessaryGeneratorDict, expr.range());
    diagnostic
        .try_set_fix(|| fixes::fix_unnecessary_generator_dict(expr, checker).map(Fix::unsafe_edit));
}

fn is_async_generator(generator: &ast::ExprGenerator) -> bool {
    let mut visitor = AsyncGeneratorVisitor::default();
    visitor.visit_expr(&generator.elt);
    for (index, clause) in generator.generators.iter().enumerate() {
        if clause.is_async {
            return true;
        }
        // The first iterable is evaluated in the enclosing scope.
        if index > 0 {
            visitor.visit_expr(&clause.iter);
        }
        visitor.visit_expr(&clause.target);
        for condition in &clause.ifs {
            visitor.visit_expr(condition);
        }
    }
    visitor.is_async
}

#[derive(Default)]
struct AsyncGeneratorVisitor {
    is_async: bool,
}

impl Visitor<'_> for AsyncGeneratorVisitor {
    fn visit_expr(&mut self, expr: &Expr) {
        if self.is_async {
            return;
        }
        match expr {
            Expr::Await(_) => self.is_async = true,
            Expr::Generator(nested) => {
                if let Some(first) = nested.generators.first() {
                    self.visit_expr(&first.iter);
                }
            }
            Expr::Lambda(lambda) => {
                if let Some(parameters) = &lambda.parameters {
                    self.visit_parameters(parameters);
                }
            }
            _ => visitor::walk_expr(self, expr),
        }
    }

    fn visit_comprehension(&mut self, clause: &ast::Comprehension) {
        if clause.is_async {
            self.is_async = true;
        } else {
            visitor::walk_comprehension(self, clause);
        }
    }
}
