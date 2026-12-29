# Subscripts

We can break inside the brackets or inside the expression being indexed.

Regression test for [#7370](https://github.com/astral-sh/ruff/issues/7370).

```py
result = (
    f(111111111111111111111111111111111111111111111111111111111111111111111111111111111)
    + 1
)[0]
```

The comment after `[` stays on that line even when the index is a single number. Moving it to
the index used to change where the call broke on a second formatting pass
([#10355](https://github.com/astral-sh/ruff/issues/10355)).

```py
repro(
    "some long string that takes up some space"
)[  # some long comment also taking up space
    0
]
```

Moving the comment past the index lets the call fit on one line. Whether the comment goes inside
or outside the brackets depends on which side of `]` it started on.

```py
repro(
    "some long string that takes up some space"
)[0  # some long comment also taking up space
]

repro(
    "some long string that takes up some space"
)[0]  # some long comment also taking up space
```

```py {data-mdtest="snapshot"}
repro("some long string that takes up some space")[
    0  # some long comment also taking up space
]

repro("some long string that takes up some space")[
    0
]  # some long comment also taking up space
```

When the comment follows `]` we can break inside the brackets even if the input fits on a single
physical line. With a slice, the comment on `[` stays there just as it does for an integer
index.

```py
repro("some long string that takes up some space")[0]  # some long comment also taking up space

repro(
    "some long string that takes up some space"
)[  # some long comment also taking up space
0:-1
]
```

```py {data-mdtest="snapshot"}
repro("some long string that takes up some space")[
    0
]  # some long comment also taking up space

repro(
    "some long string that takes up some space"
)[  # some long comment also taking up space
    0:-1
]
```

A parenthesis can come between the name and the opening bracket. The comment still belongs to
`[` ([#10496](https://github.com/astral-sh/ruff/pull/10496)).

```py
(
    repro
)[  # some long comment also taking up space
    0
]
```

```py {data-mdtest="snapshot"}
(repro)[  # some long comment also taking up space
    0
]
```

Moving the comment inside the parentheses keeps `repro` on a line of its own. Now the index fits
beside the closing parenthesis.

```py
(
    repro  # some long comment also taking up space
)[
    0
]
```

```py {data-mdtest="snapshot"}
(
    repro  # some long comment also taking up space
)[0]
```

Comments inside the parentheses around the indexed expression stay there, with or without a
lower bound on the slice.

```py
(  # comment
    items
)[:]
```

```py
(
    # comment
    items
)[1:]
```

In a slice, comments between the indexed expression and `[` move inside the brackets on their
own lines, before any comment on `[`.

```py
x = (
    items  # comment
    [:]
)
```

```py {data-mdtest="snapshot"}
x = items[
    # comment
    :
]
```

```py
x = (
    items  # comment
    [1:]
)
```

```py {data-mdtest="snapshot"}
x = items[
    # comment
    1:
]
```

```py
x = (
    items  # first
    [  # second
        :
    ]
)
```

```py {data-mdtest="snapshot"}
x = items[
    # first
    # second
    :
]
```

Keeping the comment with the slice lets a parenthesized list use the same layout on both passes.

```py
x = (([1, 2, 3,])  # comment
    [1:])
```

```py {data-mdtest="snapshot"}
# --- stable
x = (
    [
        1,
        2,
        3,
    ]
)[
    # comment
    1:
]

# --- preview
x = ([
    1,
    2,
    3,
])[
    # comment
    1:
]
```

A parenthesized lower bound keeps the leading comment on both passes.

```py
x = (items  # comment
    [([1, 2, 3,]):])
```

```py {data-mdtest="snapshot"}
x = items[
    # comment
    (
        [
            1,
            2,
            3,
        ]
    ) :
]
```
