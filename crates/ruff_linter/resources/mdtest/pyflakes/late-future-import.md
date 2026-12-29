# `late-future-import` (`F404`)

```toml
target-version = "py315"
lint.select = ["F404"]
```

## Import after an ordinary import

A module docstring and earlier future imports are allowed. A future import following an ordinary
import is reported; importing the `__future__` module normally remains legal.

```py
"""Docstring"""

from __future__ import absolute_import

from collections import namedtuple

# snapshot: late-future-import
from __future__ import print_function

import __future__
```

```snapshot
error[F404]: `from __future__` imports must occur at the beginning of the file
 --> src/mdtest_snippet.py:8:1
  |
8 | from __future__ import print_function
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Non-docstring expression

A second string expression is not the module docstring, so a future import after it is too late.

```py
"""Docstring"""

"""Non-docstring"""

# error: [late-future-import] "`from __future__` imports must occur at the beginning of the file"
from __future__ import absolute_import
```

## Function definition before a future import

A function definition ends the future import section even though Ruff visits its body later.

```py
def f(): ...

# error: [late-future-import]
from __future__ import annotations
```

## Async function definition between future imports

Only the import after the async function is too late.

```py
"""Module docstring."""

from __future__ import division

async def f():
    """Function docstring."""

# error: [late-future-import]
from __future__ import annotations
```

## Module docstring with Pyflakes enabled

```toml
target-version = "py315"
lint.select = ["F"]
```

A docstring before a future import is accepted with the full Pyflakes family enabled.

```py
"docstring is allowed before future import"

from __future__ import division
```

## Assignment before a future import

```toml
target-version = "py315"
lint.select = ["F"]
```

An assignment before the import makes it late.

```py
x = 5
# error: [late-future-import] "`from __future__` imports must occur at the beginning of the file"
from __future__ import division
```

## Used import before a future import

```toml
target-version = "py315"
lint.select = ["F"]
```

The earlier ordinary import can be used without changing the future-import diagnostic.

```py
from foo import bar

# error: [late-future-import] "`from __future__` imports must occur at the beginning of the file"
from __future__ import division

bar
```

## Future import inside a function

```py
def f():
    # error: [late-future-import]
    from __future__ import annotations
```

## Future imports in notebook cells

Each cell can start with a docstring and future imports. An ordinary import ends the future import
section for that cell. The future import inside the function is still late when Ruff visits its body
after the last cell.

`F404.ipynb`:

```ipynb
{
 "cells": [
  {
   "cell_type": "code",
   "execution_count": null,
   "metadata": {},
   "outputs": [],
   "source": [
    "def f():\n",
    "    # error: [late-future-import]\n",
    "    from __future__ import division"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": null,
   "metadata": {},
   "outputs": [],
   "source": [
    "from __future__ import annotations\n",
    "import os\n",
    "# error: [late-future-import]\n",
    "from __future__ import division"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": null,
   "metadata": {},
   "outputs": [],
   "source": [
    "\"Docstring\"\n",
    "from __future__ import annotations"
   ]
  }
 ],
 "metadata": {},
 "nbformat": 4,
 "nbformat_minor": 4
}
```
