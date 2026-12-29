use std::collections::BTreeMap;
use std::panic::UnwindSafe;
use std::path::Path;

use ruff_db::diagnostic::Diagnostic;
use ruff_db::panic::catch_unwind;
use ruff_diagnostics::{Applicability, Fix};
use ruff_linter::linter::{ParseSource, lint_fix, lint_only};
use ruff_linter::package::PackageRoot;
use ruff_linter::packaging::detect_package_root;
use ruff_linter::registry::Rule;
use ruff_linter::settings::LinterSettings;
use ruff_linter::settings::flags::Noqa;
use ruff_linter::settings::types::UnsafeFixes;
use ruff_linter::source_kind::SourceKind;
use ruff_python_ast::PySourceType;
use ruff_python_parser::parse_module;
use ruff_text_size::{Ranged, TextRange};

// The AST checker reports these syntax errors as ordinary lint diagnostics.
pub(super) const SYNTAX_RULES: &[Rule] = &[
    Rule::LateFutureImport,
    Rule::LoadBeforeGlobalDeclaration,
    Rule::YieldOutsideFunction,
    Rule::NonModuleLevelStarImport,
    Rule::ReturnOutsideFunction,
    Rule::AwaitOutsideAsync,
    Rule::YieldFromInAsyncFunction,
    Rule::MultipleStarredExpressions,
    Rule::FutureFeatureNotDefined,
    Rule::BreakOutsideLoop,
    Rule::ContinueOutsideLoop,
    Rule::NonlocalWithoutBinding,
];

fn source(code: &str, path: &Path) -> SourceKind {
    SourceKind::Python {
        code: code.to_owned(),
        is_stub: PySourceType::from(path).is_stub(),
    }
}

fn package<'a>(path: &'a Path, settings: &LinterSettings) -> Option<PackageRoot<'a>> {
    path.parent()
        .and_then(|p| detect_package_root(p, &settings.namespace_packages))
        .map(PackageRoot::root)
}

