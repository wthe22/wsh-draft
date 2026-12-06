# Commands

What every command has in common. Each builtin has its own file: [spec](../README.md#commands).

## Usage

```
COMMAND [OPTIONS] [ARGS...]
COMMAND --help
```

### Details

- Every command shows its help when `--help` is given.
- A command can return a value: `input` gives the line it reads ([input](input.md)).
- Only an unquoted word written in the script can be an option ([argparse](argparse.md)).

## Not decided

- Which builtins wsh has. The drafts have `clear`, `exit`, `sleep`, `cd`, `pause`, `glob` and `mkdir`.
- Whether `-h` shows help too.
- The exit statuses every command shares. The drafts' template: 0 success, 1 failure, 2 invalid argument, 3
  and on for the command's own failures.

## Change history

- **2026-12-06:** every command shows its help when `--help` is given.
- **2026-12-05:** a command can return a value, as `input` does.
- **Earlier drafts:** builtins such as `clear`, `echo`, `cd`, `sleep`, `exit`, `help`, each with its name,
  usage, description, exit statuses and declared arguments; a line whose first word is not a builtin runs a
  program ([drafts](../../drafts/subjects.md#commands)).
