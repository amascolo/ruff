# Ruff property tests

Run the default suite from the repository root. Each property is a Rust test, so Cargo can run
different rules and settings in parallel. The tests call Ruff in process.

```sh
cargo test -p ruff_property_tests -- --test-threads=8
```

The generated tests use 256 cases per property and seed 0 by default. To explore new inputs, vary
the seed and increase the budget. Use a substring of the test name to select a rule or setting.

```sh
PROPTEST_RNG_SEED=$(date +%s) PROPTEST_CASES=10000 cargo test -p ruff_property_tests -- com819
```

A failure prints the seed, case budget and shrunk input. To replay it, run the same test with both
printed variables set. Turn a minimized counterexample into a regression test alongside the rule.

## Discovering bugs across rules

The [discovery runner](examples/discover/main.rs) gives each rule a separate mutation budget.
Rayon runs both rules and batches of cases within a rule in parallel. The default uses the
available CPU cores. Set `RAYON_NUM_THREADS` to limit workers. Run all Python and stub rules,
or pass exact rule codes or names to replay individual searches on the same checkout.

```sh
PROPTEST_RNG_SEED=20261228 PROPTEST_CASES=2048 cargo run -p ruff_property_tests --example discover
PROPTEST_RNG_SEED=20261228 PROPTEST_CASES=2048 cargo run -p ruff_property_tests --example discover -- UP013 UP014
```

The runner discovers rules from Ruff's registry. It indexes diagnostics from rule documentation,
Python fixtures, Markdown tests with their settings, and calls synthesized from imports.
Documentation examples run against both ends of Ruff's supported Python range. Inputs over
8 KiB are skipped. Filesystem, I/O, TOML, internal test rules and removed rules are excluded.

Each attempt samples a source and a diagnostic, then changes an expression, statement or token
boundary nearby. When an edit repeats, the runner tries wrapping the edited expression or
statement in a new context. This can expose interactions such as an autofix dropping parentheses
around a lambda inside an f-string. The runner also varies preview mode. Suppression examples
keep other rules enabled because they may be needed to trigger the diagnostic.

A hit means the rule fired somewhere in the changed file. The budget includes rejected and
repeated attempts. The runner counts each mutation edit once per seed and preview mode.
It checks unmodified examples separately when sampled and excludes them from the counts.

The runner compares each diagnostic with the rule's declared fix availability and applies
each safe or unsafe fix independently. It skips display-only suggestions. `InvalidEdit` means
a proposed edit introduced a syntax diagnostic. `InvalidOutput` means the same error also
survived Ruff's iterative fix loop.

When a single fix leaves at least as many applicable fixes for the rule, the runner also
tries the full fix loop. It reports `FixLoopError` if Ruff rejects the result and
`NonConvergent` if an applicable fix remains. This can miss loops that start after the
number of fixes decreases.

Failures cause a nonzero exit after the run. Differences between LF and CRLF diagnostic
ranges and lost marker comments are flagged for review. These checks can miss incorrect
diagnostics and behavior changes that leave the source syntactically valid.

Each report includes the first example per rule and failure signature, reduced by deleting
groups of lines that leave the failure reproducible. A baseline finding occurred on an
unmodified seed. A case number is a zero-based mutation attempt. Confirm a candidate with
the CLI before turning it into a rule regression test.

## Discovering expression layouts

The `layouts` example generates layout variations from existing Python sources. Its input is
JSON Lines with one `origin` and `source` per record, for example:

```json
{"origin":"example.py","source":"result = left + right\n"}
```

```sh
PROPTEST_RNG_SEED=20261229 PROPTEST_CASES=480 cargo run -p ruff_property_tests --example layouts < seeds.jsonl > layouts.jsonl
```

The generator discovers expression boundaries from the AST, including operands of statements.
It independently varies grouping around the enclosing node and operand, and places newlines,
explicit continuations, and end-of-line or own-line comments before, inside, and after that
grouping. Existing parentheses are located using tokens, so call delimiters are not mistaken
for optional operand parentheses. No keyword-specific templates are needed.

Each combination of statement, enclosing-node, immediate-parent, and expression kinds receives
its own attempt budget, separated further by whether the operand touches either end of its
enclosing node. This distinguishes roles such as call targets and arguments. Layout combinations
cycle deterministically while sites are sampled using the given
seed. A complete cycle takes 120 attempts. This keeps frequent syntax from exhausting the
budget for rarer constructs. Empty, duplicate, oversized (over 8 KiB), or unparsable sources
do not contribute mutation sites.

Output records include the origin, structural family, attempt number, operand range, layout choices, and
mutated source. The operand range uses UTF-8 byte offsets in the original seed and includes existing
grouping parentheses. Every emitted source parses and has the same structural AST as its seed.
Feed these records to formatter checks for valid output, AST and comment preservation, and
formatting stability. Compare each formatted mutation with its formatted seed to account for
intentional formatting normalizations, and retain failures shared with the baseline as well
as regressions. The generator itself does not run the formatter or execute Python.

Sources must be collected and formatter checks run by the caller. Use debug builds to retain
the formatter's assertions for unformatted comments. The AST filter uses Ruff's current grammar;
it does not validate every Python target version or contextual restriction. Confirm candidates
with a matching Python parser or compiler without executing them. Syntax absent from the seeds
and token boundaries inside compound keywords remain outside this search.

## Broader checks

Include the Python fixture corpus and the combinations of documented plugin settings with empty
plugin tables. These checks are independent of the random seed.

```sh
cargo test -p ruff_property_tests -- --include-ignored --skip known_issues --test-threads=8
```

The `known_issues` tests check intended behavior in cases where Ruff has known bugs. Run them
separately to reproduce those bugs. When a fix lands, move the affected cases into the default
suite and remove any corresponding exclusion.

```sh
cargo test -p ruff_property_tests -- --ignored known_issues
```

## Adding a property

Generate valid inputs from small, shrinkable parts. Derive the expected diagnostic and fixed
source from those parts. Include inputs where the rule should stay silent.

- [Comma tests](tests/properties/commas.rs) vary the receiver, arguments, layout and trailing comma.
- [Quote tests](tests/properties/quotes.rs) resolve TOML settings and exercise escapes and string prefixes.
- [Settings tests](tests/properties/settings.rs) discover plugin tables and examples from Ruff's options metadata.

Use `check_fix` and the [fixture corpus](tests/properties/corpus.rs) only for rules whose fixes
preserve the structural AST. Many safe fixes deliberately change the AST and need a different property.
