# The language in the drafts

Lines, blocks, functions, expansions and variables, as the samples and spec write them. Where drafts
disagree, the newest comes first and [conflicts](conflicts.md) has the details. Values and types:
[values](values.md). Builtins and arguments: [arguments](arguments.md).

## Lines

- **A line is a command:** its first word names a builtin, a function or a program; the rest are its
  arguments, separated by spaces. `echo What do you want to do?` needs no quotes.
- **`#` starts a comment** to the end of the line.
- **`\` at the end of a line** continues it (`mcsm.sh`); inside `$( … )` a command may also span lines.
- **Chaining** as in shells: `echo Invalid year && continue`, `set x = $( … ) || return 2`.
- **Redirection** is written in front: `1>&2 echo Server not found`.

## Blocks

| Statement | Newest form | Older forms |
|---|---|---|
| if | `if (condition) { … } else if (condition) { … } else { … }` ([if](../spec/statements/if.md)) | One line: `if ${year} == "" echo Invalid year && continue`; `if (${user_input} == "") return 0` |
| match | `match (value) { 2 => echo Correct, 11 => { … }, _ => { … }, }` ([match](../spec/statements/match.md)) | `case ${user_input} { 0 => return … }`; `case <value> { <value>: <command> }` |
| loop | `loop { … }` with `break` and `continue` | |
| for | `for c in [$..{colors:keys}] { … }`, `for color in [r g b] { … }` | |
| fn | `fn function_name([args] ...) [-> data_type] { … }` ([fn](../spec/statements/fn.md)) | `fn name { set n = ${args.1} … }` |

A `match` arm is one command or a `{ }` block, arms separated by commas. `match` takes a command's result
directly: `match $(input -m "1 + 1 = ?") { … }`.

**Conditions** (`wsh-spec.sh`): `== != < > <= >=`, grouping `( )`, `! && ||`, and `path` tests; `mcsm.sh`
also writes `or`. Dates and numbers compare: `if (${date1} < date2)`, `if (${num} < 0)`.

**Path tests** follow bash's letters: `if (${file} path -e)`, `if (! ${world_dir} path -e)`. The list: `-a -e`
exists, `-f` regular file, `-d` directory, `-h -L` symbolic link, `-r -w -x` readable, writable, executable,
`-s` non-empty, `-b -c -p -S` device, pipe, socket, `-g -u -k -G -O -N -t` modes and owners, and between two
files `-nt` newer, `-of` older (bash: `-ot`), `-ef` the same file.

## Functions

- **Defining:** `fn name { … }` with options after the name (`fn main --local`); names may hold dots,
  grouping functions (`fn config.default`, `fn doc.help`).
- **Arguments:** `${args.1}`, `${args.2}`, … in the samples (some start at `${args.0}`); the newest spec page
  writes them in the definition, with a return type.
- **Calling:** `call calc_luminance ${colors.{c}}` in most samples; by name alone in others
  (`double_it_until 1 100`, `reddit-post "Question" anon -M 26 "Am I wrong?"`).
- **Results:** what a function prints is captured by `$( … )`: `set f5 = $(factorial 5)`. `return` gives a
  status (`return 0`, `return 2` as failure kinds) or a value (`return ${year}`).
- **Declaring its arguments** with the argument parser: [arguments](arguments.md#in-a-script).

## Expansions

From `wsh-spec.sh` and the lexer. Each is one argument, whatever it holds, unless spread with `$..`.

| Form | Gives |
|---|---|
| `${var}` | A variable's value |
| `${var.subkey}` | A key of a mapping or an index of a list: `${server.vanilla.patterns.1}` |
| `${colors.{c}}` | A key taken from another variable |
| `$(cmd)` | A command's result; any command allowed |
| `$(cmd)?` | A command's exit status |
| `$[calc]` | A calculation; variables allowed, commands not |
| `$"…{var}…"` | Text with variables; calculations and commands not allowed |
| `$..{var}`, `$..(cmd)` | A list spread into several arguments |
| `$!( … )` | Used in `argparse-v1.sh`; meaning not written |

**Variable modifiers** after `:`:

| Form | Gives |
|---|---|
| `${var:~1}`, `${var:~1,-1}`, `${var:~{s},{n}}` | Text without its first character; without first and last; from `s`, `n` long |
| `${var:len}` | Length of a string, list or mapping |
| `${var:keys}` | Keys of a mapping |
| `${var:-nx}`, `${var:-dpnx}` | Parts of a path (drive, path, name, extension), as Batch's `%~dpnx1`; `mcsm.sh` writes `{f:~nx}` |

Inside `$"…"` a value takes a format after `:`: `{contrast_ratio:.3f}`; the string page writes alignment and
width as `{"Name":L;W 12}`.

## Calculations

`$[{a} + 1 - 2 * 3 / (4 - 3)]`: numbers, `( )`, variables, and operators. Math: `+ - * / % **`; bitwise:
`<< >> & ^ | ~`. The samples use `^` for powers (`$[2 ^ 10]`, `^ 2.4`): see
[conflicts](conflicts.md#powers-and-xor). A calculation may hold a command: `$[{n} * $(factorial $[{n} - 1])]`.

## Variables

**How a variable is written**, newest first ([details](conflicts.md#how-a-variable-is-written)):

| Source | In a command | In a calculation | In a string |
|---|---|---|---|
| [Formula functions](../spec/functions/excel.md), [strings](../spec/types/string/README.md) | | `$name` | `{name}` |
| `wsh-spec.sh`, most samples | `${name}` | `{name}` | `{name}` |
| `wtok` `blocks.sh` | `${args.1}` | `n` | `{loops}` |

**Special variables** (`wsh-spec.sh`): constants `PID`, `SCRIPT`, `FN` (the current function); from the
environment `PATH`, `OS`, `HOSTNAME`; worked out when read `TIME`, `DATE`, `DATETIME`, `TMP`, `USERNAME`.
The samples also use `PWD` (kept by `cd`), `args`, and `SOFTWARE` (a script's metadata, filled by its
`metadata` function in `mcsm.sh`).

## Formulas alone

[Formula functions](../spec/functions/excel.md): a formula for a computed column starts with `=`, and `$self`
is the current row (inferred; `sum($self.subtotal)` reads it as a whole column instead):

```
= $self.price * $self.qty
= sum($self.subtotal)
= if ($self.paid - $self.total > 0) { "Overpaid" } else { "Underpaid" }
```

`if … else` gives a value. Functions: `sum`, `average`, `min`, `max` of a list; `sin`, `cos`, `tan`, `sqrt`,
`log(b, x)`, `pow(b, x)`, `nroot(x, n)`.
