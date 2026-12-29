/*!
Utilities for constructing edits to Python source code.
*/

use ruff_python_ast::token::{TokenIterWithContext, Tokens};
use ruff_source_file::LineRanges;
use ruff_text_size::TextRange;

pub use self::call::unwrapped_call_argument;

mod call;

/// Returns whether an extracted expression needs parentheses for implicit line continuation.
///
/// Explicit continuations and newlines inside strings or nested delimiters don't count.
/// The range must start and end on token boundaries in the supplied source.
pub fn needs_line_continuation(range: TextRange, tokens: &Tokens, source: &str) -> bool {
    if !source.contains_line_break(range) {
        return false;
    }

    let mut iter = TokenIterWithContext::new(tokens.in_range(range));
    while let Some(token) = iter.next() {
        if token.kind().is_any_newline() && !iter.in_parenthesized_context() {
            return true;
        }
    }
    false
}
