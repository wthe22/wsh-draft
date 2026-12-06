# Commands

What a command is, and the builtin commands of the drafts. Statements, which can be used in computations:
[statements](../statements/README.md).

## Spec

**Source:** the owner, 2026-12-05; what a computation is and `--help`, 2026-12-06.

- A computation works out a value without touching anything outside the script: it does not ask the user or
  write to the screen. A calculation and a formula inside another program are computations.
- A command is not allowed in a computation: `echo`, `clear`, `input`.
- A command can still return a value: [input](input.md).
- Every command shows its help when `--help` is given.

## Notes

> **Not decided:** how the two groups of commands, usable in computations and not, are named.
> [datetime](datetime.md) is a command usable in computations (the owner, 2026-12-06); until the groups are
> named, it is the exception to "a command is not allowed in a computation".

> **Inferred:** `argparse` is a command. The owner listed it among the commands before commands and
> statements were split, and has not placed it since.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| Commands (cannot be used in computations) apart from statements (can be) | accepted | 2026-12-05 | The owner's proposal; the owner thinks it necessary |
| "Cannot be used in computations" means not allowed in computations (a calculation, a formula inside another program), not that a command gives no value | accepted | 2026-12-05 | `input` returns a value and the owner's `match` example uses it; quite a good definition for now (the owner) |
| The word "pure" in "pure computations" | rejected | 2026-12-06 | To programmers a pure function always gives the same result, which `$random` breaks; "computation" alone, defined once (the owner) |
| Every command shows its help when `--help` is given | accepted | 2026-12-06 | The owner, when `input -h` was taken from hidden input. Whether `-h` is help too is not decided; the argparse drafts give help `-h` and `--help` |

### In the earlier drafts

**Builtins:**

| Source | Commands |
|---|---|
| `wsh-spec.sh` | `clear`, `echo [-n] [-c] [strings]`, `set`, `unset var`, `sleep ms`, `read`, `exit`, `random`, `true`, `false`; marked with `?`, not settled: `pause`, `call`, `pass` |
| v1 code (runs) | `cd [path]`, `clear`, `echo [-n] [strings]`, `exit [status]`, `help [command]`, `read variable`, `run script`, `set key op value`, `sleep ms` |
| the samples | `call fn args`, `return`, `input -m "1 + 1 = ?"`, `glob [-d] pattern`, `mkdir`, `pause`, `echo -e`, `echo -c <bg><fg>` (colours by two hex digits), `argparse` |

`sleep` takes milliseconds. What the `?` on `pause?`, `call?` and `pass?` means is not written.

**The shape of a command.** Each v1 command is one record (the owner's template, inferred):

- **Name, usage and description**, which `help` prints: `echo [-n] [strings]`, "Display a line of text".
- **Its own exit statuses:** 0 success, 1 failure, 2 invalid argument, and 3 onward for its own failures
  (`set`: incompatible types 3, division by zero 4; `run`: cannot open 3).
- **Its arguments declared once**, read into a typed record before the command runs; a bad argument prints
  `name: message` and returns 2. How a command declares them: [argparse](argparse.md).

**Running a program.** In the v1 engine, a line whose first word is not a builtin runs as a program, with the
values as text, sharing wsh's input and output; its exit status is returned
([engine](../../drafts/engine.md#engine-v1)).
