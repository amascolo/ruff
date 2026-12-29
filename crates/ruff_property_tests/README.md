# Discovering bugs across rules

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
boundary nearby. It also varies preview mode. Suppression examples keep other rules enabled
because they may be needed to trigger the diagnostic. A hit means the rule fired somewhere in
the changed file. Attempts include rejected and repeated inputs. Coverage counts exclude
unmodified examples, which are checked separately when sampled.

The runner applies each safe or unsafe fix independently. It skips display-only suggestions.
`InvalidEdit` means a proposed edit introduced a syntax diagnostic. `InvalidOutput` means the
same error also survived Ruff's iterative fix loop. A panic, bad edit range, unchanged fix or
invalid fix causes a nonzero exit after the run. Differences between LF and CRLF diagnostic
ranges and lost marker comments are flagged for review. These checks can miss incorrect
diagnostics and behavior changes that leave the source syntactically valid.

Each report includes the first example per rule and failure signature, reduced by deleting
groups of lines that leave the failure reproducible. A baseline finding occurred on an
unmodified seed. A case number is a zero-based mutation attempt. Confirm a candidate with
the CLI before turning it into a rule regression test.
