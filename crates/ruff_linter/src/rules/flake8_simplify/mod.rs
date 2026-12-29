//! Rules from [flake8-simplify](https://pypi.org/project/flake8-simplify/).
pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::source_kind::SourceKind;
    use crate::test::{test_contents, test_path, test_snippet};
    use crate::{assert_diagnostics, settings};

    #[test_case(Rule::CollapsibleIf, Path::new("SIM102.py"))]
    #[test_case(Rule::SuppressibleException, Path::new("SIM105_4.py"))]
    #[test_case(Rule::IfElseAssignmentToSameVariable, Path::new("SIM108.py"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_simplify").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn double_negation_in_concatenated_annotation() {
        let settings = settings::LinterSettings::for_rule(Rule::DoubleNegation);
        let diagnostics = test_snippet(r#"x: "not " "not a in b""#, &settings);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].fix().is_none());
    }

    // Check the final output, including interactions between overlapping fixes.
    #[test_case(
        "if not (not (a\n     == b)):\n    pass\n",
        "if ((a\n     == b)):\n    pass\n";
        "multiline comparison"
    )]
    #[test_case(
        r#"x: "lambda: 1 if not not (a or b) else 2""#,
        r#"x: "lambda: 1 if (a or b) else 2""#;
        "deferred lambda in annotation"
    )]
    #[test_case(
        "if not (not (not a\n             == b)):\n    pass\n",
        "if ((not a\n             == b)):\n    pass\n";
        "triple negation"
    )]
    #[test_case(
        "if verbose:\n    log()\nnot \\\n    not bool(run())\n",
        "if verbose:\n    log()\nbool(run())\n";
        "line continuation"
    )]
    #[test_case(
        "if not (not  # keep\n        active):\n    pass\n",
        "if (# keep\n        active):\n    pass\n";
        "comment after not"
    )]
    fn double_negation_fix(input: &str, expected: &str) {
        let source = SourceKind::Python {
            code: input.to_string(),
            is_stub: false,
        };
        let settings = settings::LinterSettings::for_rule(Rule::DoubleNegation);
        let (_, fixed) = test_contents(&source, Path::new("example.py"), &settings);
        assert_eq!(fixed.source_code(), expected);
    }
}
