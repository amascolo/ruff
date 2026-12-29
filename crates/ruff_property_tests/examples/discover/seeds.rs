use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use camino::Utf8Path;
use mdtest::{Fixture, parser};
use ruff_db::system::SystemPath;
use ruff_linter::registry::Rule;
use ruff_linter::settings::LinterSettings;
use ruff_python_ast::{PythonVersion, Stmt};
use ruff_python_parser::parse_module;
use ruff_ranged_value::{ValueSource, ValueSourceGuard};
use ruff_workspace::configuration::Configuration;
use ruff_workspace::options::Options;
use walkdir::WalkDir;

pub(super) struct Seed {
    pub path: PathBuf,
    pub code: String,
    pub origin: String,
    pub settings: Arc<LinterSettings>,
}

pub(super) fn collect(rules: &[Rule]) -> Result<Vec<Seed>> {
    let mut seeds = Vec::new();
    let defaults = Arc::new(LinterSettings {
        rules: rules.iter().copied().collect(),
        ..LinterSettings::default()
            .with_target_version(PythonVersion::latest())
            .with_preview_mode()
    });
    let oldest = Arc::new(
        defaults
            .as_ref()
            .clone()
            .with_target_version(PythonVersion::lowest()),
    );
    for rule in rules {
        let mut lines = rule.explanation().split_inclusive('\n');
        while let Some(line) = lines.next() {
            if matches!(line.trim(), "```python" | "```py" | "```pyi") {
                let code: String = lines
                    .by_ref()
                    .take_while(|line| line.trim() != "```")
                    .collect();
                for settings in [&defaults, &oldest] {
                    seeds.push(Seed {
                        path: if line.trim().ends_with("pyi") {
                            "example.pyi"
                        } else {
                            "example.py"
                        }
                        .into(),
                        code: code.clone(),
                        origin: format!("{} docs", rule.name()),
                        settings: settings.clone(),
                    });
                }
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ruff_linter/resources");
    for directory in ["test/fixtures", "mdtest"] {
        for entry in WalkDir::new(root.join(directory)).sort_by_file_name() {
            let entry = entry?;
            let path = entry.path();
            let relative = path.strip_prefix(&root)?;
            if relative.starts_with("mdtest/test-rules") || !entry.file_type().is_file() {
                continue;
            }
            let Some(ext @ ("py" | "pyi" | "md")) = path.extension().and_then(|ext| ext.to_str())
            else {
                continue;
            };
            let code = match fs::read_to_string(path) {
                Err(e) if e.kind() == ErrorKind::InvalidData => continue,
                result => result.with_context(|| path.display().to_string())?,
            };
            if ext == "md" {
                markdown(path, relative, &code, &mut seeds)
                    .with_context(|| path.display().to_string())?;
            } else {
                seeds.push(Seed {
                    path: path.to_owned(),
                    code,
                    origin: relative.display().to_string(),
                    settings: defaults.clone(),
                });
            }
        }
    }
    seeds.retain(|seed| !seed.code.is_empty() && seed.code.len() <= 8192);
    // An import example can also exercise rules about calls to that API.
    let mut calls = std::collections::BTreeSet::new();
    for seed in &seeds {
        if !seed.code.contains(" import ") {
            continue;
        }
        let Ok(parsed) = parse_module(&seed.code) else {
            continue;
        };
        for stmt in parsed.suite() {
            if let Stmt::ImportFrom(import) = stmt
                && let Some(module) = &import.module
                && import.level == 0
                && module != "__future__"
            {
                for alias in &import.names {
                    if alias.name.as_str() != "*" {
                        calls.insert(format!("from {module} import {0}\n{0}()\n", alias.name));
                    }
                }
            }
        }
    }
    seeds.extend(calls.into_iter().map(|code| Seed {
        path: "example.py".into(),
        origin: "imported call".to_owned(),
        code,
        settings: defaults.clone(),
    }));
    Ok(seeds)
}

fn markdown(path: &Path, relative: &Path, source: &str, seeds: &mut Vec<Seed>) -> Result<()> {
    let _guard = ValueSourceGuard::new(ValueSource::Cli, false);
    let relative = Utf8Path::from_path(relative).context("Non-UTF-8 path")?;
    let fixture = Fixture {
        path: Utf8Path::from_path(path).context("Non-UTF-8 path")?,
        relative_path: relative,
        test_name: relative.as_str(),
        crate_name: "ruff_mdtest",
    };
    let suite = parser::parse::<Options>(relative.as_str(), source, |_| Ok(()))?;
    let root = SystemPath::new("/src");
    let mut section = 0;
    suite.run(&fixture, |test, _| {
        section += 1;
        let settings =
            Configuration::from_options(test.configuration().clone(), None, root.as_std_path())?
                .into_settings_for_mdtest(root.as_std_path())?
                .linter;
        let settings = Arc::new(settings);
        for file in test
            .files()
            .filter(|file| matches!(file.lang, "py" | "pyi" | "python"))
        {
            seeds.push(Seed {
                path: file.full_path(root).as_std_path().to_owned(),
                code: file.code.to_string(),
                origin: format!("{relative} section {section}"),
                settings: settings.clone(),
            });
        }
        Ok(())
    })
}
