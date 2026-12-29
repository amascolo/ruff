use anyhow::Result;
use proptest::prelude::*;
use ruff_linter::registry::Rule;
use ruff_text_size::{TextRange, TextSize};
use test_case::test_case;

use crate::{check_cases, check_fix, settings::resolve};

const ASSIGNMENT: &str = "π = ";

fn contents(opposite: &'static str) -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop::sample::select(vec!["a", " ", r"\n", r"\\", r"\x61", "{x}", opposite]),
        0..8,
    )
    .prop_map(|chunks| chunks.concat())
}

fn literal_range(literal: &str) -> TextRange {
    TextRange::at(TextSize::of(ASSIGNMENT), TextSize::of(literal))
}

#[test_case("single", "'", "\""; "single_quotes")]
#[test_case("double", "\"", "'"; "double_quotes")]
fn q000_inline_quotes(style: &str, preferred: &'static str, other: &str) -> Result<()> {
    let settings = resolve(&format!(
        r#"
        lint.select = ["Q000"]
        lint.flake8-quotes.inline-quotes = "{style}"
    "#
    ))?;
    let prefixes = prop::sample::select(vec!["", "r", "u", "f"]);
    check_cases(
        (prefixes, contents(preferred), any::<bool>()),
        |(prefix, body, concat)| {
            let suffix = if concat {
                format!(" {preferred}end{preferred}")
            } else {
                String::new()
            };
            let literal = format!("{prefix}{other}{body}{other}");
            let expected = (!body.contains(preferred)).then(|| {
                (
                    Rule::BadQuotesInlineString,
                    literal_range(&literal),
                    format!("{ASSIGNMENT}{prefix}{preferred}{body}{preferred}{suffix}"),
                )
            });
            check_fix(
                &settings,
                format!("{ASSIGNMENT}{literal}{suffix}"),
                expected,
            )
        },
    )
}

#[test_case(true; "avoid_escape")]
#[test_case(false; "allow_escape")]
fn q003_escaped_quotes(avoid_escape: bool) -> Result<()> {
    let settings = resolve(&format!(
        r#"
        lint.select = ["Q003"]
        lint.flake8-quotes.avoid-escape = {avoid_escape}
    "#
    ))?;
    let prefixes = prop::sample::select(vec!["", "b", "f"]);
    let parts = prop::collection::vec(contents("'"), 2..=4);
    check_cases((prefixes, parts), |(prefix, parts)| {
        let literal = format!("{prefix}\"{}\"", parts.join("\\\""));
        let expected = (avoid_escape && !literal.contains('\'')).then(|| {
            (
                Rule::AvoidableEscapedQuote,
                literal_range(&literal),
                format!("{ASSIGNMENT}{prefix}'{}'", parts.join("\"")),
            )
        });
        check_fix(&settings, format!("{ASSIGNMENT}{literal}"), expected)
    })
}
