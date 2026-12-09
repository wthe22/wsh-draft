# AI draft 2

The agent's second draft, written on 2026-12-09 for the owner's concern with draft 1: a formula computes
after `set =` or `if`, but not in a command's words. Nothing here is decided. What this file does not
change is as in [draft 1](../ai-draft-1/README.md) and its [ideas](../../docs/spec/ideas/README.md).

## The rule

`$` is the only switch. Without `$` nothing computes, in a command or in a statement.

```
echo hello (world!)        # hello (world!)     no $: text
echo $n + 1                # 3 + 1              $n is a value; + and 1 are text
echo $[$n + 1]             # 4                  $[ ] computes
set n = $[$n * 2]          #                    the same in a statement
if $[$n > 3] { … }
if $done { … }             #                    one value needs no $[ ]
```

1. A statement takes words, as a command does: `set NAME = WORD`, `if WORD`, `for NAME in WORD`,
   `match WORD`, `return WORD`. One word each. More is an error before running:
   `set n = $n * 2` → *set takes one value; to compute it, write `$[$n * 2]`*.
2. A word is text, a literal (`3`, `"…"`, `2026-12-09`, `[…]`, `{…}`), or a `$` form: `$name`, `$name.key`,
   `$name[…]`, `$name.method(…)`, `$"…{name}…"`, `$( command )`, `$[ formula ]`.
3. Operators work only inside a `$` form's brackets: `$[$n + 1]`, `$s[$i + 1]`, `$s.pad($w - 2)`.
   `$( )` holds a command, read as a line.
4. A formula is words joined by operators, written with spaces around them. A word means the same in a
   formula as anywhere else: `$[$status == paid]` compares with the text or enum value `paid`, and
   `2026-12-09` is a date.
5. Inside `$[ ]`, `if`, `for` and `match` give a value, and their heads compute:
   `$[if $a > $b { $a } else { $b }]`. Their blocks hold lines, read as everywhere else.
6. A line starting with `$` is one value, which must be used: `$items.append($x)`. At the prompt it is
   printed: `$[2 ** 10]`.

## Literals: no guessing

Added on 2026-12-09, from the owner: leaving a version unquoted is a bad idea, since `3.10` can be read as
a float and lose data.

```
py: ver = "3.14"           # a version is written as text; the ver place reads it
py: ver = 3.14             # error: 3.14 is a float; write the version as text: "3.14"
set n = 3.10               # error: 3.10 reads back as 3.1; write 3.1, or "3.10" for text
echo Python 3.10           # the same error: no digit is dropped on the way to a command
wsh py-setup.sh --py 3.10  # the version 3.10: from outside, a word is text
```

1. A literal's type comes from how it is written, the same in every place: `3` an int, `3.5` a float,
   `2026-12-09` a date, `true`, `none`, anything else text.
2. A typed place (a parameter, a field, `set x: T`) takes a value of its own type, or text it reads
   exactly. Nothing else is converted for it: a float is never made into a version, a number never into
   text.
3. A number is written the way it reads back: `3.10` reads back as `3.1` and `0755` as `755`, so both are
   errors before running (`_` between digits is fine: `1_000`). So a number given to a program, or
   printed, keeps every digit written: `sleep 2`.
4. Text from outside, such as the script's arguments, a program's output or a file, is read by the type of
   the place it goes to.

## Changed from draft 1

```
draft 1                              draft 2
set n = $n * 2                       set n = $[$n * 2]
if not $dir.exists() { … }           if $[not $dir.exists()] { … }
return for l in $lines { … }         return $[for l in $lines { … }]
2 ** 10              (prompt)        $[2 ** 10]
```

Back to the decided rule ([commands and expressions](../../docs/spec/core/commands-and-expressions.md)):
computing happens only in `$[ ]`, now with conditions too.

Draft 1 read a word written in the script by its parameter's type (`3.14` given to `py: ver` was the
version). Draft 2 reads it by its look everywhere, so `setup_venv .venv 3.14` is an error and
`setup_venv .venv "3.14"` is right, as wip writes it.

## Why

- One rule for every place: a reader finds every computation by its `$`.
- Text stays text: `echo hello (world!)` prints it, where Nushell and fish try to run `world!`.
- A formula written where a statement wants one word is found before running.

## Cost

- A comparison in a condition takes `$[ ]`: `if $[$n < $min or $n > $max]`.
- In a command, `echo $n + 1` prints `3 + 1` without a word of warning, as in bash.
- Some text needs quotes that bash does without: `echo Python "3.10"`, map keys `"0"`, and a price is
  written `1.5`, not `1.50`.

## Open

- `if not WORD` as a form of `if`, as wip and fish write it, instead of `if $[not WORD]`.
- Whether a command warns about an operator standing alone next to a `$` value: `echo $n + 1`.
- `set msg = Hello World` is an error here (one word); the decided spec calls `Hello World` an unquoted
  string.
- Whether a command's words keep their written text instead, as bash does, so `echo Python 3.10` prints
  it. A word would then mean one thing in a command and another after `set =`.

## Samples

The same jobs as draft 1, so the two can be compared file by file.

| File | Job |
|---|---|
| `py-setup.sh` | Run programs, check versions, set up a Python venv |
| `orders.sh` | Structs, an enum and data: items sold and totals |
| `backup.sh` | A command-line tool: arguments and `--help` from `main` |
| `menu.sh` | A console menu with checked input |
| `contrast.sh` | Computation: formulas and functions that give values |
| `ini.sh` | Text: reading and parsing a file |
| `prompt.sh` | One-liners at the prompt |

Made up for these samples, as in draft 1: the builtins `rm`, `mkdir`, `glob`, `clear`, `csv`, `json`,
`$(datetime)` giving now, and methods such as `.read()`, `.size()`, `.format()`, `.weekday()`, `.sort()`.
