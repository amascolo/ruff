# `hashlib-digest-hex` (`FURB181`)

```toml
target-version = "py315"
lint.select = ["FURB181"]
```

## Hexadecimal hash digests

A recognized hashlib constructor followed by `.digest().hex()` can use `.hexdigest()` directly.
The ordinary replacement is safe.

```py
import hashlib
from hashlib import (
    blake2b,
    blake2s,
    md5,
    sha1,
    sha3_224,
    sha3_256,
    sha3_384,
    sha3_512,
    sha224,
)
from hashlib import sha256
from hashlib import sha256 as hash_algo
from hashlib import sha384, sha512, shake_128, shake_256
```

```py
# snapshot: hashlib-digest-hex
blake2b().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
blake2s().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
md5().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha1().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha224().digest().hex()
# snapshot: hashlib-digest-hex
sha256().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha384().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha3_224().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha3_256().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha3_384().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha3_512().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha512().digest().hex()
# snapshot: hashlib-digest-hex
shake_128().digest(10).hex()
# snapshot: hashlib-digest-hex
shake_256().digest(10).hex()
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:17:1
   |
17 | blake2b().digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
16 | # snapshot: hashlib-digest-hex
   - blake2b().digest().hex()
17 + blake2b().hexdigest()
18 | # error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
   |

error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:27:1
   |
27 | sha256().digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
26 | # snapshot: hashlib-digest-hex
   - sha256().digest().hex()
27 + sha256().hexdigest()
28 | # error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
   |

error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:41:1
   |
41 | shake_128().digest(10).hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`

error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:43:1
   |
43 | shake_256().digest(10).hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
```

`shake` digests require a length argument, so those calls are reported without a fix. Qualified
constructors, constructor arguments, and imported aliases receive the same safe rewrite.

```py
# snapshot: hashlib-digest-hex
hashlib.sha256().digest().hex()

# snapshot: hashlib-digest-hex
sha256(b"text").digest().hex()

# snapshot: hashlib-digest-hex
hash_algo().digest().hex()
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:45:1
   |
45 | hashlib.sha256().digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
44 | # snapshot: hashlib-digest-hex
   - hashlib.sha256().digest().hex()
45 + hashlib.sha256().hexdigest()
46 |
   |

error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:48:1
   |
48 | sha256(b"text").digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
47 | # snapshot: hashlib-digest-hex
   - sha256(b"text").digest().hex()
48 + sha256(b"text").hexdigest()
49 |
   |

error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:51:1
   |
51 | hash_algo().digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
50 | # snapshot: hashlib-digest-hex
   - hash_algo().digest().hex()
51 + hash_algo().hexdigest()
52 | h = sha256()
   |
```

A hash stored in a separate name is not yet recognized. Other uses of `digest`, `hex`, or a custom
hash class are left unchanged.

```py
h = sha256()
h.digest().hex()


# these will not

sha256().digest()
sha256().digest().hex("_")
sha256().digest().hex(bytes_per_sep=4)
sha256().hexdigest()


class Hash:
    def digest(self) -> bytes:
        return b""


Hash().digest().hex()
```

The fix preserves comments inside the `.digest()` call.

```py
hashed = (
    # snapshot: hashlib-digest-hex
    sha512(b"some data")
    .digest(
        # text
    )
    .hex()
)
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:72:5
   |
72 | /     sha512(b"some data")
73 | |     .digest(
74 | |         # text
75 | |     )
76 | |     .hex()
   | |__________^
help: Replace with `.hexdigest()`
   |
72 |     sha512(b"some data")
   -     .digest(
73 +     .hexdigest(
74 |         # text
75 |     )
   -     .hex()
76 | )
   |
```

## Parenthesized calls and attributes

The fix preserves grouping around the hash constructor, `digest`, and `hex`, including a
comment inside the parentheses around `digest()`.

```py
from hashlib import sha256

# snapshot: hashlib-digest-hex
f"{ (sha256().digest()  # keep this
).hex() }"

# snapshot: hashlib-digest-hex
((sha256()).digest)().hex()

# snapshot: hashlib-digest-hex
(sha256().digest().hex)()
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
 --> src/mdtest_snippet.py:4:5
  |
4 |   f"{ (sha256().digest()  # keep this
  |  _____^
5 | | ).hex() }"
  | |_______^
help: Replace with `.hexdigest()`
  |
3 | # snapshot: hashlib-digest-hex
  - f"{ (sha256().digest()  # keep this
  - ).hex() }"
4 + f"{ (sha256().hexdigest()  # keep this
5 + ) }"
6 |
  |

