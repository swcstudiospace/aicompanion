# Example of Non-AutoQC-Compliant Code


def f(x):
    return x + 1  # Magic number, no docs


class P:  # Single-letter name
    def m(self, y):
        if y > 0:  # No input validation
            return y
        else:  # No error handling
            return 0


def c(a, b, c, d, e):  # Too many params, arrow code
    if a:
        if b:
            if c:
                if d:
                    if e:
                        return a + b + c + d + e
