# `pytest-useless-yield-fixture` (`PT022`)

```toml
target-version = "py315"
lint.select = ["PT022"]
```

## Yield without teardown

A fixture that only yields a resource without teardown can return it instead. Ruff offers an
unsafe fix; branching fixtures with cleanup are left unchanged.

```py
import pytest


@pytest.fixture()
def ok_complex_logic():
    if some_condition:
        resource = acquire_resource()
        yield resource
        resource.release()
        return
    yield None


@pytest.fixture()
def error():
    resource = acquire_resource()
    # snapshot: pytest-useless-yield-fixture
    yield resource
```

```snapshot
error[PT022]: No teardown in fixture `error`, use `return` instead of `yield`
  --> src/mdtest_snippet.py:18:5
   |
18 |     yield resource
   |     ^^^^^^^^^^^^^^
help: Replace `yield` with `return`
   |
17 |     # snapshot: pytest-useless-yield-fixture
   -     yield resource
18 +     return resource
19 | import typing
   |
note: This is an unsafe fix and may change runtime behavior
```

When the fixture has a `Generator` return annotation, the fix also changes its return type to the
yielded type, for qualified and directly imported annotations.

```py
import typing
from typing import Generator


@pytest.fixture()
def ok_complex_logic() -> typing.Generator[Resource, None, None]:
    if some_condition:
        resource = acquire_resource()
        yield resource
        resource.release()
        return
    yield None


@pytest.fixture()
def error() -> typing.Generator[typing.Any, None, None]:
    resource = acquire_resource()
    # snapshot: pytest-useless-yield-fixture
    yield resource


@pytest.fixture()
def error() -> Generator[Resource, None, None]:
    resource = acquire_resource()
    # snapshot: pytest-useless-yield-fixture
    yield resource
```

```snapshot
error[PT022]: No teardown in fixture `error`, use `return` instead of `yield`
  --> src/mdtest_snippet.py:37:5
   |
37 |     yield resource
   |     ^^^^^^^^^^^^^^
help: Replace `yield` with `return`
   |
33 | @pytest.fixture()
   - def error() -> typing.Generator[typing.Any, None, None]:
34 + def error() -> typing.Any:
35 |     resource = acquire_resource()
36 |     # snapshot: pytest-useless-yield-fixture
   -     yield resource
37 +     return resource
38 |
   |
note: This is an unsafe fix and may change runtime behavior

error[PT022]: No teardown in fixture `error`, use `return` instead of `yield`
  --> src/mdtest_snippet.py:44:5
   |
44 |     yield resource
   |     ^^^^^^^^^^^^^^
help: Replace `yield` with `return`
   |
40 | @pytest.fixture()
   - def error() -> Generator[Resource, None, None]:
41 + def error() -> Resource:
42 |     resource = acquire_resource()
43 |     # snapshot: pytest-useless-yield-fixture
   -     yield resource
44 +     return resource
   |
note: This is an unsafe fix and may change runtime behavior
```

## Parenthesized yield expressions

The fix places `return` outside the parentheses so comments and line breaks can stay in place.

<!-- fmt:off -->

```py
import pytest


@pytest.fixture
def resource():
    # snapshot: pytest-useless-yield-fixture
    (  # Before the yield
        yield acquire_resource()  # After the value
    )


@pytest.fixture
def first_resource():
    # snapshot: pytest-useless-yield-fixture
    (yield
     resources[0])
```

```snapshot
error[PT022]: No teardown in fixture `resource`, use `return` instead of `yield`
 --> src/mdtest_snippet.py:7:5
  |
7 | /     (  # Before the yield
8 | |         yield acquire_resource()  # After the value
9 | |     )
  | |_____^
help: Replace `yield` with `return`
  |
6 |     # snapshot: pytest-useless-yield-fixture
  -     (  # Before the yield
  -         yield acquire_resource()  # After the value
7 +     return (  # Before the yield
8 +         acquire_resource()  # After the value
9 |     )
  |
note: This is an unsafe fix and may change runtime behavior

error[PT022]: No teardown in fixture `first_resource`, use `return` instead of `yield`
  --> src/mdtest_snippet.py:15:5
   |
15 | /     (yield
16 | |      resources[0])
   | |__________________^
help: Replace `yield` with `return`
   |
14 |     # snapshot: pytest-useless-yield-fixture
   -     (yield
15 +     return (
16 |      resources[0])
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix uses `None` for a bare `yield` to avoid returning an empty tuple.

```py
@pytest.fixture
def empty():
    # snapshot: pytest-useless-yield-fixture
    (\
        yield)
```

```snapshot
error[PT022]: No teardown in fixture `empty`, use `return` instead of `yield`
  --> src/mdtest_snippet.py:20:5
   |
20 | /     (\
21 | |         yield)
   | |______________^
help: Replace `yield` with `return`
   |
19 |     # snapshot: pytest-useless-yield-fixture
   -     (\
   -         yield)
20 +     return (\
21 +         None)
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
