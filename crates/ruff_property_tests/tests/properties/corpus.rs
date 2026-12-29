use std::fs;
use std::io::ErrorKind;
use std::panic::catch_unwind;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use ruff_linter::registry::Rule;
use ruff_linter::source_kind::SourceKind;
use ruff_linter::test::test_contents;
use ruff_python_parser::parse_module;
use similar::TextDiff;
use test_case::test_case;
use walkdir::WalkDir;

use crate::{for_rule, same_ast};

#[test_case(Rule::MissingTrailingComma; "com812")]
#[test_case(Rule::UnnecessaryTrailingComma; "com819")]
#[test_case(Rule::BadQuotesInlineString; "q000")]
#[test_case(Rule::AvoidableEscapedQuote; "q003")]
#[ignore = "Scans the Python fixtures across three crates"]
fn fixes_preserve_ast(rule: Rule) -> Result<()> {
    let settings = for_rule(rule);
    let mut failures = Vec::new();
    let mut fixed_files = 0;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for directory in [
        "ruff_linter/resources/test/fixtures",
        "ruff_python_parser/resources",
        "ruff_python_formatter/resources/test/fixtures",
    ] {
        for entry in WalkDir::new(root.join(directory)).sort_by_file_name() {
            let entry = entry?;
            let path = entry.path();
            if path.extension().is_none_or(|ext| ext != "py") || !entry.file_type().is_file() {
                continue;
            }
            let code = match fs::read_to_string(path) {
                Err(err) if err.kind() == ErrorKind::InvalidData => continue,
                result => result.with_context(|| path.display().to_string())?,
            };
            let source = SourceKind::Python {
                code,
                is_stub: false,
            };
            let input = source.source_code();
            // Parser recovery fixtures deliberately contain invalid Python.
            let Ok(before) = parse_module(input) else {
                continue;
            };
            // Keep checking other files if a fix breaks syntax or fails to converge.
            let Ok((_, fixed)) = catch_unwind(|| test_contents(&source, path, &settings)) else {
                failures.push(format!("Linter panicked on {}", path.display()));
                continue;
            };
            let output = fixed.source_code();
            if input == output {
                continue;
            }
            fixed_files += 1;
            let after = match parse_module(output) {
                Ok(parsed) => parsed,
                Err(error) => {
                    failures.push(format!("{}: {error}", path.display()));
                    continue;
                }
            };
            if !same_ast(before.suite(), after.suite()) {
                let diff = TextDiff::from_lines(input, output)
                    .unified_diff()
                    .to_string();
                failures.push(format!("{}\n{diff}", path.display()));
            }
        }
    }

    ensure!(failures.is_empty(), "{}", failures.join("\n"));
    ensure!(fixed_files > 0, "No fixtures exercised {rule:?} fixes");
    Ok(())
}
