# dbg

## Usage

```
dbg COMMAND [ARGS...]

Run the command only when the script is run with --debug.
```

## Examples

```
dbg echo $"count: {count}"     # printed only when debugging
```

## Not decided

The owner decides these later. The agent's recommendations:

- Whose `--debug`: wsh's (`wsh --debug script.sh`), so it never clashes with a script's own `--debug`.
- Where its output goes: stderr. Inside a function called as `$( … )`, a `dbg echo` to stdout would become
  part of the function's result.
- Whether a `dbg` line is checked when debug is off: yes, so a misspelt name is found before every run.

## Change history

- **2026-12-06:** `dbg COMMAND` runs the command only when debugging (the owner's scratchpad prototype).
