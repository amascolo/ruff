# `if-expr-with-negated-else-as-condition` (`SIM212`)

```toml
target-version = "py315"
lint.select = ["SIM212"]
```

## Swap branches to remove negation

When the else branch repeats the name negated in the condition, the branches can be swapped to use
that name directly. The fix is unsafe.

```py
c = b if not a else a  # snapshot: if-expr-with-negated-else-as-condition

c = b + c if not a else a  # snapshot: if-expr-with-negated-else-as-condition

c = b if not x else a  # OK

c = a if a else b  # OK
```

```snapshot
error[SIM212]: Use `a if a else b` instead of `b if not a else a`
 --> src/mdtest_snippet.py:1:5
  |
1 | c = b if not a else a  # snapshot: if-expr-with-negated-else-as-condition
  |     ^^^^^^^^^^^^^^^^^
help: Replace with `a if a else b`
  |
  - c = b if not a else a  # snapshot: if-expr-with-negated-else-as-condition
1 + c = a if a else b  # snapshot: if-expr-with-negated-else-as-condition
2 |
  |
note: This is an unsafe fix and may change runtime behavior

error[SIM212]: Use `a if a else b + c` instead of `b + c if not a else a`
 --> src/mdtest_snippet.py:3:5
  |
3 | c = b + c if not a else a  # snapshot: if-expr-with-negated-else-as-condition
  |     ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `a if a else b + c`
  |
2 |
  - c = b + c if not a else a  # snapshot: if-expr-with-negated-else-as-condition
3 + c = a if a else b + c  # snapshot: if-expr-with-negated-else-as-condition
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Lambda in an f-string

The lambda keeps its parentheses after the swap so its colon doesn't start a format specifier.

```py
c = f"{(lambda: b + c) if not a else a}"  # snapshot: if-expr-with-negated-else-as-condition
```

```snapshot
error[SIM212]: Use `a if a else (lambda: b + c)` instead of `(lambda: b + c) if not a else a`
 --> src/mdtest_snippet.py:1:8
  |
1 | c = f"{(lambda: b + c) if not a else a}"  # snapshot: if-expr-with-negated-else-as-condition
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `a if a else (lambda: b + c)`
  |
  - c = f"{(lambda: b + c) if not a else a}"  # snapshot: if-expr-with-negated-else-as-condition
1 + c = f"{a if a else (lambda: b + c)}"  # snapshot: if-expr-with-negated-else-as-condition
  |
note: This is an unsafe fix and may change runtime behavior
```

## Tuple in a return statement

The tuple stays grouped in the new `else` branch, and the name is separated from `return`.

<!-- fmt:off -->

```py
def f(a):
    return(1, 2) if not a else a  # snapshot: if-expr-with-negated-else-as-condition
```

```snapshot
error[SIM212]: Use `a if a else (1, 2)` instead of `(1, 2) if not a else a`
 --> src/mdtest_snippet.py:2:11
  |
2 |     return(1, 2) if not a else a  # snapshot: if-expr-with-negated-else-as-condition
  |           ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `a if a else (1, 2)`
  |
1 | def f(a):
  -     return(1, 2) if not a else a  # snapshot: if-expr-with-negated-else-as-condition
2 +     return a if a else (1, 2)  # snapshot: if-expr-with-negated-else-as-condition
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
