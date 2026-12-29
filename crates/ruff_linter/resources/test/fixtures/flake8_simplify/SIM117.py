def nested(x):
    \
  with A():
        with B():
            if x:
                print(x)


async def f():
    with A():
        with B():
             \
    async with C():
                async with D():
                    pass


def continued_dedent(x):
    with A():
        with B():
            if x:
                print(x)
            \
                print("always")


def tab_indented():
	\
    with A():
            with B():
                pass
