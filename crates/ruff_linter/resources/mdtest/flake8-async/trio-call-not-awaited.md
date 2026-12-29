# `trio-call-not-awaited` (`ASYNC105`)

```toml
target-version = "py315"
lint.select = ["ASYNC105"]
```

## Trio calls

Awaited Trio async calls and synchronous `trio.run` are accepted.

```py
import trio


async def func() -> None:
    trio.run(foo)  # OK, not async

    await trio.aclose_forcefully(foo)
    await trio.open_file(foo)
    await trio.open_ssl_over_tcp_listeners(foo, foo)
    await trio.open_ssl_over_tcp_stream(foo, foo)
    await trio.open_tcp_listeners(foo)
    await trio.open_tcp_stream(foo, foo)
    await trio.open_unix_socket(foo)
    await trio.run_process(foo)
    await trio.sleep(5)
    await trio.sleep_until(5)
    await trio.lowlevel.cancel_shielded_checkpoint()
    await trio.lowlevel.checkpoint()
    await trio.lowlevel.checkpoint_if_cancelled()
    await trio.lowlevel.open_process(foo)
    await trio.lowlevel.permanently_detach_coroutine_object(foo)
    await trio.lowlevel.reattach_detached_coroutine_object(foo, foo)
    await trio.lowlevel.temporarily_detach_coroutine_object(foo)
    await trio.lowlevel.wait_readable(foo)
    await trio.lowlevel.wait_task_rescheduled(foo)
    await trio.lowlevel.wait_writable(foo)
```

Recognized unawaited Trio calls are reported and have an unsafe fix that inserts `await`.
`trio.sleep_until` is outside this rule.

```py
async def func() -> None:
    # snapshot: trio-call-not-awaited
    trio.aclose_forcefully(foo)

    # error: [trio-call-not-awaited] "Call to `trio.open_file` is not immediately awaited"
    trio.open_file(foo)

    # error: [trio-call-not-awaited] "Call to `trio.open_ssl_over_tcp_listeners` is not immediately awaited"
    trio.open_ssl_over_tcp_listeners(foo, foo)

    # error: [trio-call-not-awaited] "Call to `trio.open_ssl_over_tcp_stream` is not immediately awaited"
    trio.open_ssl_over_tcp_stream(foo, foo)

    # error: [trio-call-not-awaited] "Call to `trio.open_tcp_listeners` is not immediately awaited"
    trio.open_tcp_listeners(foo)

    # error: [trio-call-not-awaited] "Call to `trio.open_tcp_stream` is not immediately awaited"
    trio.open_tcp_stream(foo, foo)

    # error: [trio-call-not-awaited] "Call to `trio.open_unix_socket` is not immediately awaited"
    trio.open_unix_socket(foo)

    # error: [trio-call-not-awaited] "Call to `trio.run_process` is not immediately awaited"
    trio.run_process(foo)

    # error: [trio-call-not-awaited] "Call to `trio.serve_listeners` is not immediately awaited"
    trio.serve_listeners(foo, foo)

    # error: [trio-call-not-awaited] "Call to `trio.serve_ssl_over_tcp` is not immediately awaited"
    trio.serve_ssl_over_tcp(foo, foo, foo)

    # error: [trio-call-not-awaited] "Call to `trio.serve_tcp` is not immediately awaited"
    trio.serve_tcp(foo, foo)
    # error: [trio-call-not-awaited] "Call to `trio.sleep` is not immediately awaited"
    trio.sleep(foo)

    # error: [trio-call-not-awaited] "Call to `trio.sleep_forever` is not immediately awaited"
    trio.sleep_forever()
    trio.sleep_until(foo)
```

```snapshot
error[ASYNC105]: Call to `trio.aclose_forcefully` is not immediately awaited
  --> src/mdtest_snippet.py:29:5
   |
29 |     trio.aclose_forcefully(foo)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `await`
   |
28 |     # snapshot: trio-call-not-awaited
   -     trio.aclose_forcefully(foo)
29 +     await trio.aclose_forcefully(foo)
30 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The same check applies to async functions in `trio.lowlevel`.

```py
async def func() -> None:
    # snapshot: trio-call-not-awaited
    trio.lowlevel.cancel_shielded_checkpoint()

    # error: [trio-call-not-awaited] "Call to `trio.lowlevel.checkpoint` is not immediately awaited"
    trio.lowlevel.checkpoint()

    # error: [trio-call-not-awaited] "Call to `trio.lowlevel.checkpoint_if_cancelled` is not immediately awaited"
    trio.lowlevel.checkpoint_if_cancelled()

    # error: [trio-call-not-awaited] "Call to `trio.lowlevel.open_process` is not immediately awaited"
    trio.lowlevel.open_process()

    # error: [trio-call-not-awaited] "Call to `trio.lowlevel.permanently_detach_coroutine_object` is not immediately awaited"
    trio.lowlevel.permanently_detach_coroutine_object(foo)

    # error: [trio-call-not-awaited] "Call to `trio.lowlevel.reattach_detached_coroutine_object` is not immediately awaited"
    trio.lowlevel.reattach_detached_coroutine_object(foo, foo)

    # error: [trio-call-not-awaited] "Call to `trio.lowlevel.temporarily_detach_coroutine_object` is not immediately awaited"
    trio.lowlevel.temporarily_detach_coroutine_object(foo)

    # error: [trio-call-not-awaited] "Call to `trio.lowlevel.wait_readable` is not immediately awaited"
    trio.lowlevel.wait_readable(foo)

    # error: [trio-call-not-awaited] "Call to `trio.lowlevel.wait_task_rescheduled` is not immediately awaited"
    trio.lowlevel.wait_task_rescheduled(foo)

    # error: [trio-call-not-awaited] "Call to `trio.lowlevel.wait_writable` is not immediately awaited"
    trio.lowlevel.wait_writable(foo)
