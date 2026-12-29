# `docstring-in-stub` (`PYI021`) fix whitespace

```toml
target-version = "py315"
lint.select = ["PYI021"]
```

## Removing a multiline class docstring

Removing a stub’s multiline docstring leaves the class indentation on the resulting blank line.
The following method stays in the class.

`PYI021.pyi`:

```pyi
class Baz:
    # snapshot: docstring-in-stub
    """Multiline docstring

    Lorem ipsum dolor sit amet
    """

    def __init__(self) -> None: ...
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/PYI021.pyi:3:5
  |
3 | /     """Multiline docstring
4 | |
5 | |     Lorem ipsum dolor sit amet
6 | |     """
  | |_______^
help: Remove docstring
  |
2 |     # snapshot: docstring-in-stub
  -     """Multiline docstring
  -
  -     Lorem ipsum dolor sit amet
  -     """
3 +     
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Semicolon after a docstring

Removing the docstring also removes the separator before the next statement.

```pyi
def f() -> None:
    # snapshot: docstring-in-stub
    """Docstring."""; pass
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/mdtest_snippet.pyi:3:5
  |
3 |     """Docstring."""; pass
  |     ^^^^^^^^^^^^^^^^
help: Remove docstring
  |
2 |     # snapshot: docstring-in-stub
  -     """Docstring."""; pass
3 +     pass
4 | class Baz:
  |
note: This is an unsafe fix and may change runtime behavior
```

The next statement stays in the inline suite even when the docstring spans multiple lines.

```pyi
class Baz:
    # snapshot: docstring-in-stub
    async def f(): """Multiline docstring
    """; pass
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/mdtest_snippet.pyi:6:20
  |
6 |       async def f(): """Multiline docstring
  |  ____________________^
7 | |     """; pass
  | |_______^
help: Remove docstring
  |
5 |     # snapshot: docstring-in-stub
  -     async def f(): """Multiline docstring
  -     """; pass
6 +     async def f(): pass
  |
note: This is an unsafe fix and may change runtime behavior
```

## Parenthesized module docstring

The fix removes the parentheses and trailing semicolon even when the next statement is on a new line.

```pyi
# snapshot: docstring-in-stub
("Module docstring.");
x: int
```

```snapshot
error[PYI021]: Docstrings should not be included in stubs
 --> src/mdtest_snippet.pyi:2:2
  |
2 | ("Module docstring.");
  |  ^^^^^^^^^^^^^^^^^^^
help: Remove docstring
  |
1 | # snapshot: docstring-in-stub
  - ("Module docstring.");
2 +
3 | x: int
  |
note: This is an unsafe fix and may change runtime behavior
```
