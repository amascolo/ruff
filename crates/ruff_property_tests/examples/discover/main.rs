mod check;
mod mutate;
mod seeds;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::io::{self, Write};

use anyhow::{Result, ensure};
use indexmap::IndexMap;
use proptest::prelude::{ProptestConfig, RngExt};
use proptest::test_runner::{RngSeed, TestRunner};
use rayon::prelude::*;
use ruff_db::panic::catch_unwind;
use ruff_linter::FixAvailability;
use ruff_linter::codes::Category;
use ruff_linter::registry::{LintSource, Rule};
use ruff_linter::settings::LinterSettings;
use ruff_text_size::{Ranged, TextRange};
use strum::IntoEnumIterator;

use check::{Kind, SYNTAX_RULES, check, lint};
use mutate::Sites;
use seeds::Seed;

fn main() -> Result<()> {
    let rules: Vec<_> = Rule::iter()
        .filter(|r| {
            !r.is_removed()
                && !matches!(
                    r.lint_source(),
                    LintSource::Io | LintSource::Toml | LintSource::Filesystem
                )
                && r.category() != Category::Testing
        })
        .collect();
    let mut selected = Vec::new();
    for filter in env::args().skip(1) {
        let rule = Rule::from_code(&filter).or_else(|_| Rule::from_name(&filter))?;
        ensure!(rules.contains(&rule), "Not an active Python rule: {filter}");
        if !selected.contains(&rule) {
            selected.push(rule);
        }
    }
    let filtered = !selected.is_empty();
    if !filtered {
        selected.clone_from(&rules);
    }
    let mut config = ProptestConfig::default();
    if config.rng_seed == RngSeed::Random {
        config.rng_seed = RngSeed::Fixed(0);
    }
    ensure!(config.cases > 0, "PROPTEST_CASES must be positive");
    let mut out = io::stdout();
    writeln!(
        out,
        "PROPTEST_RNG_SEED={} PROPTEST_CASES={}",
        config.rng_seed, config.cases
    )?;
    let seeds = seeds::collect(&rules)?;
    let diagnostics: Vec<_> = seeds
        .par_iter()
        .map(|seed| {
            catch_unwind(|| {
                let mut ranges: IndexMap<Rule, Vec<TextRange>> = IndexMap::new();
                for d in lint(&seed.code, &seed.path, &seed.settings) {
                    if let (Ok(rule), Some(range)) = (Rule::from_name(d.name()), d.range()) {
                        ranges.entry(rule).or_default().push(range);
                    }
                }
                ranges
            })
        })
        .collect();
    let mut index: HashMap<Rule, Vec<Target>> = HashMap::new();
    let mut failures = 0;
    for (seed, result) in seeds.iter().zip(diagnostics) {
        match result {
            Ok(ranges) => {
                for (rule, mut ranges) in ranges {
                    if let Some(range) = ranges.iter().find(|r| {
                        seed.code
                            .get(r.start().to_usize()..r.end().to_usize())
                            .is_none()
                    }) {
                        failures += 1;
                        writeln!(
                            out,
                            "{} invalid diagnostic range {range:?} in {}: {:?}",
                            rule.name_and_code(),
                            seed.origin,
                            seed.code
                        )?;
                        continue;
                    }
                    ranges.sort_unstable_by_key(|r| (r.start(), r.end()));
                    index.entry(rule).or_default().push(Target { seed, ranges });
                }
            }
            Err(panic) => {
                failures += 1;
                writeln!(out, "{} while indexing {}", panic, seed.origin)?;
            }
        }
    }
    writeln!(
        out,
        "{} seeds, {} selected rules, {} workers",
        seeds.len(),
        selected.len(),
        rayon::current_num_threads()
    )?;
    let reports: Vec<_> = selected
        .par_iter()
        .map(|&rule| {
            let targets = index.get(&rule).map_or(&[][..], Vec::as_slice);
            search(rule, targets, &config)
        })
        .collect();
    let mut missing = Vec::new();
    let mut fixed = 0;
    let mut checked = 0;
    let mut valid = 0;
    let mut hits = 0;
    let mut reviews = 0;
    for (&rule, report) in selected.iter().zip(&reports) {
        if report.hits == 0 {
            missing.push(rule.name_and_code().to_string());
        }
        fixed += usize::from(report.fixes > 0);
        checked += report.checked;
        valid += report.valid;
        hits += report.hits;
        if !report.findings.is_empty() || filtered {
            writeln!(
                out,
                "{} seeds={} checked={} valid={} hits={} fixes={}",
                rule.name_and_code(),
                index.get(&rule).map_or(0, Vec::len),
                report.checked,
                report.valid,
                report.hits,
                report.fixes
            )?;
            for (kind, text) in &report.findings {
                if matches!(kind, Kind::Comment | Kind::LineEndings) {
                    reviews += 1;
                    writeln!(out, "  review {kind:?} {text}")?;
                } else {
                    failures += 1;
                    writeln!(out, "  {kind:?} {text}")?;
                }
            }
        }
    }
    if !missing.is_empty() {
        writeln!(out, "Unhit: {}", missing.join(", "))?;
    }
    writeln!(
        out,
        "{}/{} rules hit, {} with fixes, {checked} checked, {valid} valid mutations, {hits} hits, {failures} failures, {reviews} for review",
        selected.len() - missing.len(),
        selected.len(),
        fixed
    )?;
    ensure!(failures == 0, "Check the candidates above");
    ensure!(hits > 0, "No mutations triggered a selected rule");
    Ok(())
}

struct Target<'a> {
    seed: &'a Seed,
    ranges: Vec<TextRange>,
}

