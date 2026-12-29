mod commas;
mod corpus;
mod quotes;
mod settings;

use std::path::Path;

use anyhow::{Result, anyhow};
use proptest::prelude::*;
use proptest::test_runner::{RngSeed, TestCaseResult, TestRunner};
use ruff_diagnostics::Applicability;
use ruff_linter::linter::{LinterResult, ParseSource, lint_only};
use ruff_linter::registry::Rule;
use ruff_linter::settings::LinterSettings;
use ruff_linter::settings::flags::Noqa;
use ruff_linter::source_kind::SourceKind;
use ruff_linter::test::test_contents;
use ruff_python_ast::comparable::ComparableStmt;
use ruff_python_ast::{PySourceType, PythonVersion, Stmt};
use ruff_python_parser::parse_module;
use ruff_text_size::TextRange;

fn check_cases<S: Strategy>(
    strategy: S,
    property: impl Fn(S::Value) -> TestCaseResult,
) -> Result<()> {
    let mut config = ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    };
    // Keep CI deterministic unless the caller supplies a seed.
    if config.rng_seed == RngSeed::Random {
        config.rng_seed = RngSeed::Fixed(0);
    }
    let seed = config.rng_seed;
    let cases = config.cases;
    TestRunner::new(config)
        .run(&strategy, property)
        .map_err(|err| anyhow!("PROPTEST_RNG_SEED={seed} PROPTEST_CASES={cases}\n{err}"))
}

fn for_rule(rule: Rule) -> LinterSettings {
    LinterSettings {
        rules: [rule].into_iter().collect(),
        ..LinterSettings::default().with_target_version(PythonVersion::latest())
    }
}

fn lint(source: &SourceKind, settings: &LinterSettings) -> LinterResult {
    lint_only(
        Path::new("example.py"),
        None,
        settings,
        Noqa::Enabled,
        source,
        PySourceType::Python,
        ParseSource::None,
    )
}

fn check_fix(
    settings: &LinterSettings,
    code: String,
    expected: Option<(Rule, TextRange, String)>,
) -> TestCaseResult {
    let source = SourceKind::Python {
        code,
        is_stub: false,
    };
    let input = source.source_code();
    let before = parse_module(input)
        .map_err(|err| TestCaseError::fail(format!("Invalid input {input:?}: {err}")))?;
    let (diagnostics, fixed) = test_contents(&source, Path::new("example.py"), settings);
    let output = fixed.source_code();
    let after = parse_module(output)?;
    prop_assert!(
        same_ast(before.suite(), after.suite()),
        "AST changed: {input:?} -> {output:?}"
    );
    if let Some((rule, range, expected_output)) = expected {
        let [diagnostic] = diagnostics.as_slice() else {
            return Err(TestCaseError::fail(format!(
                "Expected one {rule:?} at {range:?} for {input:?}, got {diagnostics:?}"
            )));
        };
        prop_assert_eq!(
            diagnostic.name(),
            rule.name().as_str(),
            "source: {:?}",
            input
        );
        prop_assert_eq!(diagnostic.range(), Some(range), "source: {:?}", input);
        prop_assert!(
            diagnostic.has_applicable_fix(Applicability::Safe),
            "Expected a safe fix for {input:?}"
        );
        prop_assert_eq!(output, expected_output, "source: {:?}", input);
    } else {
        prop_assert!(
            diagnostics.is_empty(),
            "Unexpected diagnostics for {input:?}: {diagnostics:?}"
        );
        prop_assert_eq!(output, input);
    }
    let remaining = lint(&fixed, settings).diagnostics;
    prop_assert!(
        remaining.is_empty(),
        "Diagnostics after fixing {input:?} to {output:?}: {remaining:?}"
    );
    Ok(())
}

fn same_ast(before: &[Stmt], after: &[Stmt]) -> bool {
    before
        .iter()
        .map(ComparableStmt::from)
        .eq(after.iter().map(ComparableStmt::from))
}
