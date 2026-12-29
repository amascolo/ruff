# `unnecessary-list-call-around-sorted` (`C413`)

## Calls around `sorted` in stable mode

```toml
target-version = "py315"
lint.select = ["C413"]
lint.preview = false
```

Wrapping `sorted` in `list` is redundant and has a safe fix. Wrapping it in `reversed` is replaced
unsafely by adjusting the reverse argument.

```py
x = [2, 3, 1]
list(x)
# snapshot: unnecessary-list-call-around-sorted
list(sorted(x))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, key=lambda e: e))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=True))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, key=lambda e: e, reverse=True))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=True, key=lambda e: e))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=False))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=x))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(x, reverse=not x))
```

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
 --> src/mdtest_snippet.py:4:1
  |
4 | list(sorted(x))
  | ^^^^^^^^^^^^^^^
help: Remove unnecessary `list()` call
  |
3 | # snapshot: unnecessary-list-call-around-sorted
  - list(sorted(x))
4 + sorted(x)
5 | # snapshot: unnecessary-list-call-around-sorted
  |

error[C413]: Unnecessary `reversed()` call around `sorted()`
 --> src/mdtest_snippet.py:6:1
  |
6 | reversed(sorted(x))
  | ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
  |
5 | # snapshot: unnecessary-list-call-around-sorted
  - reversed(sorted(x))
6 + sorted(x, reverse=True)
7 | # snapshot: unnecessary-list-call-around-sorted
  |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `reversed()` call around `sorted()`
 --> src/mdtest_snippet.py:8:1
  |
8 | reversed(sorted(x, key=lambda e: e))
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
  |
7 | # snapshot: unnecessary-list-call-around-sorted
  - reversed(sorted(x, key=lambda e: e))
8 + sorted(x, key=lambda e: e, reverse=True)
9 | # snapshot: unnecessary-list-call-around-sorted
  |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:10:1
   |
10 | reversed(sorted(x, reverse=True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
9  | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=True))
10 + sorted(x, reverse=False)
11 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:12:1
   |
12 | reversed(sorted(x, key=lambda e: e, reverse=True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
11 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, key=lambda e: e, reverse=True))
12 + sorted(x, key=lambda e: e, reverse=False)
13 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:14:1
   |
14 | reversed(sorted(x, reverse=True, key=lambda e: e))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
13 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=True, key=lambda e: e))
14 + sorted(x, reverse=False, key=lambda e: e)
15 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:16:1
   |
16 | reversed(sorted(x, reverse=False))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
15 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=False))
16 + sorted(x, reverse=True)
17 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:18:1
   |
18 | reversed(sorted(x, reverse=x))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
17 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=x))
18 + sorted(x, reverse=not x)
19 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:20:1
   |
20 | reversed(sorted(x, reverse=not x))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
19 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(x, reverse=not x))
20 + sorted(x, reverse=x)
21 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior
```

Generator arguments remain syntactically valid after rewriting.

```py
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted(i for i in range(42)))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted((i for i in range(42)), reverse=True))
```

```snapshot
error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:22:1
   |
22 | reversed(sorted(i for i in range(42)))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
21 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted(i for i in range(42)))
22 + sorted((i for i in range(42)), reverse=True)
23 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:24:1
   |
24 | reversed(sorted((i for i in range(42)), reverse=True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
23 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted((i for i in range(42)), reverse=True))
24 + sorted((i for i in range(42)), reverse=False)
25 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior
```

Compound reverse expressions are preserved with parentheses as needed.

```py
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted([1, 2, 3], reverse=False or True))
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted([1, 2, 3], reverse=(False or True)))
```

```snapshot
error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:26:1
   |
26 | reversed(sorted([1, 2, 3], reverse=False or True))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
25 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted([1, 2, 3], reverse=False or True))
26 + sorted([1, 2, 3], reverse=not (False or True))
27 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:28:1
   |
28 | reversed(sorted([1, 2, 3], reverse=(False or True)))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
   |
27 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted([1, 2, 3], reverse=(False or True)))
28 + sorted([1, 2, 3], reverse=not (False or True))
29 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior
```

A line break between the function name and its call requires parentheses in the replacement.

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-call-around-sorted
reversed(sorted
(""))
```

