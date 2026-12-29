use regex::Regex;
use ruff_python_ast::{self as ast, Expr, StringLike};
use std::sync::LazyLock;

use ruff_python_semantic::SemanticModel;
use ruff_text_size::{Ranged, TextRange};

static PASSWORD_CANDIDATE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(^|_)(?i)(pas+wo?r?d|pass(phrase)?|pwd|token|secrete?)($|_)").unwrap()
});

pub(super) fn string_literal(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::StringLiteral(ast::ExprStringLiteral { value, .. }) => Some(value.to_str()),
        _ => None,
    }
}

pub(super) fn matches_password_name(string: &str) -> bool {
    PASSWORD_CANDIDATE_REGEX.is_match(string)
}

pub(super) fn is_untyped_exception(type_: Option<&Expr>, semantic: &SemanticModel) -> bool {
    type_.is_none_or(|type_| {
        if let Expr::Tuple(ast::ExprTuple { elts, .. }) = &type_ {
            elts.iter().any(|type_| {
                semantic
                    .resolve_builtin_symbol(type_)
                    .is_some_and(|builtin| matches!(builtin, "Exception" | "BaseException"))
            })
        } else {
            semantic
                .resolve_builtin_symbol(type_)
                .is_some_and(|builtin| matches!(builtin, "Exception" | "BaseException"))
        }
    })
}

/// Check a plain string or each literal segment of an f-string.
/// Pass the segment's range, or the enclosing expression's range inside a complex annotation.
pub(super) fn check_string_literals(
    semantic: &SemanticModel,
    string: StringLike,
    mut check: impl FnMut(&str, TextRange),
) {
    match string {
        StringLike::String(literal) => check(literal.value.to_str(), string.range()),
        StringLike::FString(f_string) => {
            let range = |part_range| {
                if semantic.in_complex_string_type_definition() {
                    string.range()
                } else {
                    part_range
                }
            };
            for part in &f_string.value {
                match part {
                    ast::FStringPartRef::Literal(literal) => check(literal, range(literal.range())),
                    ast::FStringPartRef::FString(part) => {
                        for literal in part.elements.literals() {
                            check(literal, range(literal.range()));
                        }
                    }
                }
            }
        }
        StringLike::Bytes(_) => (),
        // TODO(dylan): decide whether to trigger here
        StringLike::TString(_) => (),
    }
}
