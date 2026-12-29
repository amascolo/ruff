# Required import insertion with unusual whitespace (`I002`)

```toml
target-version = "py315"
lint.select = ["I002"]
lint.preview = false
lint.isort.required-imports = ["from __future__ import annotations"]
```

## Form feed after a docstring

When a form feed separates a module docstring from a semicolon, Ruff preserves the character while
inserting the required import before the next statement ([#19310](https://github.com/astral-sh/ruff/issues/19310)).

<!-- fmt:off -->

```py
"docstring"; print(  # snapshot: missing-required-import
    f"{__doc__=}",
)

```

```snapshot
error[I002]: Missing required import: `from __future__ import annotations`
--> src/mdtest_snippet.py:1:1
help: Insert required import: `from __future__ import annotations`
  |
  - "docstring"␌; print(  # snapshot: missing-required-import
1 + "docstring"␌; from __future__ import annotations; print(  # snapshot: missing-required-import
2 |     f"{__doc__=}",
  |
```

<!-- fmt:on -->

## Semicolon on a continued line

Ruff preserves the form feed on the continued line and inserts the import after the semicolon,
before the multiline call begins.

<!-- fmt:off -->

```py
(  # snapshot: missing-required-import
    "docstring"
) \
    ; print(
    __doc__,
)

```

```snapshot
error[I002]: Missing required import: `from __future__ import annotations`
--> src/mdtest_snippet.py:1:1
help: Insert required import: `from __future__ import annotations`
  |
3 | ) \
  -     ␌; print(
4 +     ␌; from __future__ import annotations; print(
5 |     __doc__,
  |
```

<!-- fmt:on -->
