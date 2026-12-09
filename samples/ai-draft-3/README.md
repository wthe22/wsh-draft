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

Grammar the samples needed. Everything else is as in draft 2, but for the changes below.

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

## Decided by the agent

The owner left these to the agent (2026-12-10).

- Subcommands are `fn main WORD(…)`, as Nushell's `def "main add"`. Each has its own typed parameters and
  `--help`, and reads as it is typed: `wsh todo.sh add`. A `sub` keyword would add a word for nothing, and a
  `match` in `main` loses the typed parameters.
- `ok` is a builtin, so it needs no form of its own.
- Only builtins take a block, for now; the script's own functions may later (`retry 3 { … }`).

## Changed from draft 2

- `if not WORD`, as wip writes it: `if not $file.exists()`. A longer condition still takes `$[ ]`:
  `if $[not $task.done and $task.due != none]`.
- A struct is written `$Task(text: $text, due: $due)`, as the decided [struct](../../docs/spec/types/struct.md)
  has it. Drafts 1 and 2 made a map into a struct where the type was known; that map changed type by its
  place, which draft 2's literal rules rule out. Data from outside, such as `json read`, is still read into
  the struct, as text is read into a version.

## Where the drafts differ from the owner's decisions

Kept because the agent finds them better:

- A function is called as a command, without `$`: `save $tasks`, and `$(load)` for its value.
  [fn](../../docs/spec/statements/fn.md) says never; wip calls `setup_venv .venv "3.14"` this way, and the
  script's functions then read like the programs around them.
- Operators work inside `$x[…]` and `$x.f(…)` too, not only in `$[ ]`: `$s[$i + 1]`. They belong to a `$`
  form, so the switch is still seen.
- A statement takes one word: `set msg = Hello World` is an error, where
  [string](../../docs/spec/types/string.md) calls `Hello World` an unquoted string. Otherwise
  `set n = $n * 2` would quietly be the text `3 * 2`.
- Redirection goes after the command, as in wip: `echo … >e`, `>n`, `> FILE`, in place of `1>&2 echo …`
  ([echo](../../docs/spec/commands/echo.md)). The owner is still working on it.
- `for [key, value] in $map` takes each pair apart in the loop's head;
  [for](../../docs/spec/expression/for.md) does it in the body with `set [key, value] = $pair`.
- A method names `self` first; wip writes `fn total()`.

## Not covered yet

Running another script and bringing in its names; programs in the background; reading stdin; Ctrl+C.

Made up for these samples: `json read` and `json write`, `mktemp`, `copy`, `$(date)` giving today, and the
methods `.enumerate()`, `.get()`, `.sort_by_value()`, `.reverse()` and `.join()` on a path. `clip` is
Windows's program that copies its input to the clipboard.