#[derive(Default)]
struct Report {
    checked: usize,
    hits: usize,
    valid: usize,
    fixes: usize,
    findings: BTreeMap<Kind, String>,
}

fn search(rule: Rule, targets: &[Target], config: &ProptestConfig) -> Report {
    let mut report = Report::default();
    if targets.is_empty() {
        return report;
    }
    let mut runner = TestRunner::new(config.clone());
    // Trying a second mutation must not change the sequence of single edits.
    let mut extra = runner.clone().new_rng();
    let rng = runner.rng();
    let mut baselines = HashSet::new();
    let mut seen = HashSet::new();
    let mut sites = HashMap::new();
    // Generate in order so the same seed reproduces across thread counts and rule filters.
    let mut cases = (0..config.cases).filter_map(|case| {
        let i = rng.random_range(0..targets.len());
        let Target { seed, ranges } = &targets[i];
        let range = ranges[rng.random_range(0..ranges.len())];
        let sites = sites
            .entry((i, range))
            .or_insert_with(|| Sites::new(&seed.code, range))
            .as_ref()?;
        let mut edit = sites.mutate(&seed.code, rng)?;
        let preview = rule.is_preview() || (!rule.is_deprecated() && rng.random());
        if !seen.insert((i, preview, edit.clone())) {
            edit = sites.wrap(&seed.code, &edit, &mut extra)?;
            if !seen.insert((i, preview, edit.clone())) {
                return None;
            }
        }
        let mut code = seed.code.clone();
        code.replace_range(
            edit.start().to_usize()..edit.end().to_usize(),
            edit.content()?,
        );
        Some((case, *seed, code, preview, baselines.insert((i, preview))))
    });
    loop {
        let batch: Vec<_> = cases.by_ref().take(128).collect();
        if batch.is_empty() {
            break;
        }
        let results: Vec<_> = batch
            .into_par_iter()
            .map(|(case, seed, code, preview, baseline)| {
                let settings = settings_for(seed, rule, preview);
                let original = baseline.then(|| check(rule, &seed.path, &settings, &seed.code));
                let outcome = check(rule, &seed.path, &settings, &code);
                (case, seed, code, settings, original, outcome)
            })
            .collect();
        for (case, seed, code, settings, original, outcome) in results {
            if let Some(original) = original {
                for finding in original.findings {
                    report.record(rule, seed, &settings, &seed.code, None, finding);
                }
            }
            report.checked += 1;
            report.valid += usize::from(outcome.valid);
            report.hits += usize::from(outcome.hit);
            report.fixes += outcome.fixes;
            for finding in outcome.findings {
                report.record(rule, seed, &settings, &code, Some(case), finding);
            }
        }
    }
    report
}

fn settings_for(seed: &Seed, rule: Rule, preview: bool) -> LinterSettings {
    let mut settings = seed.settings.as_ref().clone();
    settings.preview = preview.into();
    // A suppression diagnostic may require a second rule to be suppressed.
    if !rule.lint_source().is_noqa() && !seed.code.contains("ruff:") {
        settings.rules = [rule].into_iter().collect();
    } else {
        for other in settings.rules.iter_enabled().filter(|r| *r != rule) {
            settings.rules.disable(other);
            settings.rules.enable(other, false);
        }
    }
    if !matches!(rule.fixable(), FixAvailability::None) {
        for &sentinel in SYNTAX_RULES {
            settings.rules.enable(sentinel, false);
        }
    }
    settings
}

impl Report {
    fn record(
        &mut self,
        rule: Rule,
        seed: &Seed,
        settings: &LinterSettings,
        code: &str,
        case: Option<u32>,
        (kind, mut detail): (Kind, String),
    ) {
        if self.findings.contains_key(&kind) {
            return;
        }
        let reduced = minimize(code, |candidate| {
            if let Some(smaller_detail) = check(rule, &seed.path, settings, candidate)
                .findings
                .remove(&kind)
            {
                detail = smaller_detail;
                return true;
            }
            false
        });
        let origin = case.map_or_else(|| "baseline".to_owned(), |case| format!("case {case}"));
        self.findings.insert(
            kind,
            format!(
                "{origin}, {} {}, preview={} target={}\n  input: {reduced:?}\n  {detail}",
                seed.origin,
                seed.path.display(),
                settings.preview,
                settings
                    .resolve_target_version(&seed.path)
                    .0
                    .map_or_else(|| "default".to_owned(), |v| v.to_string())
            ),
        );
    }
}

fn minimize(code: &str, mut reproduces: impl FnMut(&str) -> bool) -> String {
    let mut reduced = code.to_owned();
    let mut chunk = reduced.lines().count().next_power_of_two();
    while chunk > 0 {
        let mut start = 0;
        while start < reduced.len() {
            let len: usize = reduced[start..]
                .split_inclusive('\n')
                .take(chunk)
                .map(str::len)
                .sum();
            let mut smaller = reduced.clone();
            smaller.replace_range(start..start + len, "");
            if reproduces(&smaller) {
                reduced = smaller;
            } else {
                start += len;
            }
        }
        chunk /= 2;
    }
    reduced
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ruff_linter::registry::Rule;
    use ruff_linter::settings::LinterSettings;

    use super::{check, minimize};

    #[test]
    fn reduce_to_triggering_statement() {
        let rule = Rule::UnusedImport;
        let settings = LinterSettings {
            rules: [rule].into_iter().collect(),
            ..LinterSettings::default()
        };
        let reduced = minimize("# café\nimport math\nprint(1)\n", |code| {
            let outcome = check(rule, Path::new("example.py"), &settings, code);
            outcome.fixes == 1 && outcome.findings.is_empty()
        });
        assert_eq!(reduced, "import math\n");
    }
}
