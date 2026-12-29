use anyhow::Result;
use proptest::prelude::*;
use ruff_linter::registry::Rule::{self, MissingTrailingComma, UnnecessaryTrailingComma};
use ruff_text_size::{TextRange, TextSize};
use test_case::test_case;

use crate::{check_cases, check_fix, for_rule};

fn primary() -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(vec![".attr", "()", "[k]"]), 0..4)
        .prop_map(|parts| format!("f{}", parts.concat()))
}

#[derive(Clone, Copy, Debug)]
enum Container {
    Call,
    Subscript,
}

fn check(
    rule: Rule,
    container: Container,
    receiver: impl Strategy<Value = String>,
    gap: impl Strategy<Value = &'static str>,
) -> Result<()> {
    let settings = for_rule(rule);
    let (open, close) = match container {
        Container::Call => ('(', ')'),
        Container::Subscript => ('[', ']'),
    };
    let mut choices = vec![
        "x",
        "α",
        "f(x, y)",
        "(x, y)",
        "a[b]",
        "lambda x, y: x",
        "(x for x in xs)",
        "f'{x}'",
    ];
    let leading = prop::collection::vec(prop::sample::select(choices.clone()), 0..3);
    // Keep keyword arguments last so every generated call is valid.
    if matches!(container, Container::Call) {
        choices.extend(["key=x", "*xs", "**kwargs"]);
    }
    let items = (leading, prop::sample::select(choices)).prop_map(|(mut items, last)| {
        items.push(last);
        items
    });
    let suffix = prop::sample::select(vec!["", "\n", "  # last\n", "\r\n", "\n\n"]);
    check_cases(
        (receiver, gap, items, any::<bool>(), suffix),
        |(target, gap, items, has_comma, end)| {
            let prefix = format!("({target}{gap}{open}{}", items.join(", "));
            let comma = if has_comma { "," } else { "" };
            let input = format!("{prefix}{comma}{end}{close})");
            // A trailing comma on a single index wraps the key in a tuple.
            let editable = matches!(container, Container::Call) || items.len() > 1;
            let expected = match rule {
                MissingTrailingComma if editable && !has_comma && !end.is_empty() => Some(","),
                UnnecessaryTrailingComma if editable && has_comma && end.is_empty() => Some(""),
                _ => None,
            };
            check_fix(
                &settings,
                input,
                expected.map(|replacement| {
                    let range = TextRange::at(TextSize::of(prefix.as_str()), TextSize::of(comma));
                    (rule, range, format!("{prefix}{replacement}{end}{close})"))
                }),
            )
        },
    )
}

#[test_case(MissingTrailingComma, Container::Call; "com812_calls")]
#[test_case(UnnecessaryTrailingComma, Container::Call; "com819_calls")]
#[test_case(MissingTrailingComma, Container::Subscript; "com812_subscripts")]
#[test_case(UnnecessaryTrailingComma, Container::Subscript; "com819_subscripts")]
fn trailing_commas(rule: Rule, container: Container) -> Result<()> {
    check(
        rule,
        container,
        primary(),
        prop::sample::select(vec!["", " ", "\t", "\\\n  "]),
    )
}

mod known_issues {
    use anyhow::Result;
    use proptest::prelude::*;
    use ruff_linter::registry::Rule::{self, MissingTrailingComma, UnnecessaryTrailingComma};
    use test_case::test_case;

    use super::{Container, check, primary};

    fn continuation() -> impl Strategy<Value = &'static str> {
        prop::sample::select(vec!["\n", "\n\n  ", " # comment\n  ", "\r\n "])
    }

    #[test_case(MissingTrailingComma; "com812")]
    #[test_case(UnnecessaryTrailingComma; "com819")]
    #[ignore = "Calls split across lines are mistaken for tuples (astral-sh/ruff#32349)"]
    fn continued_calls(rule: Rule) -> Result<()> {
        check(rule, Container::Call, primary(), continuation())
    }

    #[test_case(MissingTrailingComma; "com812")]
    #[test_case(UnnecessaryTrailingComma; "com819")]
    #[ignore = "Subscripts split across lines are mistaken for lists (astral-sh/ruff#32348)"]
    fn continued_subscripts(rule: Rule) -> Result<()> {
        check(rule, Container::Subscript, primary(), continuation())
    }

    #[test_case(MissingTrailingComma; "com812")]
    #[test_case(UnnecessaryTrailingComma; "com819")]
    #[ignore = "Subscripts on literals are mistaken for lists (astral-sh/ruff#32348)"]
    fn literal_subscripts(rule: Rule) -> Result<()> {
        let literal = prop::sample::select(vec!["1", "1.0", "1j", "True", "None", "..."]);
        check(
            rule,
            Container::Subscript,
            literal.prop_map(str::to_owned),
            Just(""),
        )
    }
}
