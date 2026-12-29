use ruff_diagnostics::Applicability;
use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::token::parenthesized_range;
use ruff_python_ast::{Expr, ExprCall};
use ruff_python_semantic::Modules;
use ruff_text_size::{Ranged, TextRange};

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::{Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for the use of `.digest().hex()` on a hashlib hash, like `sha512`.
///
/// ## Why is this bad?
/// When generating a hex digest from a hash, it's preferable to use the
/// `.hexdigest()` method, rather than calling `.digest()` and then `.hex()`,
/// as the former is more concise and readable.
///
/// ## Example
/// ```python
/// from hashlib import sha512
///
/// hashed = sha512(b"some data").digest().hex()
/// ```
///
/// Use instead:
/// ```python
/// from hashlib import sha512
///
/// hashed = sha512(b"some data").hexdigest()
/// ```
///
/// ## Fix availability
/// The fix is available only when `.digest()` takes no arguments.
/// Ruff omits the fix in string annotations with escapes or implicit concatenation
/// because source offsets may be unreliable.
///
/// ## Fix safety
/// The fix is unsafe if removing `.hex()` would delete a comment.
///
/// ## References
/// - [Python documentation: `hashlib`](https://docs.python.org/3/library/hashlib.html)
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.5.0", category = Category::Complexity)]
pub(crate) struct HashlibDigestHex;

impl Violation for HashlibDigestHex {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        "Use of hashlib's `.digest().hex()`".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        Some("Replace with `.hexdigest()`".to_string())
    }
}

/// FURB181
pub(crate) fn hashlib_digest_hex(checker: &Checker, call: &ExprCall) {
    if !checker.semantic().seen_module(Modules::HASHLIB) {
        return;
    }

    if !call.arguments.is_empty() {
        return;
    }

    let Expr::Attribute(hex) = call.func.as_ref() else {
        return;
    };

    if hex.attr.as_str() != "hex" {
        return;
    }

    let Expr::Call(ExprCall {
        func, arguments, ..
    }) = hex.value.as_ref()
    else {
        return;
    };

    let Expr::Attribute(digest) = func.as_ref() else {
        return;
    };

    if digest.attr.as_str() != "digest" {
        return;
    }

    let Expr::Call(ExprCall { func, .. }) = digest.value.as_ref() else {
        return;
    };

    if checker
        .semantic()
        .resolve_qualified_name(func)
        .is_some_and(|qualified_name| {
            matches!(
                qualified_name.segments(),
                [
                    "hashlib",
                    "md5"
                        | "sha1"
                        | "sha224"
                        | "sha256"
                        | "sha384"
                        | "sha512"
                        | "blake2b"
                        | "blake2s"
                        | "sha3_224"
                        | "sha3_256"
                        | "sha3_384"
                        | "sha3_512"
                        | "shake_128"
                        | "shake_256"
                ]
            )
        })
    {
        let mut diagnostic = checker.report_diagnostic(HashlibDigestHex, call.range());
        if arguments.is_empty() && !checker.semantic().in_complex_string_type_definition() {
            let tokens = checker.tokens();
            let digest_end = parenthesized_range(hex.value.as_ref().into(), hex.into(), tokens)
                .unwrap_or(hex.value.range())
                .end();

            // In `(hash.digest().hex)()`, delete the argument list separately to keep the parentheses.
            let (suffix, hex_arguments_range) = if let Some(group) =
                parenthesized_range(call.func.as_ref().into(), call.into(), tokens)
            {
                (
                    TextRange::new(digest_end, hex.end()),
                    Some(TextRange::new(group.end(), call.end())),
                )
            } else {
                (TextRange::new(digest_end, call.end()), None)
            };

            // File-level comment ranges omit comments inside string annotations.
            let deletions = std::iter::once(suffix).chain(hex_arguments_range);
            let applicability = if deletions.clone().any(|range| {
                tokens
                    .in_range(range)
                    .iter()
                    .any(|token| token.kind().is_comment())
            }) {
                Applicability::Unsafe
            } else {
                Applicability::Safe
            };

            diagnostic.set_fix(Fix::applicable_edits(
                Edit::range_replacement("hexdigest".to_string(), digest.attr.range()),
                deletions.map(Edit::range_deletion),
                applicability,
            ));
        }
    }
}