```snapshot
error[C413]: Unnecessary `reversed()` call around `sorted()`
  --> src/mdtest_snippet.py:30:1
   |
30 | / reversed(sorted
31 | | (""))
   | |_____^
help: Remove unnecessary `reversed()` call
   |
29 | # snapshot: unnecessary-list-call-around-sorted
   - reversed(sorted
   - (""))
30 + (sorted
31 + ("", reverse=True))
32 | # snapshot: unnecessary-list-call-around-sorted
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-call-around-sorted
list(sorted
    (""))
```

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
  --> src/mdtest_snippet.py:33:1
   |
33 | / list(sorted
34 | |     (""))
   | |_________^
help: Remove unnecessary `list()` call
   |
32 | # snapshot: unnecessary-list-call-around-sorted
   - list(sorted
33 + (sorted
34 |     (""))
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-call-around-sorted
list(sorted
("xy"))
```

<!-- fmt:on -->

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
  --> src/mdtest_snippet.py:36:1
   |
36 | / list(sorted
37 | | ("xy"))
   | |_______^
help: Remove unnecessary `list()` call
   |
35 | # snapshot: unnecessary-list-call-around-sorted
   - list(sorted
36 + (sorted
37 | ("xy"))
   |
```

## Calls around `sorted` in preview

```toml
lint.preview = true
lint.select = ["C413", "unnecessary-reversed-call-around-sorted"]
```

In preview, `C413` only reports `list()` calls. The separate rule for `reversed()` calls
still offers the same unsafe fix.

```py
list(sorted(xs))  # error: [unnecessary-list-call-around-sorted]
reversed(sorted(xs, reverse=True))  # snapshot: unnecessary-reversed-call-around-sorted
```

```snapshot
error[unnecessary-reversed-call-around-sorted]: Unnecessary `reversed()` call around `sorted()`
 --> src/mdtest_snippet.py:2:1
  |
2 | reversed(sorted(xs, reverse=True))  # snapshot: unnecessary-reversed-call-around-sorted
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
  |
1 | list(sorted(xs))  # error: [unnecessary-list-call-around-sorted]
  - reversed(sorted(xs, reverse=True))  # snapshot: unnecessary-reversed-call-around-sorted
2 + sorted(xs, reverse=False)  # snapshot: unnecessary-reversed-call-around-sorted
  |
note: This is an unsafe fix and may change runtime behavior
```

## Comments around the inner call

```toml
lint.select = ["C413"]
```

Removing `list` is unsafe when it would discard a comment outside the `sorted` call.

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-call-around-sorted
result = (list
    (  # Keep duplicates.
        sorted(items)
    ))
# snapshot: unnecessary-list-call-around-sorted
list(sorted(items)  # Keep duplicates.
)
# snapshot: unnecessary-list-call-around-sorted
list(sorted(
    items  # Keep duplicates.
))# Already sorted.
```

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
 --> src/mdtest_snippet.py:2:11
  |
2 |   result = (list
  |  ___________^
3 | |     (  # Keep duplicates.
4 | |         sorted(items)
5 | |     ))
  | |_____^
help: Remove unnecessary `list()` call
  |
1 | # snapshot: unnecessary-list-call-around-sorted
  - result = (list
  -     (  # Keep duplicates.
  -         sorted(items)
  -     ))
2 + result = (sorted(items))
3 | # snapshot: unnecessary-list-call-around-sorted
  |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `list()` call around `sorted()`
 --> src/mdtest_snippet.py:7:1
  |
7 | / list(sorted(items)  # Keep duplicates.
8 | | )
  | |_^
help: Remove unnecessary `list()` call
  |
6 | # snapshot: unnecessary-list-call-around-sorted
  - list(sorted(items)  # Keep duplicates.
  - )
7 + sorted(items)
8 | # snapshot: unnecessary-list-call-around-sorted
  |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `list()` call around `sorted()`
  --> src/mdtest_snippet.py:10:1
   |
10 | / list(sorted(
11 | |     items  # Keep duplicates.
12 | | ))# Already sorted.
   | |__^
help: Remove unnecessary `list()` call
   |
9  | # snapshot: unnecessary-list-call-around-sorted
   - list(sorted(
10 + sorted(
11 |     items  # Keep duplicates.
   - ))# Already sorted.
12 + )# Already sorted.
   |
```

<!-- fmt:on -->

## Aliases and qualified names

```toml
lint.select = ["C413", "unnecessary-reversed-call-around-sorted"]
lint.preview = true
```

<!-- fmt:off -->

```py
import builtins
from builtins import list as collect

# snapshot: unnecessary-list-call-around-sorted
result = (collect
    (sorted(items)))
# snapshot: unnecessary-reversed-call-around-sorted
result = (builtins.reversed
    (sorted(items)))
# snapshot: unnecessary-list-call-around-sorted
result = builtins.list(builtins
    .sorted(items))
```

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
 --> src/mdtest_snippet.py:5:11
  |
5 |   result = (collect
  |  ___________^
6 | |     (sorted(items)))
  | |___________________^
help: Remove unnecessary `list()` call
  |
4 | # snapshot: unnecessary-list-call-around-sorted
  - result = (collect
  -     (sorted(items)))
5 + result = (sorted(items))
6 | # snapshot: unnecessary-reversed-call-around-sorted
  |

error[unnecessary-reversed-call-around-sorted]: Unnecessary `reversed()` call around `sorted()`
 --> src/mdtest_snippet.py:8:11
  |
8 |   result = (builtins.reversed
  |  ___________^
9 | |     (sorted(items)))
  | |___________________^
help: Remove unnecessary `reversed()` call
  |
7 | # snapshot: unnecessary-reversed-call-around-sorted
  - result = (builtins.reversed
  -     (sorted(items)))
8 + result = (sorted(items, reverse=True))
9 | # snapshot: unnecessary-list-call-around-sorted
  |
note: This is an unsafe fix and may change runtime behavior

error[C413]: Unnecessary `list()` call around `sorted()`
  --> src/mdtest_snippet.py:11:10
   |
11 |   result = builtins.list(builtins
   |  __________^
12 | |     .sorted(items))
   | |___________________^
help: Remove unnecessary `list()` call
   |
10 | # snapshot: unnecessary-list-call-around-sorted
   - result = builtins.list(builtins
11 + result = (builtins
12 |     .sorted(items))
   |
```

<!-- fmt:on -->

## Parenthesized callee next to a keyword

```toml
lint.select = ["C413"]
```

<!-- fmt:off -->

```py
def order(items):
    # snapshot: unnecessary-list-call-around-sorted
    return(list)(sorted(items))
```

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
 --> src/mdtest_snippet.py:3:11
  |
3 |     return(list)(sorted(items))
  |           ^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `list()` call
  |
2 |     # snapshot: unnecessary-list-call-around-sorted
  -     return(list)(sorted(items))
3 +     return sorted(items)
  |
```

<!-- fmt:on -->

## Comments in quoted annotations

Removing the outer call is unsafe when it would discard a comment inside the annotation.

```toml
lint.select = ["C413"]
```

```py
# snapshot: unnecessary-list-call-around-sorted
x: """Annotated[int, list
    (  # Keep this comment
        sorted(items))]"""
```

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
 --> src/mdtest_snippet.py:2:22
  |
2 |   x: """Annotated[int, list
  |  ______________________^
3 | |     (  # Keep this comment
4 | |         sorted(items))]"""
  | |______________________^
help: Remove unnecessary `list()` call
  |
1 | # snapshot: unnecessary-list-call-around-sorted
  - x: """Annotated[int, list
  -     (  # Keep this comment
  -         sorted(items))]"""
2 + x: """Annotated[int, sorted(items)]"""
  |
note: This is an unsafe fix and may change runtime behavior
```

## Escaped and concatenated annotations

Ruff reports the redundant call without a fix because its range covers the entire annotation.

```toml
lint.preview = true
lint.select = ["C413", "unnecessary-reversed-call-around-sorted"]
```

```py
# snapshot: unnecessary-list-call-around-sorted
x: "Annotated[int, list(" "sorted(items))]"
# snapshot: unnecessary-reversed-call-around-sorted
y: "Annotated[int, reversed(\x73orted(items))]"
```

```snapshot
error[C413]: Unnecessary `list()` call around `sorted()`
 --> src/mdtest_snippet.py:2:4
  |
2 | x: "Annotated[int, list(" "sorted(items))]"
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `list()` call

error[unnecessary-reversed-call-around-sorted]: Unnecessary `reversed()` call around `sorted()`
 --> src/mdtest_snippet.py:4:4
  |
4 | y: "Annotated[int, reversed(\x73orted(items))]"
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `reversed()` call
```
