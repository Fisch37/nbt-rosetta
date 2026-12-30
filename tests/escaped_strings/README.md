This test checks for correct parsing of escaped string characters.
Only (unescaped) `"` characters should start and end a string
(unless it is unquoted in which case quotes are not allowed at all).
Escape sequences of quotes do not count as quotes to end a string.

The test SNBT was generated with the following Python script:
```py
# Duplicating the `"` and `'` characters to make them more likely
possible_quotes = ['"', "'", '"', "'", '"', "'", "\\x27", "\\x22", "\\u0027", "\\u0022", "\\U00000027", "\\U00000022"]
alphabet = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"

from random import randrange, choice
def segment():
    segment_length = randrange(1, 12)
    true_quote = choice(("'", '"'))
    s = ""
    for _ in range(segment_length):
        for _ in range(randrange(0,3)):
            q = choice(possible_quotes)
            if q == true_quote:
                q = "\\" + q
            s += q
        if choice((True, False)):
            s += ","
        for _ in range(randrange(0, 10)):
            s += choice(alphabet)
        for _ in range(randrange(0,3)):
            q = choice(possible_quotes)
            if q == true_quote:
                q = "\\" + q
            s += q
        if choice((True, False)):
            s += ","
    return true_quote + s + true_quote

print("[" + ",".join(segment() for _ in range(20)) + "]")
```