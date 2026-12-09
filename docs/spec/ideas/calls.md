# Calls (idea)

```
name WORD... [--option VALUE] [--flag]     Run a builtin, the script's function or a program
$(name WORD...)                            The same, giving its value
run $prog WORD...                          Run a program whose name is a value (wip)
```

## Functions

```
fn name(a: T, b: T = default, flag: bool = false) -> R { … }
```

- A function is called as a command: `setup_venv $dir 3.14`, and `$(python_version)` for its value (wip).
- A parameter with no default is positional. One with a default is an option, `--b VALUE`. A `bool` with
  default `false` is a flag, `--flag`. `_` in a name is `-` in its option: `dry_run` is `--dry-run`.
- A last positional `list[T]` takes the remaining words.
- `--name=$value` gives an option a value from a variable; the option's name is always written.
- Each word is read by its parameter's type: `3.14` given to `py: ver` is the version 3.14, not the number
  3.14. A word written in the script is checked before running.
- A function gives `return VALUE`, or its body's last expression line. Without `-> R` it gives nothing, and
  `$(f)` is an error before running.

## main

- `fn main(…)`'s parameters are the script's arguments: `wsh backup.sh survival --keep 3`.
- `--help` is made from the signature: the comment right above `fn main` describes the script, and the
  comment after a parameter describes it. Example: [backup.sh](../../../samples/ai-draft-1/backup.sh).

## `$( )`

- Gives a function's return value, a builtin's value (`$(input)`), or a program's stdout as text with its last
  line ending removed. stderr goes to the terminal.
- Runs in the same context: no subshell (wip).

## Programs

- A word is one argument: never split, never a file pattern. `*` is text; `$(glob *.log)` gives the files.
- A list gives one argument per item: `rm $(glob *.tmp)`.
- A builtin or function with a program's name hides it, with a warning; `run python` runs the program.

## Why

- One way to call everything; the script's functions read like the programs it glues (YSH, PowerShell).
- The signature is the argument parser, so a tool gets its help for free (Python's Typer, Nushell's
  `def main`).

## Open

- Inside a formula a call reads heavier: `$(contrast $a $b)`, where other languages write `contrast(a, b)`.
