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

### Subcommands: `fn main add(…)`

One script with several actions, each with its own arguments and help, the way `git commit` and `git push`
are actions of one program. Each `fn main WORD` is one action: `wsh todo.sh add "Buy milk"` runs
`main add`. Its comment and parameters make its `--help`, and `wsh todo.sh --help` lists the actions.
Found in: Nushell (`def "main add"`, the same idea), Python's Typer (`@app.command()`), Rust's clap
(`#[derive(Subcommand)]`).

### `ok`: a program's yes or no

In wsh a program that fails stops the script. But some programs answer a question with their exit status,
where "no" is not an error: `git diff --quiet` exits 1 when there are changes. `$(ok git diff --quiet)` runs
the program and gives `true` or `false`, never stopping the script, so the answer can go in an `if`. Found in:
bash and fish, where `if git diff --quiet` does this; Ruby's `system("…")`, which gives true or false.

### `cd DIR { … }`: work in another folder, then come back

`cd web { npm run build }` runs the block in `web/`, and the script is back where it was when the block
ends, even when a command in it fails. With a plain `cd web` and `cd ..` later, a failure in between leaves
the rest of the script in the wrong folder. Found in: Ruby (`Dir.chdir("web") do … end`), Python 3.11
(`with contextlib.chdir("web"):`); bash gets it from a subshell, `(cd web && npm run build)`.

### `defer`: clean up when the function ends

`defer rm -r $tmp` runs `rm -r $tmp` when the function ends, however it ends: finished, returned early, or
stopped by a failure. The clean-up is written right after what it cleans up, so no way out of the function
can forget it. Several `defer`s run last first, the order things are usually undone in. Found in: Go (the
same); Swift and Zig, at the end of the block; Python and Java get it with `try … finally`, bash with
`trap … EXIT`.

### A value sent into a program or a file

A line starting with a value can go on with `|` into a program's input, `$table | clip`, or with `>` into a
file, `$(unit $app) > $file`. A list goes one line per item. bash has to print the value first:
`echo "$x" | clip`. Found in: PowerShell and Nushell, where a pipeline can start with a value.

A function's value is not its output: `unit $app > $file` writes nothing, since `unit` gives its text and
prints nothing.

### `$"""…"""`: multi-line text with values

Several lines of text with `{name}` filled in, for a template such as a config file. The indent every line
shares is removed, so the text can sit indented in the code and still start at the left in the file. Found
in: C# 11 (`$"""…"""`, the same form), Kotlin (`"""…""".trimIndent()`), Python (`f"""…"""` with
`textwrap.dedent`); bash's here-documents (`<<EOF`).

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
