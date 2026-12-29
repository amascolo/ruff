use ruff_diagnostics::Applicability;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::name::QualifiedName;
use ruff_python_ast::{self as ast, Expr, StringFlags};
use ruff_python_stdlib::open_mode::OpenMode;
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::edits::{Parentheses, remove_argument};
use crate::{AlwaysFixableViolation, Edit, Fix};

/// ## What it does
/// Checks for redundant `open` mode arguments.
///
/// ## Why is this bad?
/// Redundant `open` mode arguments are unnecessary and should be removed to
/// avoid confusion.
///
/// ## Example
/// ```python
/// with open("foo.txt", "r") as f:
///     ...
/// ```
///
/// Use instead:
/// ```python
/// with open("foo.txt") as f:
///     ...
/// ```
///
/// ## Fix safety
/// This fix is unsafe if it would delete comments.
///
/// ## References
/// - [Python documentation: `open`](https://docs.python.org/3/library/functions.html#open)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "v0.0.155", category = Category::Complexity)]
pub(crate) struct RedundantOpenModes {
    replacement: String,
}

impl AlwaysFixableViolation for RedundantOpenModes {
    #[derive_message_formats]
    fn message(&self) -> String {
        let RedundantOpenModes { replacement } = self;
        if replacement.is_empty() {
            "Unnecessary mode argument".to_string()
        } else {
            format!("Unnecessary modes, use `{replacement}`")
        }
    }

    fn fix_title(&self) -> String {
        let RedundantOpenModes { replacement } = self;
        if replacement.is_empty() {
            "Remove mode argument".to_string()
        } else {
            format!("Replace with `{replacement}`")
        }
    }
}

/// UP015
pub(crate) fn redundant_open_modes(
    checker: &Checker,
    call: &ast::ExprCall,
    qualified_name: &QualifiedName,
) {
    if !matches!(
        qualified_name.segments(),
        ["" | "builtins" | "aiofiles", "open"]
    ) {
        return;
    }

    // In complex string annotations, every node spans the entire annotation.
    if checker.semantic().in_complex_string_type_definition() {
        return;
    }

    let Some(mode_arg) = call.arguments.find_argument("mode", 1) else {
        return;
    };
    let Expr::StringLiteral(literal) = mode_arg.value() else {
        return;
    };
    let Ok(mode) = OpenMode::from_chars(literal.value.chars()) else {
        return;
    };
    let mut reduced = mode.reduce();
    // Removing the mode would shift subsequent positional arguments into the wrong parameters.
    if reduced.is_empty()
        && matches!(mode_arg, ast::ArgOrKeyword::Arg(_))
        && call.arguments.args.len() > 2
    {
        reduced = OpenMode::READ;
    }
    if reduced == mode {
        return;
    }

    let mut diagnostic = checker.report_diagnostic(
        RedundantOpenModes {
            replacement: reduced.to_string(),
        },
        literal.range(),
    );

    diagnostic.try_set_fix(|| {
        let edit = if reduced.is_empty() {
            remove_argument(
                &mode_arg,
                &call.arguments,
                Parentheses::Preserve,
                checker.locator().contents(),
                checker.tokens(),
            )?
        } else {
            let quote = if checker.semantic().in_interpolated_string()
                || checker.semantic().in_string_type_definition()
            {
                literal.value.first_literal_flags().quote_style()
            } else {
                checker.stylist().quote()
            };
            Edit::range_replacement(format!("{quote}{reduced}{quote}"), literal.range())
        };
        let applicability = if checker
            .tokens()
            .in_range(edit.range())
            .iter()
            .any(|token| token.kind().is_comment())
        {
            Applicability::Unsafe
        } else {
            Applicability::Safe
        };
        Ok(Fix::applicable_edit(edit, applicability))
    });
}