pub(super) fn lint(code: &str, path: &Path, settings: &LinterSettings) -> Vec<Diagnostic> {
    lint_only(
        path,
        package(path, settings),
        settings,
        Noqa::Enabled,
        &source(code, path),
        PySourceType::from(path),
        ParseSource::None,
    )
    .diagnostics
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Kind {
    Panic(&'static str, String),
    InvalidRange(&'static str),
    Overlap,
    InvalidOutput(Applicability, String),
    InvalidEdit(Applicability, String),
    NoChange,
    Comment,
    LineEndings,
}

#[derive(Default)]
pub(super) struct Outcome {
    pub valid: bool,
    pub hit: bool,
    pub fixes: usize,
    pub findings: BTreeMap<Kind, String>,
}

impl Outcome {
    fn attempt<T>(
        &mut self,
        phase: &'static str,
        code: &str,
        operation: impl FnOnce() -> T + UnwindSafe,
    ) -> Option<T> {
        match catch_unwind(operation) {
            Ok(value) => Some(value),
            Err(panic) => {
                self.findings.insert(
                    Kind::Panic(phase, panic.location.unwrap_or_default()),
                    format!("{} on {code:?}", panic.payload),
                );
                None
            }
        }
    }
}

pub(super) fn check(rule: Rule, path: &Path, settings: &LinterSettings, code: &str) -> Outcome {
    let mut result = Outcome::default();
    let Some(before) = result.attempt("input", code, || lint(code, path, settings)) else {
        return result;
    };
    let invalid = |d: &Diagnostic| {
        d.is_invalid_syntax()
            || Rule::from_name(d.name()).is_ok_and(|r| r != rule && SYNTAX_RULES.contains(&r))
    };
    if before.iter().any(invalid) {
        return result;
    }
    result.valid = true;
    for diagnostic in before.iter().filter(|d| d.name() == rule.name().as_str()) {
        result.hit = true;
        let Some(fix) = diagnostic
            .fix()
            .filter(|fix| fix.applies(Applicability::Unsafe))
        else {
            continue;
        };
        result.fixes += 1;
        let Some(fixed) = apply(code, fix) else {
            result.findings.insert(Kind::Overlap, format!("{fix:?}"));
            continue;
        };
        let Some(after) = result.attempt("single edit", &fixed, || lint(&fixed, path, settings))
        else {
            continue;
        };
        let safety = fix.applicability();
        let kind = if fixed == code {
            Kind::NoChange
        } else if let Some(error) = after.iter().find(|d| invalid(d)) {
            let message = error.headline_message().to_owned();
            // Ruff reverts parse errors, but some errors are only detected after parsing.
            if parse_module(&fixed).is_ok()
                && let Some(Some(output)) = result.attempt("fix loop", code, || {
                    let input = source(code, path);
                    let output = lint_fix(
                        path,
                        package(path, settings),
                        Noqa::Enabled,
                        UnsafeFixes::from(safety.is_unsafe()),
                        settings,
                        &input,
                        PySourceType::from(path),
                    )
                    .ok()?;
                    output
                        .result
                        .diagnostics
                        .iter()
                        .any(|d| invalid(d) && d.headline_message() == message)
                        .then(|| output.transformed.source_code().to_owned())
                })
            {
                result.findings.insert(
                    Kind::InvalidOutput(safety, message),
                    format!("fix loop -> {output:?}"),
                );
                continue;
            }
            Kind::InvalidEdit(safety, message)
        } else if safety.is_safe()
            && !fixed.contains("# witness")
            && fix
                .edits()
                .iter()
                .any(|e| e.is_replacement() && code[e.range()].contains("# witness"))
        {
            Kind::Comment
        } else {
            continue;
        };
        result
            .findings
            .insert(kind, format!("{safety:?} fix -> {fixed:?}"));
    }
    let lf = match spans(rule, code, &before) {
        Ok(spans) => spans,
        Err(range) => {
            result
                .findings
                .insert(Kind::InvalidRange("input"), format!("{range:?}"));
            return result;
        }
    };
    if code.contains('\n') && !code.contains('\r') {
        let crlf = code.replace('\n', "\r\n");
        if let Some(after) = result.attempt("CRLF", &crlf, || lint(&crlf, path, settings)) {
            match spans(rule, &crlf, &after) {
                Err(range) => {
                    result
                        .findings
                        .insert(Kind::InvalidRange("CRLF"), format!("{range:?} on {crlf:?}"));
                }
                Ok(windows) if lf != windows => {
                    result
                        .findings
                        .insert(Kind::LineEndings, format!("LF {lf:?}, CRLF {windows:?}"));
                }
                Ok(_) => {}
            }
        }
    }
    result
}

// Apply one diagnostic independently, including multi-edit fixes offered by an editor.
fn apply(code: &str, fix: &Fix) -> Option<String> {
    let mut output = String::with_capacity(code.len());
    let mut pos = 0;
    for edit in fix.edits() {
        output.push_str(code.get(pos..edit.start().to_usize())?);
        output.push_str(edit.content().unwrap_or_default());
        pos = edit.end().to_usize();
    }
    output.push_str(code.get(pos..)?);
    Some(output)
}

fn spans(
    rule: Rule,
    text: &str,
    diagnostics: &[Diagnostic],
) -> Result<Vec<(usize, usize)>, TextRange> {
    let mut spans = Vec::new();
    for range in diagnostics
        .iter()
        .filter(|d| d.name() == rule.name().as_str())
        .filter_map(Diagnostic::range)
    {
        let offset = |pos: usize| {
            text.get(..pos)
                .map(|prefix| pos - prefix.matches('\r').count())
                .ok_or(range)
        };
        spans.push((
            offset(range.start().to_usize())?,
            offset(range.end().to_usize())?,
        ));
    }
    spans.sort_unstable();
    Ok(spans)
}

#[cfg(test)]
mod tests {
    use ruff_diagnostics::{Edit, Fix};

    use super::apply;

    #[test]
    fn multi_edit_uses_original_byte_offsets() {
        let fix = Fix::safe_edits(
            Edit::replacement("first".to_owned(), 0.into(), 2.into()),
            [Edit::replacement("second".to_owned(), 5.into(), 6.into())],
        );
        assert_eq!(apply("é + y", &fix).as_deref(), Some("first + second"));
    }
}
