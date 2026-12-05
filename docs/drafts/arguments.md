# Commands and arguments in the drafts

The builtin commands, the shape of a command, and the argument parser that reads a command's arguments.
`set` is on [values](values.md#set).

## Builtins

| Source | Commands |
|---|---|
| `wsh-spec.sh` | `clear`, `echo [-n] [-c] [strings]`, `set`, `unset var`, `sleep ms`, `read`, `exit`, `random`, `true`, `false`; marked with `?`, not settled: `pause`, `call`, `pass` |
| v1 code (runs) | `cd [path]`, `clear`, `echo [-n] [strings]`, `exit [status]`, `help [command]`, `read variable`, `run script`, `set key op value`, `sleep ms` |
| the samples | `call fn args`, `return`, `input -m "1 + 1 = ?"`, `glob [-d] pattern`, `mkdir`, `pause`, `echo -e`, `echo -c <bg><fg>` (colours by two hex digits), `argparse` |

`read` reads one line from the input; the samples write it as a value, `set year = $(read)`. `sleep` takes
milliseconds.

## The shape of a command

Each v1 command is one record (owner's template, inferred):

- **Name, usage and description**, which `help` prints: `echo [-n] [strings]`, "Display a line of text".
- **Its own exit statuses:** 0 success, 1 failure, 2 invalid argument, and 3 onward for its own failures
  (`set`: incompatible types 3, division by zero 4; `run`: cannot open 3).
- **Its arguments declared once**, read into a typed record before the command runs; a bad argument prints
  `name: message` and returns 2.

## The argument parser

The owner's `spec.rs`, tested in `test_argparser.rs` by describing `reddit` (an example), `apt-get` and
`pacman`.

**Flags.** Each has a name (the key its value is read by), short letters and long names with aliases
(`-m`, `-M`, `--male`), a value name for help (`AGE`), and a description. Kinds:

| Kind | Does | Example |
|---|---|---|
| flag | true when present | `--version` |
| count | counts repeats | `-vvv` |
| store | takes one value | `-a 26`, `--age 26` |
| list | takes a value each time it appears | `--include lib --include src` |
| number | a number written as a flag, at most one, with no letters of its own | `head -5` |
| help | prints help | `-h`, `--help` |
| subcommand | switches to a subcommand | `pacman -S` |

**Positionals** are filled in order. Then:

- **remainder:** every argument after the positionals (`reddit`'s post text);
- **passthrough:** every argument after `--`.

**Groups:** mutually exclusive flags (`--male`, `--female`), and a group naming the subcommand chosen
(`pacman`'s operation).

**Subcommands** are started by a flag (`pacman -S`) or by a positional (`git commit`), never both in one
spec. Each has its own flags, positionals, remainder, passthrough, groups and nested subcommands. In the
AI's parser, a started subcommand's flags add to the ones already active and its positionals replace them.

**Settings:** the short and long flag prefixes (`-` and `--` by default), and whether flags stop being read
after the first positional.

**Checked when the spec is built, before any argument is read:** a duplicate name or flag, a second help or
number flag, a number flag with letters, a flag with no letters, flag and positional subcommand triggers
mixed, subcommands with no trigger, a subcommand whose trigger flag does not exist.

## In a script

`argparse-v1.sh` declares a function's arguments with an `argparse` command, then parses `${args}` with the
spec:

```
fn reddit-post {
    set --const argspec = $(argparse --name "reddit"
        --flags {
            "help": "help [h|help]",
            "verbose": "count [v|verbose]",
            "age_male": "store [mM|] AGE",
            "age_female": "store [fF|] AGE",
        }
        --mutually-exclusive { "gender": ["age_male" "age_female"] }
        --positionals ["title" "username"]
        --remainder "text"
    )
    set args = $(echo $argspec | argparse parse -- ${args})
}
reddit-post "Question" anon -M 26 "Am I wrong?"
```

- **A flag in one string:** its kind, `[short letters|long names]` (aliases by space: `[|skip iseek]`), then
  its value name.
- **`key=value` arguments** as `dd` takes them: `--kv { "input_file": "store [|if] FILE", … }`, so
  `dd if=/dev/sda of=/dev/sdb bs=4M status=progress` reads; `--kv-sep " ="` sets the separators.
- **Words seen once:** `toggle` and `opt` before the kind (`"toggle opt [a|]"`, `ping`), and
  `--group-subcommands-as "operation"` (`pacman`).
- **The parsed result** is a mapping, read as `$args.status` and matched with `match`.