error[FURB181]: Use of hashlib's `.digest().hex()`
 --> src/mdtest_snippet.py:8:1
  |
8 | ((sha256()).digest)().hex()
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
  |
7 | # snapshot: hashlib-digest-hex
  - ((sha256()).digest)().hex()
8 + ((sha256()).hexdigest)()
9 |
  |

error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:11:1
   |
11 | (sha256().digest().hex)()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
10 | # snapshot: hashlib-digest-hex
   - (sha256().digest().hex)()
11 + (sha256().hexdigest())
   |
```

## Line continuations

A line continuation before the argument list is removed with the call.

```py
from hashlib import sha256

# snapshot: hashlib-digest-hex
sha256().digest().hex \
()
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
 --> src/mdtest_snippet.py:4:1
  |
4 | / sha256().digest().hex \
5 | | ()
  | |__^
help: Replace with `.hexdigest()`
  |
3 | # snapshot: hashlib-digest-hex
  - sha256().digest().hex \
  - ()
4 + sha256().hexdigest()
  |
```

## Deleted comments

Comments removed with the attribute or its argument list make the fix unsafe.

```py
from hashlib import sha256

digest = (
    # snapshot: hashlib-digest-hex
    sha256().digest()  # comment
    .hex()
)

# snapshot: hashlib-digest-hex
(sha256().digest().hex)(  # comment
)
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
 --> src/mdtest_snippet.py:5:5
  |
5 | /     sha256().digest()  # comment
6 | |     .hex()
  | |__________^
help: Replace with `.hexdigest()`
  |
4 |     # snapshot: hashlib-digest-hex
  -     sha256().digest()  # comment
  -     .hex()
5 +     sha256().hexdigest()
6 | )
  |
note: This is an unsafe fix and may change runtime behavior

error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:10:1
   |
10 | / (sha256().digest().hex)(  # comment
11 | | )
   | |_^
help: Replace with `.hexdigest()`
   |
9  | # snapshot: hashlib-digest-hex
   - (sha256().digest().hex)(  # comment
   - )
10 + (sha256().hexdigest())
   |
note: This is an unsafe fix and may change runtime behavior
```

## String annotations

The fix is unsafe if removing `.hex()` deletes a comment.

```py
from hashlib import sha256
from typing import Annotated

# snapshot: hashlib-digest-hex
digest: """Annotated[str, sha256().digest().hex(
    # comment
)]"""
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
 --> src/mdtest_snippet.py:5:27
  |
5 |   digest: """Annotated[str, sha256().digest().hex(
  |  ___________________________^
6 | |     # comment
7 | | )]"""
  | |_^
help: Replace with `.hexdigest()`
  |
4 | # snapshot: hashlib-digest-hex
  - digest: """Annotated[str, sha256().digest().hex(
  -     # comment
  - )]"""
5 + digest: """Annotated[str, sha256().hexdigest()]"""
6 | # snapshot: hashlib-digest-hex
  |
note: This is an unsafe fix and may change runtime behavior
```

Escapes can make source offsets unreliable, so Ruff reports the diagnostic without a fix.

```py
# snapshot: hashlib-digest-hex
escaped: "Annotated[str, sha256(b\"hello\").digest().hex()]"
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
 --> src/mdtest_snippet.py:9:10
  |
9 | escaped: "Annotated[str, sha256(b\"hello\").digest().hex()]"
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
```

Implicit concatenation can also change source offsets.

```py
# snapshot: hashlib-digest-hex
joined: "Annotated[str, sha256().dig" "est().hex()]"
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:11:9
   |
11 | joined: "Annotated[str, sha256().dig" "est().hex()]"
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
```

The fix uses the annotation's tokens even when visiting a deferred lambda body.

```py
# snapshot: hashlib-digest-hex
callback: "Annotated[str, lambda: (sha256().digest()).hex()]"
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:13:35
   |
13 | callback: "Annotated[str, lambda: (sha256().digest()).hex()]"
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
12 | # snapshot: hashlib-digest-hex
   - callback: "Annotated[str, lambda: (sha256().digest()).hex()]"
13 + callback: "Annotated[str, lambda: (sha256().hexdigest())]"
14 | # snapshot: hashlib-digest-hex
   |
```

A lambda in an implicitly concatenated annotation still gets no fix.

```py
# snapshot: hashlib-digest-hex
other: "Annotated[str, lambda: sha256().dig" "est().hex()]"
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:15:8
   |
15 | other: "Annotated[str, lambda: sha256().dig" "est().hex()]"
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
```
