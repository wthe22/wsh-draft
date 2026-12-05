# String

**Source:** the owner's string page (2026-07-05), split by subject into this folder.

## Overview

Single line strings:
- Double quote strings `(")` (supports escape sequences)
- Backquote strings ```(`)``` (used like literal strings)

Multi-line strings:
- Triple doublequote strings `(""")` (supports escape sequences, dedent)
- Triple backquote strings ````(```)```` (literal string, dedent)

Double quoted strings:
Standard double quoted strings (supports escape sequences)

Backquoted strings:
Almost like literal string.
What you see is what you get.
But if you absolutely must use backquotes,
there is a way... (just double it)


Backslash escape sequences:
```
\b         - backspace       (U+0008)
\t         - tab             (U+0009)
\n         - linefeed        (U+000A)
\f         - form feed       (U+000C)
\r         - carriage return (U+000D)
\e         - escape          (U+001B)
\"         - quote           (U+0022)
\\         - backslash       (U+005C)
\xHH       - unicode         (U+00HH)
\uHHHH     - unicode         (U+HHHH)
\UHHHHHHHH - unicode         (U+HHHHHHHH)
```

## Pages

| Page | Covers |
|---|---|
| [single-line](single-line.md) | Examples: unquoted, double-quoted and backquoted strings; escaping; escape sequences |
| [multi-line](multi-line.md) | Examples: triple quotes, dedent, escape sequences, blank lines, the base indentation level |
| [methods](methods.md) | String methods and string operations |
| [interpolation](interpolation.md) | String interpolation |
