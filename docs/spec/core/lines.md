# Lines

Lines, comments, continuing a line, chaining and redirection.

## Spec

**Source:** the owner, 2026-12-06.

- Only `#` starts a comment, for now.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `//` as a comment, as in the owner's prototype `sample-draft.sh` | rejected for now | 2026-12-06 | In an unquoted word it would cut a URL: `echo See https://example.com`. The owner finds `//` more convenient and may write it by habit, so it is pointed out when seen |

### Open

- **Redirection:** the owner is working on its syntax; `echo` writes to stderr with a syntax like `1>&2`
  meanwhile, not final (2026-12-06, [echo](../commands/echo.md#spec)).

### In the earlier drafts

- **A line is a command:** its first word names a builtin, a function or a program; the rest are its
  arguments, separated by spaces. `echo What do you want to do?` needs no quotes.
- **`#` starts a comment** to the end of the line.
- **`\` at the end of a line** continues it (`mcsm.sh`); inside `$( … )` a command may also span lines.
- **Chaining** as in shells: `echo Invalid year && continue`, `set x = $( … ) || return 2`.
- **Redirection** is written in front: `1>&2 echo Server not found`.
- **Newlines** are LF or CRLF (the owner's lexer).
- **The v1 engine**, the only code that runs, skips blank lines and lines starting with `#`, and runs one line
  at a time: [engine](../../drafts/engine.md#engine-v1).
