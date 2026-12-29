use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{self as ast, comparable::ComparableExpr, token::parenthesized_range};
use ruff_source_file::LineRanges;
use ruff_text_size::{Ranged, TextRange};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::snippet::SourceCodeSnippet;
use crate::{Applicability, Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for redundant `Final[Literal[...]]` annotations.
///
/// ## Why is this bad?
/// All constant variables annotated as `Final` are understood as implicitly
/// having `Literal` types by a type checker. As such, a `Final[Literal[...]]`
/// annotation can often be replaced with a bare `Final`, annotation, which
/// will have the same meaning to the type checker while being more concise and
/// more readable.
///
/// ## Example
///
/// ```pyi
/// from typing import Final, Literal
///
/// x: Final[Literal[42]]
/// y: Final[Literal[42]] = 42
/// ```
///
/// Use instead:
/// ```pyi
/// from typing import Final, Literal
///
/// x: Final = 42
/// y: Final = 42
/// ```
///
/// ## Fix safety
/// The fix is marked as unsafe if removing the subscript would delete comments.
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.8.0", category = Category::Complexity)]
pub(crate) struct RedundantFinalLiteral {
    literal: SourceCodeSnippet,
}

impl Violation for RedundantFinalLiteral {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        let RedundantFinalLiteral { literal } = self;
        format!(
            "`Final[Literal[{literal}]]` can be replaced with a bare `Final`",
            literal = literal.truncated_display()
        )
    }

    fn fix_title(&self) -> Option<String> {
        Some("Replace with `Final`".to_string())
    }
}

/// PYI064
pub(crate) fn redundant_final_literal(checker: &Checker, ann_assign: &ast::StmtAnnAssign) {
    if !checker.semantic().seen_typing() {
        return;
    }

    let ast::StmtAnnAssign {
        value: assign_value,
        annotation,
        ..
    } = ann_assign;

    let ast::Expr::Subscript(annotation) = &**annotation else {
        return;
    };

    // Ensure it is `Final[Literal[...]]`.
    let ast::Expr::Subscript(ast::ExprSubscript {
        value,
        slice: literal,
        ..
    }) = &*annotation.slice
    else {
        return;
    };
    if !checker.semantic().match_typing_expr(value, "Literal") {
        return;
    }

    // Discards tuples like `Literal[1, 2, 3]` and complex literals like `Literal[{1, 2}]`.
    let Some(literal_value) = literal.as_literal_expr() else {
        return;
    };

    let literal_source = checker.locator().slice(literal_value);
    let mut diagnostic = checker.report_diagnostic(
        RedundantFinalLiteral {
            literal: SourceCodeSnippet::from_str(literal_source),
        },
        ann_assign.range(),
    );

    // The literal value and the assignment value being different doesn't make sense, so we skip
    // fixing in that case.
    if let Some(assign_value) = assign_value
        && ComparableExpr::from(assign_value) != ComparableExpr::from(literal)
    {
        return;
    }

    // Keep any parentheses around `Final` itself, as in `(Final)[Literal[42]]`.
    let final_range = parenthesized_range(
        (&annotation.value).into(),
        annotation.into(),
        checker.tokens(),
    )
    .unwrap_or_else(|| annotation.value.range());
    let deletion = TextRange::new(final_range.end(), annotation.end());
    let removes_comments = checker
        .comment_ranges()
        .comments_in_range(deletion)
        .iter()
        .any(|comment| assign_value.is_some() || !literal.range().contains_range(*comment));
    let applicability = if removes_comments {
        Applicability::Unsafe
    } else {
        Applicability::Safe
    };

    let assignment = assign_value.is_none().then(|| {
        // Multiline string concatenation needs grouping outside the subscript.
        let content = if literal_value.is_implicit_concatenated()
            && checker.locator().contains_line_break(literal.range())
        {
            format!(" = ({literal_source})")
        } else {
            format!(" = {literal_source}")
        };
        Edit::insertion(content, ann_assign.end())
    });
    diagnostic.set_fix(Fix::applicable_edits(
        Edit::range_deletion(deletion),
        assignment,
        applicability,
    ));
}
