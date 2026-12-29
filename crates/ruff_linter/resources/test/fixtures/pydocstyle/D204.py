class Parenthesized:
    ("""A parenthesized docstring.""")
    def method(self):
        pass


class Multiline:
    (
        """A docstring with a trailing comment."""
    )  # Keep this comment.
    value = 1


class SameLine:
    ("""A docstring followed by a statement."""); value = 1


class DocstringOnly:
    ("""The only statement in the class.""")


class InlineSuite: (
    """An inline class suite."""
); value = 1
