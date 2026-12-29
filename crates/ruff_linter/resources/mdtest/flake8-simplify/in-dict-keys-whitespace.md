# `in-dict-keys` (`SIM118`) fix whitespace

```toml
target-version = "py315"
lint.select = ["SIM118"]
```

## Removing a continued `.keys()` call

The iterator spans several lines. Removing `.keys()` preserves the indentation of its former line.

<!-- fmt:off -->

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/7200
# snapshot: in-dict-keys
for key in (
    self.experiment.surveys[0]
        .stations[0]
        .keys()
):
    continue
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
 --> src/mdtest_snippet.py:3:5
  |
3 |   for key in (
  |  _____^
4 | |     self.experiment.surveys[0]
5 | |         .stations[0]
6 | |         .keys()
7 | | ):
  | |_^
help: Remove `.keys()`
  |
5 |         .stations[0]
  -         .keys()
6 +         
7 | ):
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Parentheses around the method

The fix keeps the parentheses around the method and any trailing comment inside them.

<!-- fmt:off -->

```py
obj = {}

# snapshot: in-dict-keys
for key in (obj.keys)():
    pass
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
 --> src/mdtest_snippet.py:4:5
  |
4 | for key in (obj.keys)():
  |     ^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
  |
3 | # snapshot: in-dict-keys
  - for key in (obj.keys)():
4 + for key in (obj):
5 |     pass
  |
```

```py
# snapshot: in-dict-keys
key not in ((other or {}).keys  # fallback
)()
```

```snapshot
error[SIM118]: Use `key not in dict` instead of `key not in dict.keys()`
 --> src/mdtest_snippet.py:7:1
  |
7 | / key not in ((other or {}).keys  # fallback
8 | | )()
  | |___^
help: Remove `.keys()`
  |
6 | # snapshot: in-dict-keys
  - key not in ((other or {}).keys  # fallback
  - )()
7 + key not in ((other or {})  # fallback
8 + )
9 | # snapshot: in-dict-keys
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: in-dict-keys
[key for key in ((obj.keys))()]
```

```snapshot
error[SIM118]: Use `key in dict` instead of `key in dict.keys()`
  --> src/mdtest_snippet.py:10:10
   |
10 | [key for key in ((obj.keys))()]
   |          ^^^^^^^^^^^^^^^^^^^^^
help: Remove `.keys()`
   |
9  | # snapshot: in-dict-keys
   - [key for key in ((obj.keys))()]
10 + [key for key in ((obj))]
   |
```

<!-- fmt:on -->
