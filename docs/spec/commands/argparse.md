# argparse

Declaring the arguments a command or function takes, and parsing them.

## Spec

**Source:** the owner, 2026-12-06.

- Only an unquoted word can be an option. A quoted word is never an option.
- A value from a variable is not an option: `echo $x`, with `x` holding `-n`, writes `-n`. A special syntax
  makes a value an option.

## Notes

> **Inferred:** `echo "-n"` writes `-n`.

> **Not decided:** the special syntax that makes a value an option. The owner has one in mind; it is not
> written yet. `$!( … )` in `argparse-v1.sh` wraps `argparse` calls and may be something else.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| Only an unquoted word can be an option; a quoted word never is | accepted | 2026-12-06 | Rules out many unexpected problems (the owner). In bash quotes do not matter: `echo "-n"` writes nothing, and a variable holding `-n` does the same |
| A value from a variable is never an option, only a word written in the script | accepted | 2026-12-06 | The owner has a special syntax for a value meant as an option |

### In the earlier drafts

**The argument parser** is the owner's `spec.rs`, tested in `test_argparser.rs` by describing `reddit` (an
example), `apt-get` and `pacman`. The code as built: [engine](../../drafts/engine.md#argument-parser-v2).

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

**In a script.** `argparse-v1.sh` declares a function's arguments with an `argparse` command, then parses
`${args}` with the spec:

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
- **Words seen once, not explained:** `toggle` and `opt` before the kind (`"toggle opt [a|]"`, `ping`), and
  `--group-subcommands-as "operation"` (`pacman`).
- **The parsed result** is a mapping, read as `$args.status` and matched with `match`.

**Probably a slip:** `test_argparser.rs` gives `apt-get` the positionals of `reddit`.
