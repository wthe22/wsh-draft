# dbg

Running a command only when debugging.

## Spec

**Source:** the owner, 2026-12-06: the scratchpad prototype (`sample-draft.sh`).

- `dbg <command>` runs the command only when the script is run with `--debug`.

## Discussion

### Open

The owner decides later (2026-12-06). The agent's recommendations:

- **Whose `--debug`:** wsh's (`wsh --debug script.sh`), so it never clashes with a script that has its own
  `--debug` option ([argparse](argparse.md)).
- **Where its output goes:** to stderr. Inside a function called as `$( … )`, a `dbg echo $x` writing to
  stdout would become part of the function's result, so a debug run would compute something else.
- **Checked when debug is off:** yes, so a misspelt name in a `dbg` line is found before every run, not only
  debug runs.

### In other languages

Rust's `dbg!(x)` writes the file, the line, the expression and its value to stderr, and returns the value.
Python's `f"{x=}"` writes `x=5`.
