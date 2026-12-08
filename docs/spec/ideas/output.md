# Output (idea)

```
cmd >e           stdout to stderr                       (wip)
cmd >n           stdout thrown away                     (wip)
cmd e>o          stderr to stdout                       (wip)
cmd e>n          stderr thrown away                     (wip)
cmd o+e>n        both thrown away                       (wip)
cmd > FILE       stdout to a file, replacing it
cmd >> FILE      stdout added to the end of a file
cmd e> FILE      stderr to a file
a | b            a's stdout into b's stdin
```

- Redirections go after the command and its words (wip), and are read together, so their order does not
  matter.
- After `>`, the letters `e`, `o` and `n` are always streams; a file named `e` is written `./e`.
- A program's bytes are written unchanged; wsh's own text, such as `echo`'s, as UTF-8 without a BOM.
- `|` passes text and bytes between commands; `$(a | b)` gives the last one's output. A failure in any of
  them fails the pipe.

## Why

- The command first, where its output goes after: read left to right, as in wip.
- `echo … >e` writes to stderr with no second command and no option, as [echo](../commands/echo.md) wants.

## Open

- Whether `>e` and `> e` are both allowed, or the formatter writes one.
