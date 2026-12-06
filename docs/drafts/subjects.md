# The earlier drafts, by subject

What the owner's earlier drafts and prototypes hold on each subject of the language, read by the agent and
waiting for the owner to check. *Inferred* marks what the agent concluded instead of read. What the owner
decided is in the subject's [spec file](../spec/README.md).

## Commands and expressions

Spec: [core/commands-and-expressions.md](../spec/core/commands-and-expressions.md).

### In the earlier drafts

**Formulas alone** ([Excel sample](../../samples/excel.md)): a formula for a computed column starts with
`=`, and `$self` is the current row (inferred; `sum($self.subtotal)` reads it as a whole column instead):

```
= $self.price * $self.qty
= sum($self.subtotal)
= if ($self.paid - $self.total > 0) { "Overpaid" } else { "Underpaid" }
```

`if … else` gives a value. Functions: `sum`, `average`, `min`, `max` of a list; `sin`, `cos`, `tan`, `sqrt`,
`log(b, x)`, `pow(b, x)`, `nroot(x, n)`.

**In scripts**, a calculation is written `$[ … ]` and a command's result `$( … )`
([expansions](../spec/core/expansions.md)).

## Lines

Spec: [core/lines.md](../spec/core/lines.md).

### In the earlier drafts

- **A line is a command:** its first word names a builtin, a function or a program; the rest are its
  arguments, separated by spaces. `echo What do you want to do?` needs no quotes.
