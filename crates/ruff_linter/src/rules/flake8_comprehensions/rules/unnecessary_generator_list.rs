use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast as ast;
use ruff_python_ast::ExprGenerator;
use ruff_python_ast::comparable::ComparableExpr;
use ruff_python_ast::token::TokenKind;
use ruff_python_ast::token::parenthesized_range;
use ruff_python_ast::visitor::{self, Visitor};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{AlwaysFixableViolation, Edit, Fix};

use crate::rules::flake8_comprehensions::helpers;

/// ## What it does
/// Checks for unnecessary generators that can be rewritten as list
/// comprehensions (or with `list()` directly).
///
/// ## Why is this bad?
/// It is unnecessary to use `list()` around a generator expression, since
/// there are equivalent comprehensions for these types. Using a
/// comprehension is clearer and more idiomatic.
///
/// Further, if the comprehension can be removed entirely, as in the case of
/// `list(x for x in foo)`, it's better to use `list(foo)` directly, since it's
/// even more direct.
///
/// ## Example
/// ```python
/// list(f(x) for x in foo)
/// list(x for x in foo)
/// list((x for x in foo))
/// ```
///
/// Use instead:
/// ```python
/// [f(x) for x in foo]
/// list(foo)
/// list(foo)
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe, as it may occasionally drop comments
/// when rewriting the call. In most cases, though, comments will be preserved.
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.61", category = Category::Complexity)]
pub(crate) struct UnnecessaryGeneratorList {
    short_circuit: bool,
}

impl AlwaysFixableViolation for UnnecessaryGeneratorList {
    #[derive_message_formats]
    fn message(&self) -> String {
        if self.short_circuit {
            "Unnecessary generator (rewrite using `list()`)".to_string()
        } else {
            "Unnecessary generator (rewrite as a list comprehension)".to_string()
        }
    }

    fn fix_title(&self) -> String {
        if self.short_circuit {
            "Rewrite using `list()`".to_string()
        } else {
            "Rewrite as a list comprehension".to_string()
        }
    }
}

/// C400 (`list(generator)`)
pub(crate) fn unnecessary_generator_list(checker: &Checker, call: &ast::ExprCall) {
    let Some(argument) = helpers::exactly_one_argument_with_matching_function(
        "list",
        &call.func,
        &call.arguments.args,
        &call.arguments.keywords,
    ) else {
        return;
    };

    let ast::Expr::Generator(ExprGenerator {
        elt,
        generators,
        parenthesized,
        ..
    }) = argument
    else {
        return;
    };

    if !checker.semantic().has_builtin_binding("list") {
        return;
    }

    // `list` cannot consume an async generator. The first iterable runs in the enclosing scope.
    if requires_async(elt)
        || generators.iter().enumerate().any(|(index, generator)| {
            generator.is_async
                || (index > 0 && requires_async(&generator.iter))
                || requires_async(&generator.target)
                || generator.ifs.iter().any(requires_async)
        })
    {
        return;
    }

    // Short-circuit: given `list(x for x in y)`, generate `list(y)` (in lieu of `[x for x in y]`).
    if let [generator] = generators.as_slice() {
        if generator.ifs.is_empty() {
            if ComparableExpr::from(elt) == ComparableExpr::from(&generator.target) {
                let iterator = format!("list({})", checker.locator().slice(generator.iter.range()));
                let fix = Fix::unsafe_edit(Edit::range_replacement(iterator, call.range()));
                checker
                    .report_diagnostic(
                        UnnecessaryGeneratorList {
                            short_circuit: true,
                        },
                        call.range(),
                    )
                    .set_fix(fix);
                return;
            }
        }
    }

    // Convert `list(f(x) for x in y)` to `[f(x) for x in y]`.
    let mut diagnostic = checker.report_diagnostic(
        UnnecessaryGeneratorList {
            short_circuit: false,
        },
        call.range(),
    );
    let fix = {
        // Replace `list(` with `[`.
        let call_start = Edit::replacement(
            "[".to_string(),
            call.start(),
            call.arguments.start() + TextSize::from(1),
        );

        // Replace `)` with `]`.
        // Place `]` at argument's end or at trailing comma if present
        let after_arg_tokens = checker
            .tokens()
            .in_range(TextRange::new(argument.end(), call.end()));
        let right_bracket_loc = after_arg_tokens
            .iter()
            .find(|token| token.kind() == TokenKind::Comma)
            .map_or(call.arguments.end(), Ranged::end)
            - TextSize::from(1);
        let call_end = Edit::replacement("]".to_string(), right_bracket_loc, call.end());

        // Remove the inner parentheses, if the expression is a generator. The easiest way to do
        // this reliably is to use the printer.
        if *parenthesized {
            // The generator's range will include the innermost parentheses, but it could be
            // surrounded by additional parentheses.
            let range =
                parenthesized_range(argument.into(), (&call.arguments).into(), checker.tokens())
                    .unwrap_or(argument.range());

            // The generator always parenthesizes the expression; trim the parentheses.
            let generator = checker.generator().expr(argument);
            let generator = generator[1..generator.len() - 1].to_string();

            let replacement = Edit::range_replacement(generator, range);
            Fix::unsafe_edits(call_start, [call_end, replacement])
        } else {
            Fix::unsafe_edits(call_start, [call_end])
        }
    };
    diagnostic.set_fix(fix);
}

/// Returns whether evaluating this expression makes the enclosing generator asynchronous.
fn requires_async(expr: &ast::Expr) -> bool {
    let mut visitor = AsyncGeneratorVisitor::default();
    visitor.visit_expr(expr);
    visitor.is_async
}

#[derive(Default)]
struct AsyncGeneratorVisitor {
    is_async: bool,
}

impl Visitor<'_> for AsyncGeneratorVisitor {
    fn visit_expr(&mut self, expr: &ast::Expr) {
        if self.is_async {
            return;
        }
        match expr {
            ast::Expr::Await(_) => self.is_async = true,
            // A nested generator defers everything except its first iterable.
            ast::Expr::Generator(generator) => {
                if let Some(first) = generator.generators.first() {
                    self.visit_expr(&first.iter);
                }
            }
            _ => visitor::walk_expr(self, expr),
        }
    }

    fn visit_comprehension(&mut self, comprehension: &ast::Comprehension) {
        if comprehension.is_async {
            self.is_async = true;
        } else {
            visitor::walk_comprehension(self, comprehension);
        }
    }
}
