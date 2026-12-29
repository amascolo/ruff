# `redundant-tuple-in-exception-handler` (`B013`)

```toml
target-version = "py315"
lint.select = ["B013"]
```

## Singleton exception tuples

A one-item exception tuple can be replaced by the exception itself. Multiple exceptions and
starred exception collections are left unchanged. The fix also supplies spacing when `except`
immediately precedes the tuple.

<!-- fmt:off -->

```py
retriable_exceptions = (FileExistsError, FileNotFoundError)

try:
    pass
# snapshot: redundant-tuple-in-exception-handler
except (ValueError,):
    pass
except AttributeError:
    pass
except (ImportError, TypeError):
    pass
except (*retriable_exceptions,):
    pass
# snapshot: redundant-tuple-in-exception-handler
except(ValueError,):
    pass

```

```snapshot
error[B013]: A length-one tuple literal is redundant in exception handlers
 --> src/mdtest_snippet.py:6:8
  |
6 | except (ValueError,):
  |        ^^^^^^^^^^^^^
help: Replace with `except ValueError`
  |
5 | # snapshot: redundant-tuple-in-exception-handler
  - except (ValueError,):
6 + except ValueError:
7 |     pass
  |

error[B013]: A length-one tuple literal is redundant in exception handlers
  --> src/mdtest_snippet.py:15:7
   |
15 | except(ValueError,):
   |       ^^^^^^^^^^^^^
help: Replace with `except ValueError`
   |
14 | # snapshot: redundant-tuple-in-exception-handler
   - except(ValueError,):
15 + except ValueError:
16 |     pass
   |
```

<!-- fmt:on -->

```py
list_exceptions = [FileExistsError, FileNotFoundError]

try:
    pass
except (*list_exceptions,):
    pass
```

Removing a comment from a multiline tuple makes the fix unsafe.

```py
try:
    ...
# snapshot: redundant-tuple-in-exception-handler
except (
    ValueError,
    # text
):
    ...
```

```snapshot
error[B013]: A length-one tuple literal is redundant in exception handlers
  --> src/mdtest_snippet.py:27:8
   |
27 |   except (
   |  ________^
28 | |     ValueError,
29 | |     # text
30 | | ):
   | |_^
help: Replace with `except ValueError`
   |
26 | # snapshot: redundant-tuple-in-exception-handler
   - except (
   -     ValueError,
   -     # text
   - ):
27 + except ValueError:
28 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

## Required parentheses

Removing the outer tuple preserves the inner tuple's parentheses. In particular, unpacking
exceptions must not turn an ordinary handler into an `except*` handler.

```py
try:
    ...
# snapshot: redundant-tuple-in-exception-handler
except ((*errors,),):
    ...
# snapshot: redundant-tuple-in-exception-handler
except ((ValueError,),):
    ...
```

```snapshot
error[B013]: A length-one tuple literal is redundant in exception handlers
 --> src/mdtest_snippet.py:4:8
  |
4 | except ((*errors,),):
  |        ^^^^^^^^^^^^^
help: Replace with `except (*errors,)`
  |
3 | # snapshot: redundant-tuple-in-exception-handler
  - except ((*errors,),):
4 + except (*errors,):
5 |     ...
  |

error[B013]: A length-one tuple literal is redundant in exception handlers
 --> src/mdtest_snippet.py:7:8
  |
7 | except ((ValueError,),):
  |        ^^^^^^^^^^^^^^^^
help: Replace with `except (ValueError,)`
  |
6 | # snapshot: redundant-tuple-in-exception-handler
  - except ((ValueError,),):
7 + except (ValueError,):
8 |     ...
  |
```

Assignment expressions and expressions split across lines need parentheses in the handler.

<!-- fmt:off -->

```py
try:
    ...
# snapshot: redundant-tuple-in-exception-handler
except ((error := ValueError),):
    ...
# snapshot: redundant-tuple-in-exception-handler
except (
    errors
    .Timeout,
):
    ...
```

```snapshot
error[B013]: A length-one tuple literal is redundant in exception handlers
  --> src/mdtest_snippet.py:12:8
   |
12 | except ((error := ValueError),):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `except (error := ValueError)`
   |
11 | # snapshot: redundant-tuple-in-exception-handler
   - except ((error := ValueError),):
12 + except (error := ValueError):
13 |     ...
   |

error[B013]: A length-one tuple literal is redundant in exception handlers
  --> src/mdtest_snippet.py:15:8
   |
15 |   except (
   |  ________^
16 | |     errors
17 | |     .Timeout,
18 | | ):
   | |_^
help: Remove the single-element tuple
   |
14 | # snapshot: redundant-tuple-in-exception-handler
   - except (
   -     errors
   -     .Timeout,
   - ):
15 + except (errors
16 +     .Timeout):
17 |     ...
   |
```

<!-- fmt:on -->

The same applies to `yield` expressions.

```py
def read():
    try:
        ...
    # error: [redundant-tuple-in-exception-handler]
    except ((yield),):
        ...
```