- **`#` starts a comment** to the end of the line.
- **`\` at the end of a line** continues it (`mcsm.sh`); inside `$( … )` a command may also span lines.
- **Chaining** as in shells: `echo Invalid year && continue`, `set x = $( … ) || return 2`.
- **Redirection** is written in front: `1>&2 echo Server not found`.
- **Newlines** are LF or CRLF (the owner's lexer).
- **The v1 engine**, the only code that runs, skips blank lines and lines starting with `#`, and runs one line
  at a time: [engine](engine.md#engine-v1).

## Words

Spec: [core/words.md](../spec/core/words.md).

### In the earlier drafts

**Who decides a word's type:**

- **In wsh, the command decides.** The owner's account of the original design, given on 2026-12-05 ("if I'm
  not mistaken"); no draft writes it down: the parser keeps a plain word as written and passes it on; the
  command it goes to knows what it needs and converts it.
- **In wconf, the look decides:** an unquoted value is typed by how it looks; a quoted value is always a
  string ([formats](formats.md#wconf)). A configuration has no command, so its reader decides by
  the look.
- **`set` decides by the look** (inferred from the examples of the owner's `set` page), since it receives a
  value with no declared type. `set` also takes the type as an option ([set](../spec/statements/set.md)).
- **The AI-written code** types every word by its look in the tokenizer instead:
  [engine](engine.md#where-the-ai-code-leaves-the-design).

**Where a word ends** (the owner's lexer): at `#`, a space or tab, a newline, any bracket, `$`, `.`, `,`,
`:`, `;` or `"`. So `orders.csv` is three tokens: `orders`, `.`, `csv`. Neither parser joins tokens into
words: the owner's gives `orders.csv` as three arguments, the AI's as `orders` and `csv`. How a word holding
`.` or `:` stays one argument is not designed yet.

## Blocks

Spec: [core/blocks.md](../spec/core/blocks.md).

### The owner's prototypes

`samples/scratchpad/dummy.sh` (2026-12-05):

```
set result = {
    set n = 1
    loop 3 {
        set n = $n * 2
    }
    $n
}
```

- A block in a value's place, `set result = { … }`. Its last line, `$n` alone, is its value: `result` is 8
  (inferred).
- Inside the block, a value is set with `set` and read as `$n`: see [set](#set)
  and [variables](#variables).
- `loop 3 { … }` runs its body 3 times: [loop](#loop).

### In the earlier drafts

Every block is `{ … }` after its statement: `if (…) { … }`, `match (…) { … }`, `loop { … }`,
`for … in […] { … }`, `fn name { … }`. A `match` arm may be one command instead of a block
([match](../spec/expression/match.md)). The owner's parser plans blocks but does not parse them yet
([engine](engine.md#parser)).

## Variables

Spec: [core/variables.md](../spec/core/variables.md).

### The owner's prototypes

`samples/scratchpad/dummy.sh` (2026-12-05) reads a variable as `$n`, in a calculation
(`set n = $n * 2`) and as a block's value ([blocks](#blocks)).

### In the earlier drafts

**How a variable is written**, newest first:

| Source | In a command | In a calculation | In a string |
|---|---|---|---|
| [Excel sample](../../samples/excel.md), [string page](../spec/types/string.md) | | `$name` | `{name}` |
| `wsh-spec.sh`, most samples | `${name}` | `{name}` | `{name}` |
| `blocks.sh` | `${args.1}` | `n` (`if (n == 0)`; the older copy in `wtok/tmp/wsh-sample/`: `$[n - 1]`) | `{loops}` |

The drafts disagree:

- The Excel sample writes `$self.price`, in a formula.
- The string page writes `$"Hello, {name}"`, with no `$` inside the braces.
- Older drafts: `${name}` in commands, `{name}` in calculations (`wsh-spec.sh`, most samples); bare `n` in
  calculations (`blocks.sh`).
- Not written anywhere: where `$name` ends. `${name}` marks its end; with `$name`, is `echo $name.txt` the key
  `txt` of `name`, or `name` followed by `.txt`? Decided: [expansions](../spec/core/expansions.md).

**Special variables** (`wsh-spec.sh`; what the owner decided since: [env](../spec/library/env.md)): constants `PID`, `SCRIPT`, `FN` (the current function); from the
environment `PATH`, `OS`, `HOSTNAME`; worked out when read `TIME`, `DATE`, `DATETIME`, `TMP`, `USERNAME`.
The samples also use `PWD` (kept by `cd`), `args`, and `SOFTWARE` (a script's metadata, filled by its
`metadata` function in `mcsm.sh`, inferred).

**The v1 engine** keeps every variable in one flat map ([engine](engine.md#engine-v1)).

## Expansions

Spec: [core/expansions.md](../spec/core/expansions.md).

### In the earlier drafts

From `wsh-spec.sh` and the lexer. Each is one argument, whatever it holds, unless spread with `$..`.

| Form | Gives |
|---|---|
| `${var}` | A variable's value |
| `${var.subkey}` | A key of a mapping or an index of a list: `${server.vanilla.patterns.1}` |
| `${colors.{c}}` | A key taken from another variable |
| `$(cmd)` | A command's result; any command allowed |
| `$(cmd)?` | A command's exit status |
| `$[calc]` | A calculation; variables allowed, commands not ([operators](../spec/expression/operators.md)) |
| `$"…{var}…"` | Text with variables; calculations and commands not allowed |
| `$..{var}`, `$..(cmd)` | A list spread into several arguments |
| `$!( … )` | Used in `argparse-v1.sh`; meaning not written |

A calculation may still hold a command in the samples: `$[{n} * $(factorial $[{n} - 1])]`.

**Variable modifiers** after `:`:

| Form | Gives |
|---|---|
| `${var:~1}`, `${var:~1,-1}`, `${var:~{s},{n}}` | Text without its first character; without first and last; from `s`, `n` long |
| `${var:len}` | Length of a string, list or mapping |
| `${var:keys}` | Keys of a mapping |
| `${var:-nx}`, `${var:-dpnx}` | Parts of a path (drive, path, name, extension), as Batch's `%~dpnx1`; `mcsm.sh` writes `{f:~nx}` |

**The owner's lexer:**

- `$` or `$..` must be followed by `"` (a string with values), `{` (a variable), `(` (a command) or `[` (a
  calculation); anything else is an error.
- Inside `${ }`: names, `.` between them, and nested `{ }` for a key taken from a variable.
- Inside `$( )`: a whole command line, which may span lines, with every token of the top level.
- Inside `$[ ]`: numbers, `( )`, `{name}` variables, `$` expansions, and `+ - * / % ^`; anything else is an
  error.

**Probably a slip:** `calendar.sh` writes `${date +%Y-%m-%d}`, a command inside `${ }`, where `$( )` seems
meant.

**The AI-written code** passes `$( … )` and `$[ … ]` on unworked, as their text, and a missing variable as
`${UNDEFINED}`: [engine](engine.md#where-the-ai-code-leaves-the-design).

## Commands

Spec: [commands/README.md](../spec/commands/README.md).

### In the earlier drafts

**Builtins:**

| Source | Commands |
|---|---|
| `wsh-spec.sh` | `clear`, `echo [-n] [-c] [strings]`, `set`, `unset var`, `sleep ms`, `read`, `exit`, `random`, `true`, `false`; marked with `?`, not settled: `pause`, `call`, `pass` |
| v1 code (runs) | `cd [path]`, `clear`, `echo [-n] [strings]`, `exit [status]`, `help [command]`, `read variable`, `run script`, `set key op value`, `sleep ms` |
| the samples | `call fn args`, `return`, `input -m "1 + 1 = ?"`, `glob [-d] pattern`, `mkdir`, `pause`, `echo -e`, `echo -c <bg><fg>` (colours by two hex digits), `argparse` |

`sleep` takes milliseconds. What the `?` on `pause?`, `call?` and `pass?` means is not written.

**The shape of a command.** Each v1 command is one record (the owner's template, inferred):

- **Name, usage and description**, which `help` prints: `echo [-n] [strings]`, "Display a line of text".
- **Its own exit statuses:** 0 success, 1 failure, 2 invalid argument, and 3 onward for its own failures
  (`set`: incompatible types 3, division by zero 4; `run`: cannot open 3).
- **Its arguments declared once**, read into a typed record before the command runs; a bad argument prints
  `name: message` and returns 2. How a command declares them: [argparse](../spec/commands/argparse.md).

**Running a program.** In the v1 engine, a line whose first word is not a builtin runs as a program, with the
values as text, sharing wsh's input and output; its exit status is returned
([engine](engine.md#engine-v1)).

## echo

Spec: [commands/echo.md](../spec/commands/echo.md).

### In the earlier drafts

| Source | Written |
|---|---|
| `wsh-spec.sh` | `echo [-n] [-c] [strings]` |
| v1 code (runs) | `echo [-n] [strings]`, "Display a line of text" |
| the samples | `echo -e`; `echo -c <bg><fg>`, colours by two hex digits |

*Inferred* from `ccratio.sh`: `-c` takes Batch's `color` digits, background then text, and turns them into
ANSI codes; `-e` is used to write `$"\e[…m"`.

`echo` needs no quotes around its text: `echo What do you want to do?` ([lines](../spec/core/lines.md)).

## input

Spec: [commands/input.md](../spec/commands/input.md).

### In the earlier drafts

| Source | Written |
|---|---|
| the owner's `match` page (2026-07) | `match $(input -m "1 + 1 = ?") { … }`; that `-m` gives the message shown is inferred |
| `wsh-spec.sh` | `read` |
| v1 code (runs) | `read variable`: reads one line from the input into the variable |
| the samples | `set year = $(read)`, `read` written as a value |

In the AI-written code, `read` types the line it reads by its look
([engine](engine.md#where-the-ai-code-leaves-the-design)).

## argparse

Spec: [commands/argparse.md](../spec/commands/argparse.md).

### In the earlier drafts

**The argument parser** is the owner's `spec.rs`, tested in `test_argparser.rs` by describing `reddit` (an
example), `apt-get` and `pacman`. The code as built: [engine](engine.md#argument-parser-v2).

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

## datetime (command)

Spec: [commands/datetime.md](../spec/commands/datetime.md).

### In the earlier drafts

- `wsh-spec.sh`: `TIME`, `DATE` and `DATETIME`, variables worked out when read.
- `calendar.sh`: `${date +%Y-%m-%d}`, the program `date`.

## set

Spec: [statements/set.md](../spec/statements/set.md).

### The owner's prototypes

`samples/scratchpad/dummy.sh` (2026-12-05):

- `set` everywhere, inside a block too: `set n = 1`.
- A calculation written straight after `=`, with no `$[ ]`: `set n = $n * 2`.
- A block as the value: `set result = { … }` ([blocks](#blocks)).
- Creating and changing a variable look the same: [variables](../spec/core/variables.md).

### In the earlier drafts

`set <options> var op value` (`wsh-spec.sh`):

- **Operators:** `= += -= *= /= %= ^=`. `+=` adds to a number and appends to a list:
  `set data."24 Sep".items += { … }`.
- **Type options:** `--int --str --float --datetime --date --time --bool --mapping --list --optional`, and
  `--const` (`argparse-v1.sh`).
- **What it names:** a path into a value (`set java.min_memory = 1024`, `set data."24 Sep".items`), a name
  built from text (`set $"luminance.{c}" = …`), or the variable another one names (`set ${color} /= 255`
  changes `r` when `color` holds `r`).
- **`unset var`** removes a variable.
- **Its type** is decided by the look of the value (inferred): [words](../spec/core/words.md).

In the AI-written code, `set` computes through 64-bit floats (`"10" += "5"` gives `15.0`) and `*=` on a
missing variable gives `0` without an error ([engine](engine.md#where-the-ai-code-leaves-the-design)).

## fn

Spec: [statements/fn.md](../spec/statements/fn.md).

### In the earlier drafts

**Defining:** `fn name { … }`, with options after the name (`fn main --local`, not explained); names may
hold dots, grouping functions (`fn config.default`, `fn doc.help`).

**Arguments:** read as `${args.1}`, `${args.2}`, … in the samples, where the spec page names them in the
definition, with a return type. `ccratio.sh` starts at `${args.0}`, the others at `${args.1}`, as if `args.0`
were the function's name. Declaring them with the argument parser: [argparse](../spec/commands/argparse.md).

**Calling:** `call calc_luminance ${colors.{c}}` in most samples; by name alone in others
(`double_it_until 1 100` in `blocks.sh`, `reddit-post "Question" anon -M 26 "Am I wrong?"` in
`argparse-v1.sh`).

**What `return` gives** — the drafts disagree:

- a status: `return 0`; `return 2` and `return 3` for different failures in `mcsm.sh`;
- a value: `return ${year}`, `return 1` from `factorial`;
- while `$( … )` captures what a function prints: `set f5 = $(factorial 5)`; `calc_luminance` prints its
  result, then returns 0.

## if

Spec: [expression/if.md](../spec/expression/if.md).

### In the earlier drafts

The [Excel sample](../../samples/excel.md) uses `if` as a value:
`= if ($self.paid - $self.total > 0) { "Overpaid" } else { "Underpaid" }`.

Older forms, one line, the command on the same line as the condition, no `{ }`:

- `if ${year} == "" echo Invalid year && continue` (`calendar.sh`), no parentheses;
- `if (${user_input} == "") return 0` (`mcsm.sh`), with parentheses.

**Probably slips** in `mcsm.sh`: full-width parentheses `（ ）` in two conditions, and a comparison with
`${select_world}` where `${selected_world}` seems meant.

## match

Spec: [expression/match.md](../spec/expression/match.md).

### The owner's earlier example

The example of the owner's `match` page, replaced on 2026-12-06: it used `input -m`, rejected since
([input](../spec/commands/input.md)), and a spec example keeps to syntax that is unlikely to change (the
owner).

```
match $(input -m "1 + 1 = ?") {
    2 => echo Correct,
    11 => {
        echo ...
    },
    _ => {
        echo Wrong
        continue
    },
}
```

### In the earlier drafts

- `case ${x} { 0 => return }`, one arm a line (`mcsm.sh`);
- `case <value> { <value>: <command> }` (`wsh-spec.sh`);
- the parsed result of [argparse](../spec/commands/argparse.md) is matched with `match`.

## loop

Spec: [expression/loop.md](../spec/expression/loop.md).

### The owner's prototypes

`samples/scratchpad/dummy.sh` (2026-12-05), its comments: "loop <N> times" and
"loops: skip (rename from continue), break".

- **`loop 3 { … }`** runs its body 3 times:

  ```
  loop 3 {
      set n = $n * 2
  }
  ```

- **`skip`** in place of `continue`; `break` stays.
- **Collecting** (2026-12-06): `set result = loop 3 { $random.int(1, 6) }` gives a list of 3 numbers.

Not in the spec yet: if `skip` is decided, the owner's [match](../spec/expression/match.md) example (`continue` in an arm) and
the [for](../spec/expression/for.md) proposal A (`continue` to skip a round) change with it.

### In the earlier drafts

`loop { … }` with `break` and `continue` (`blocks.sh`, `calendar.sh`, `mcsm.sh`, `wsh-spec.sh`):

```
loop {
    if (${num} > ${max}) {
        break
    }
    echo $"{loops}: {num}"
    set loops += 1
    set num += num
}
```

The owner's [match](../spec/expression/match.md) example also writes `continue` inside an arm.

`calendar.sh` wraps a loop in a function only to hand a value back: `input_year` loops until the year typed
is valid, then `return ${year}`.

## for

Spec: [expression/for.md](../spec/expression/for.md).

### In the earlier drafts

`for <var> in [<list / iter>] { … }` (`wsh-spec.sh`). In the samples:

- `for color in [r g b] { … }`, over a written list (`ccratio.sh`);
- `for c in [$..{colors:keys}] { … }`, over a mapping's keys spread into a list (`ccratio.sh`, `mcsm.sh`);
- `for f in [$..(glob -d $"{world_dir}*")] { … }`, over a command's result spread into a list (`mcsm.sh`).

Spreading with `$..` and `:keys`: [expansions](../spec/core/expansions.md).

## Operators

Spec: [expression/operators.md](../spec/expression/operators.md).

### In the earlier drafts

**Conditions** (`wsh-spec.sh`): `== != < > <= >=`, grouping `( )`, `! && ||`, and path tests. Dates and
numbers compare: `if (${date1} < date2)`, `if (${num} < 0)`.

**Calculations:** `$[{a} + 1 - 2 * 3 / (4 - 3)]`: numbers, `( )`, variables, and operators. Math:
`+ - * / % **`; bitwise: `<< >> & ^ | ~`. The owner's lexer allows `+ - * / % ^` inside `$[ ]`.

**The drafts disagree:**

- **Powers and xor:** `wsh-spec.sh` lists `**` as the power and `^` as bitwise xor, then writes
  `$[2 ^ 10]`; `ccratio.sh` uses `^` as the power (`^ 2.4`); `set` lists `^=`. The Excel sample writes
  `pow(b, x)`.
- **Logic words:** `! && ||` (`wsh-spec.sh`), and `or` (`mcsm.sh`:
  `if ${args.1} == "-h" or ${args.1} == "--help"`).

**Path tests** follow bash's letters: `if (${file} path -e)`, `if (! ${world_dir} path -e)`. The list: `-a -e`
exists, `-f` regular file, `-d` directory, `-h -L` symbolic link, `-r -w -x` readable, writable, executable,
`-s` non-empty, `-b -c -p -S` device, pipe, socket, `-g -u -k -G -O -N -t` modes and owners, and between two
files `-nt` newer, `-of` older (bash: `-ot`; probably a slip), `-ef` the same file.

## Types

Spec: [types/README.md](../spec/types/README.md).

### In the earlier drafts

| Draft | Types |
|---|---|
| `wsh-spec.sh` | string, list, mapping, int, float, bool, none |
| wconf schema | str, int, float, bool, date, time, datetime, none, list, mapping, `any`, an enum `{…}`, unions `int \| none` |
| v2 code | string, integer (64-bit), float (64-bit), bool, list, map with string or integer keys |

Who decides a word's type: [words](../spec/core/words.md).

**Schemas.** A wconf schema states the type of each value, so data read in is known to fit
([formats](formats.md#schemas)). `packing.sh` writes one inside a script
(`set schema."{date}/items/*" = { type: map, content: … }`), with entries like `paid: int | none` and
`variant/{name}/price: int`.

## String

Spec: [types/string.md](../spec/types/string.md).

### In the earlier drafts

**Which kinds of string:** the owner's note in `src_v2/dtypes/string.rs` lists unquoted, single-quoted,
double-quoted and backquoted strings, and multi-line ones.

**The drafts disagree:**

- **Single quotes:** the owner's lexer reads `'…'` as text exactly as written; `str.ini` names single quotes
  beside double quotes; the note in `string.rs` lists single-quoted strings. The string page has none:
  unquoted, double-quoted and backquoted only.
- **Multi-line strings:** the string page (2026-07): the first non-empty line sets the indentation; blank
  lines at the start and end are kept. `wsh spec.md` (2026-06): the indentation of the opening quotes sets
  it; the newline after the opening quotes and the one at the end are trimmed.
- **Slices:** `"abc"[1, -1]` (the string page, written twice, as if one were meant otherwise); `s[1..-1]`
  (`wsh spec.md`); `${var:~1,-1}` (`wsh-spec.sh`, [expansions](../spec/core/expansions.md)).
- **`.find`** gives every index (the string page) or one (`wsh spec.md`).

**In `dtypes.ini`**, a value that is no other type is a string.

**Whitespace** is Unicode's `White_Space` property (`wsh spec.md`).

**The owner's lexer:** `"…"` with `\` escapes, and `'…'` read as text exactly as written. Inside `$"…"`:
text parts and `{…}` variables; `{{` is a literal `{`.

**Interpolation:** `$"…{var}…"` holds variables; calculations and commands are not allowed (`wsh-spec.sh`;
`blocks.sh`: "Command substitution in fstring is unsupported"). A value takes a format after `:`:
`{contrast_ratio:.3f}` (`ccratio.sh`).

## Integers

Spec: [types/int.md](../spec/types/int.md).

### In the earlier drafts

**Written** (`dtypes.ini`, `testing.ini`): `90`, `999_999_999`, `0x1F`, `0o17`, `0b1010`, `-5`.

**The owner's lexer** reads a number as a digit followed by digits, one `.`, and `_` (not at its end). When it
fails, the same characters are read again as a word: `2026-06-29` is the number `2026` and the word
`-06-29`.

**The v2 code** holds an integer in 64 bits ([engine](engine.md#data-types-v2)).

A thousands separator with a comma, `sell: 28,500`, appears in a wconf sample
([formats](formats.md#schemas)).

## Float

Spec: [types/float.md](../spec/types/float.md).

### In the earlier drafts

**Written** (`dtypes.ini`, `testing.ini`): `0.03928`, `999_999_999.99`.

How the owner's lexer reads a number: [int](#integers). The v2 code holds a float in 64
bits ([engine](engine.md#data-types-v2)).

## Bool

Spec: [types/bool.md](../spec/types/bool.md).

### In the earlier drafts

**Written** (`dtypes.ini`, `testing.ini`): `true`, `false`. `wsh-spec.sh` also lists `true` and `false` as
commands ([commands](#commands)).

**What counts as false** in the v2 code (AI-written, inferred): `false`, `0`, `0.0`, `""`, an empty list and
an empty map.

## Date and time (type)

Spec: [types/datetime.md](../spec/types/datetime.md).

### In the earlier drafts

**Written** (`dtypes.ini`, `testing.ini`):

| Type | Written | Notes |
|---|---|---|
| date | `2000-02-29` | |
| time | `14:48:00` | |
| datetime | `2022-04-12_14:48:00+07:00` | `_` between date and time, then the offset |

Dates compare: `if (${date1} < date2)` (`wsh-spec.sh`). `set` takes `--datetime --date --time`. The
special variables `TIME`, `DATE`, `DATETIME` are worked out when read ([variables](../spec/core/variables.md)).

The owner's lexer reads `2026-06-29` as the number `2026` and the word `-06-29`
([int](#integers)); the v2 code has no date or time types yet.

## None

Spec: [types/none.md](../spec/types/none.md).

### In the earlier drafts

**Written:** `none` (`dtypes.ini`). `set` takes `--optional`; a wconf schema writes `int | none`.

**Empty and none** — the drafts disagree: `dtypes.ini` writes `son :` (empty) beside `daughter : none`;
`packing.sh` writes `note: ,`. Not written: is an empty value an empty string or none?

The v2 code has no none yet ([engine](engine.md#data-types-v2)).

## List

Spec: [types/list.md](../spec/types/list.md).

### In the earlier drafts

From wconf and the samples:

- **Written** `[pen, eraser, other]` or `[pen eraser other]`: items split by spaces, or by a comma with spaces
  around it; a comma inside an item is escaped. A list may span lines and end with a comma.
- **An item** is read by its index, `${server.vanilla.patterns.1}`, and the length as `${var:len}`
  ([expansions](../spec/core/expansions.md)).
- **Spread** into several arguments with `$..` ([for](../spec/expression/for.md)).
- **Appended to** with `set … +=` ([set](../spec/statements/set.md)).
- **The v2 code:** a `List` of values ([engine](engine.md#data-types-v2)).

## Map

Spec: [types/map.md](../spec/types/map.md).

### In the earlier drafts

From wconf and the samples:

- **Written** `{x: 0, y: 0, z: 0}` or `{x:33 y:256 z:9}`: spaces around keys and values are trimmed, so a key
  may hold spaces (`{soy sauce: 30}`). It may span lines and end with a comma.
- **Keys** are strings or integers (`set colors = { 0: [0, 0, 0], A: [0, 255, 0] }`); a schema may require
  integer keys.
- **Nesting** in the samples: `set server = { vanilla: { name: Vanilla, patterns: [server.jar] } }`.
- **Read** as `${server.vanilla.patterns.1}`, a key from another variable as `${colors.{c}}`, the keys as
  `${var:keys}` ([expansions](../spec/core/expansions.md)).
- **The v2 code:** a `Map` from `Key` (`Str` or `Int`) to value
  ([engine](engine.md#data-types-v2)).

## Struct

Spec: [types/struct.md](../spec/types/struct.md).

### The owner's prototypes

`samples/scratchpad/dummy.sh` (2026-12-06):

```
struct Person {
    field name: string = ""
    field age: int = 0
}
```

Not decided beyond the Spec: the word `field`, how a field's type and default are written, and whether every
field has a default.
