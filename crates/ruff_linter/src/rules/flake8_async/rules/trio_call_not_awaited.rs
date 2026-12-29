use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_ast::{Expr, ExprCall};
use ruff_python_semantic::Modules;
use ruff_text_size::Ranged;

use crate::checkers::ast::Checker;
use crate::codes::Category;
use crate::fix::edits::pad_start;
use crate::rules::flake8_async::helpers::MethodName;
use crate::{Edit, Fix, FixAvailability, Violation};

/// ## What it does
/// Checks for calls to trio functions that are not immediately awaited.
///
/// ## Why is this bad?
/// Many of the functions exposed by trio are asynchronous, and must be awaited
/// to take effect. Calling a trio function without an `await` can lead to
/// `RuntimeWarning` diagnostics and unexpected behaviour.
///
/// ## Example
/// ```python
/// import trio
///
///
/// async def double_sleep(x):
///     trio.sleep(2 * x)
/// ```
///
/// Use instead:
/// ```python
/// import trio
///
///
/// async def double_sleep(x):
///     await trio.sleep(2 * x)
/// ```
///
/// ## Fix safety
/// This rule's fix is marked as unsafe, as adding an `await` to a function
/// call changes its semantics and runtime behavior.
#[derive(ViolationMetadata)]
#[violation_metadata(stable_since = "0.5.0", category = Category::Suspicious)]
pub(crate) struct TrioCallNotAwaited {
    method_name: MethodName,
}

impl Violation for TrioCallNotAwaited {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        let Self { method_name } = self;
        format!("Call to `{method_name}` is not immediately awaited")
    }

    fn fix_title(&self) -> Option<String> {
        Some("Add `await`".to_string())
    }
}

/// ASYNC105
pub(crate) fn trio_call_not_awaited(checker: &Checker, call: &ExprCall) {
    if !checker.semantic().seen_module(Modules::TRIO) {
        return;
    }

    let Some(method_name) = ({
        let Some(qualified_name) = checker
            .semantic()
            .resolve_qualified_name(call.func.as_ref())
        else {
            return;
        };
        MethodName::try_from(&qualified_name)
    }) else {
        return;
    };

    if !method_name.is_async() {
        return;
    }

    let parent = checker.semantic().current_expression_parent();
    if parent.is_some_and(Expr::is_await_expr) {
        return;
    }

    let mut diagnostic =
        checker.report_diagnostic(TrioCallNotAwaited { method_name }, call.range());
    if checker.semantic().in_async_context() {
        // A shared start means the call is the unparenthesized base of the chain.
        let fix = if parent.is_some_and(|parent| {
            parent.start() == call.start()
                && matches!(
                    parent,
                    Expr::Attribute(_) | Expr::Subscript(_) | Expr::Call(_)
                )
        }) {
            Fix::unsafe_edits(
                Edit::insertion("(await ".to_string(), call.start()),
                [Edit::insertion(")".to_string(), call.end())],
            )
        } else {
            Fix::unsafe_edit(Edit::insertion(
                pad_start("await ".to_string(), call.start(), checker.locator()),
                call.start(),
            ))
        };
        diagnostic.set_fix(fix);
    }
}
