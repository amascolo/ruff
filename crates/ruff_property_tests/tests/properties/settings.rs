use std::hash::Hasher;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use ruff_cache::{CacheKey, CacheKeyHasher};
use ruff_linter::settings::LinterSettings;
use ruff_options_metadata::{OptionField, OptionSet, OptionsMetadata, Visit};
use ruff_ranged_value::{ValueSource, ValueSourceGuard};
use ruff_workspace::configuration::Configuration;
use ruff_workspace::options::{LintOptions, Options};
use similar::TextDiff;
use test_case::test_case;

#[derive(Default)]
struct Plugins(Vec<(String, OptionSet)>);

impl Plugins {
    fn collect() -> Self {
        let mut plugins = Self::default();
        LintOptions::record(&mut plugins);
        plugins
    }

    fn empty_table_candidates(&self) -> impl Iterator<Item = &str> {
        // The type-checking defaults differ when the table is present (astral-sh/ruff#32331).
        self.0
            .iter()
            .map(|(name, _)| name.as_str())
            .filter(|&name| name != "flake8-type-checking")
    }
}

impl Visit for Plugins {
    fn record_field(&mut self, _: &str, _: OptionField) {}

    fn record_set(&mut self, name: &str, group: OptionSet) {
        self.0.push((name.to_owned(), group));
    }
}

pub(super) fn resolve(toml: &str) -> Result<LinterSettings> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let _guard = ValueSourceGuard::new(ValueSource::Cli, false);
    let options = Options::from_toml_table(toml.parse()?)?;
    Ok(Configuration::from_options(options, None, root)?
        .into_settings(root)?
        .linter)
}

fn cache_key(settings: &LinterSettings) -> u64 {
    let mut hasher = CacheKeyHasher::new();
    settings.cache_key(&mut hasher);
    hasher.finish()
}

fn check_empty_tables<'a>(base: &str, plugins: impl Iterator<Item = &'a str>) -> Result<()> {
    let settings = resolve(base)?;
    let key = cache_key(&settings);
    let mut differences = Vec::new();
    for plugin in plugins {
        let config = format!("{base}\n[lint.{plugin}]");
        let with_table = resolve(&config)?;
        if cache_key(&with_table) != key {
            let diff = TextDiff::from_lines(format!("{settings:#?}"), format!("{with_table:#?}"))
                .unified_diff()
                .to_string();
            differences.push(format!("{config}\n{diff}"));
        }
    }
    ensure!(differences.is_empty(), "{}", differences.join("\n"));
    Ok(())
}

#[test_case(""; "defaults")]
#[test_case("preview = true\nline-length = 100"; "preview_and_custom_line_length")]
fn empty_plugin_tables_preserve_cache_key(base: &str) -> Result<()> {
    let plugins = Plugins::collect();
    ensure!(plugins.empty_table_candidates().next().is_some());
    check_empty_tables(base, plugins.empty_table_candidates())
}

#[test]
#[ignore = "Checks each documented setting against every unrelated plugin table"]
fn empty_tables_preserve_configured_plugins() -> Result<()> {
    let plugins = Plugins::collect();
    for (plugin, group) in &plugins.0 {
        for (name, field) in group.collect_fields() {
            // The S704 property below checks the interaction with the legacy markup options.
            let legacy_markup = plugin == "ruff"
                && matches!(
                    name.as_str(),
                    "extend-markup-names" | "allowed-markup-calls"
                );
            let scope = field.scope.map_or_else(String::new, |s| format!(".{s}"));
            // Some examples show alternative values separated by a blank line.
            for example in field.example.split("\n\n") {
                let base = format!("[lint.{plugin}{scope}]\n{example}");
                check_empty_tables(
                    &base,
                    plugins.empty_table_candidates().filter(|&other| {
                        other != plugin && !(legacy_markup && other == "flake8-bandit")
                    }),
                )
                .with_context(|| format!("lint.{plugin}.{name}"))?;
            }
        }
    }
    Ok(())
}

mod known_issues {
    use anyhow::{Result, ensure};
    use ruff_linter::source_kind::SourceKind;

    use super::{check_empty_tables, resolve};
    use crate::lint;

    #[test]
    #[ignore = "An empty table drops the typing_extensions exemption (astral-sh/ruff#32331)"]
    fn empty_type_checking_table_preserves_exemptions() -> Result<()> {
        check_empty_tables("", std::iter::once("flake8-type-checking"))
    }

    #[test]
    #[ignore = "The legacy markup settings only take effect with a flake8-bandit table"]
    fn empty_bandit_table_preserves_s704_diagnostics() -> Result<()> {
        let code = "from pkg import Markup as CustomMarkup, clean
from markupsafe import Markup

CustomMarkup(value)
Markup(clean(value))
";
        let source = SourceKind::Python {
            code: code.to_owned(),
            is_stub: false,
        };
        let legacy = r#"
lint.select = ["S704"]
[lint.ruff]
extend-markup-names = ["pkg.Markup"]
allowed-markup-calls = ["pkg.clean"]
"#;

        let flagged_calls = |config: &str| -> Result<Vec<&str>> {
            let result = lint(&source, &resolve(config)?);
            result
                .diagnostics
                .iter()
                .map(|diagnostic| {
                    ensure!(diagnostic.name() == "unsafe-markup-use", "{diagnostic:?}");
                    let range = diagnostic
                        .range()
                        .ok_or_else(|| anyhow::anyhow!("Missing S704 range"))?;
                    Ok(&code[range])
                })
                .collect()
        };

        let modern = flagged_calls(&legacy.replace("[lint.ruff]", "[lint.flake8-bandit]"))?;
        assert_eq!(modern, ["CustomMarkup(value)"]);
        assert_eq!(
            flagged_calls(&format!("{legacy}[lint.flake8-bandit]"))?,
            modern
        );
        assert_eq!(flagged_calls(legacy)?, modern);
        Ok(())
    }
}