```

```snapshot
error[ASYNC105]: Call to `trio.lowlevel.cancel_shielded_checkpoint` is not immediately awaited
  --> src/mdtest_snippet.py:68:5
   |
68 |     trio.lowlevel.cancel_shielded_checkpoint()
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `await`
   |
67 |     # snapshot: trio-call-not-awaited
   -     trio.lowlevel.cancel_shielded_checkpoint()
68 +     await trio.lowlevel.cancel_shielded_checkpoint()
69 |
   |
note: This is an unsafe fix and may change runtime behavior
```

An async context manager must await `trio.open_file` too.

```py
async def func() -> None:
    async with await trio.open_file(foo):  # Ok
        pass

    async with trio.open_file(foo):  # snapshot: trio-call-not-awaited
        pass
```

```snapshot
error[ASYNC105]: Call to `trio.open_file` is not immediately awaited
   --> src/mdtest_snippet.py:100:16
    |
100 |     async with trio.open_file(foo):  # snapshot: trio-call-not-awaited
    |                ^^^^^^^^^^^^^^^^^^^
help: Add `await`
    |
99  |
    -     async with trio.open_file(foo):  # snapshot: trio-call-not-awaited
100 +     async with await trio.open_file(foo):  # snapshot: trio-call-not-awaited
101 |         pass
    |
note: This is an unsafe fix and may change runtime behavior
```

A call in a synchronous function is reported without a fix.

```py
def func() -> None:
    # snapshot: trio-call-not-awaited
    trio.open_file(foo)
```

```snapshot
error[ASYNC105]: Call to `trio.open_file` is not immediately awaited
   --> src/mdtest_snippet.py:104:5
    |
104 |     trio.open_file(foo)
    |     ^^^^^^^^^^^^^^^^^^^
help: Add `await`
```

## Chained calls

The fix awaits the Trio call before accessing an attribute, indexing, or calling its result.

```py
import trio


async def func():
    # snapshot: trio-call-not-awaited
    await trio.open_file(  # Keep this comment.
        "data.txt"
    ).read()

    trio.open_tcp_listeners(8000)[0]  # error: [trio-call-not-awaited]
    trio.lowlevel.wait_task_rescheduled(abort_fn)()  # error: [trio-call-not-awaited]

    # snapshot: trio-call-not-awaited
    (trio.run_process(cmd)).returncode
```

```snapshot
error[ASYNC105]: Call to `trio.open_file` is not immediately awaited
 --> src/mdtest_snippet.py:6:11
  |
6 |       await trio.open_file(  # Keep this comment.
  |  ___________^
7 | |         "data.txt"
8 | |     ).read()
  | |_____^
help: Add `await`
  |
5 |     # snapshot: trio-call-not-awaited
  -     await trio.open_file(  # Keep this comment.
6 +     await (await trio.open_file(  # Keep this comment.
7 |         "data.txt"
  -     ).read()
8 +     )).read()
9 |
  |
note: This is an unsafe fix and may change runtime behavior

error[ASYNC105]: Call to `trio.run_process` is not immediately awaited
  --> src/mdtest_snippet.py:14:6
   |
14 |     (trio.run_process(cmd)).returncode
   |      ^^^^^^^^^^^^^^^^^^^^^
help: Add `await`
   |
13 |     # snapshot: trio-call-not-awaited
   -     (trio.run_process(cmd)).returncode
14 +     (await trio.run_process(cmd)).returncode
15 | async def func():
   |
note: This is an unsafe fix and may change runtime behavior
```

When the callee is parenthesized, `await` goes before its opening parenthesis.

```py
async def func():
    # snapshot: trio-call-not-awaited
    consume((trio.open_file)("data.txt"))
```

```snapshot
error[ASYNC105]: Call to `trio.open_file` is not immediately awaited
  --> src/mdtest_snippet.py:17:13
   |
17 |     consume((trio.open_file)("data.txt"))
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add `await`
   |
16 |     # snapshot: trio-call-not-awaited
   -     consume((trio.open_file)("data.txt"))
17 +     consume(await (trio.open_file)("data.txt"))
   |
note: This is an unsafe fix and may change runtime behavior
```
