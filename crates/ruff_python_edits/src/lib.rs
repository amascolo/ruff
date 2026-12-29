/*!
Utilities for constructing edits to Python source code.
*/

pub use self::call::{needs_line_continuation, unwrapped_call_argument};

mod call;
