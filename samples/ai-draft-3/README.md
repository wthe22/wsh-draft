# AI draft 3

The agent's third draft, written on 2026-12-10: more use cases, in the syntax of
[draft 2](../ai-draft-2/README.md), which the owner found quite solid. Nothing here is decided. The samples
are short, so the whole language can be read in one sitting.

| File | Job | Shows |
|---|---|---|
| `todo.sh` | A to-do list kept in a JSON file | subcommands, `T \| none`, a list changed and saved |
| `wait-ready.sh` | Wait for a server, then run the tests | `loop` and `break`, a program's success as a bool, `$env` |
| `build.sh` | Build two parts and pack them in a zip | `cd` with a block, `defer`, a list as arguments |
| `logstats.sh` | Count a log's errors by kind | counting in a map, a table, a value sent into a program |
| `units.sh` | Write config files from one template | multi-line text with values, a value written to a file |

## New in draft 3

Grammar the samples needed. Everything else is as in draft 2.

```
fn main add(text: str) { … }     A subcommand: wsh todo.sh add "Buy milk"
$(ok curl -fs $url)              true when the command succeeds, false when it fails
cd web { npm run build }         A builtin taking a block: the block runs in web/
defer rm -r $tmp                 Runs when the function ends, whether it succeeds or fails
$table | clip                    A value line sent into a program, one line per item,
$(unit $app) > $file             or into a file
$"""…{name}…"""                  Multi-line text with values, dedented as """…"""
```

- `fn main WORD(…)` is a subcommand. Its comment and parameters make its `--help`, and `wsh todo.sh --help`
  lists the subcommands.
- `ok` gives a bool and never stops the script, so a program's success is one word in an `if`.
- `cd DIR { … }` goes back to where it was after the block, even after a failure.
- Several `defer`s in a function run last first.
- A function's value is not its output: `unit $app > $file` writes nothing, since `unit` gives its text and
  prints nothing.

## Open

- The subcommand form: `fn main add`, as Nushell's `def "main add"`; a `sub` keyword; or a `match` in `main`.
- `ok` as a builtin, or a form of its own.
- Whether the script's own functions can take a block too: `retry 3 { … }`.

## Not covered yet

Running another script and bringing in its names; programs in the background; reading stdin; Ctrl+C.

Made up for these samples: `json read` and `json write`, `mktemp`, `copy`, `$(date)` giving today, and the
methods `.enumerate()`, `.get()`, `.sort_by_value()`, `.reverse()` and `.join()` on a path. `clip` is
Windows's program that copies its input to the clipboard.
