# argparse

Declaring the arguments a command or function takes, and parsing them.

## Usage

Nothing decided yet on the `argparse` command.

### Details

- Only an unquoted word written in the script can be an option. A quoted word never is.
- A value from a variable is never an option. A special syntax makes a value an option.

## Examples

```
echo -n "Loading..."     # -n is an option
echo "-n"                # -n

set x = "-n"
echo $x                  # -n
```

## Notes

- In bash, `echo "-n"` prints nothing; in wsh it prints `-n`.

## Not decided

- The special syntax that makes a value an option: the owner has one in mind, not written yet. `$!( … )` in
  `argparse-v1.sh` may be something else.
- The `argparse` command. The drafts have a full parser: flags of seven kinds, positionals, groups,
  subcommands ([drafts](../../drafts/subjects.md#argparse)).

## Change history

- **2026-12-06:** only an unquoted word written in the script can be an option.
- **Earlier drafts:** the owner's argument parser (`spec.rs`), and `argparse-v1.sh` declaring a function's
  arguments with an `argparse` command ([drafts](../../drafts/subjects.md#argparse)).

## Design principles

- **Text stays text.** A quoted word or a variable's value is never read as an option, which rules out many
  unexpected problems.

## Rejected ideas

| Idea | Why not |
|---|---|
| Quotes not changing what is an option, as in bash: `echo "-n"` prints nothing | Rules out many unexpected problems (the owner) |
| A variable's value read as an option, as in bash | The owner has a special syntax for a value meant as an option |
