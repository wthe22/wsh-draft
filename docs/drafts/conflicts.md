# Conflicts in the drafts

Where the drafts disagree with each other, and what they leave unexplained. For the owner to settle; the
agent decides none of them. Newest source first in each.

## Between drafts

### How a variable is written

- **The [formula functions](../spec/functions/excel.md) page** writes `$self.price`, in a formula.
- **The [string page](../spec/types/string/README.md)** writes `$"Hello, {name}"`, with no `$` inside the braces.
- **Older drafts:** `${name}` in commands, `{name}` in calculations (`wsh-spec.sh`, most samples); bare `n`
  in calculations (`wtok`'s `blocks.sh`).
- **Not written anywhere:** where `$name` ends. `${name}` marks its end; with `$name`, is
  `echo $name.txt` the key `txt` of `name`, or `name` followed by `.txt`?

### Conditions

`if (condition) { … }` and `match (value) { … }`, the condition in parentheses (the spec pages, and
`if (…) { "Overpaid" } else { … }` in a formula); `if ${year} == "" echo Invalid year && continue`, with no
parentheses and the command on the same line (`calendar.sh`).

### match and case

`match (value) { 2 => echo Correct, _ => { … }, }`, arms separated by commas ([match](../spec/statements/match.md));
`case ${x} { 0 => return }`, one arm a line (`mcsm.sh`); `case <value> { <value>: <command> }` (`wsh-spec.sh`).

### Defining and calling functions

- **Arguments:** named in the definition with a return type, `fn name([args] ...) [-> data_type]`
  ([fn](../spec/statements/fn.md)); or read as `${args.1}`, `${args.2}`. `ccratio.sh` starts at `${args.0}`,
  the others at `${args.1}`, as if `args.0` were the function's name.
- **Calling:** `call name args` in most samples; `name args` in `blocks.sh` and `argparse-v1.sh`.

### What return gives

A status (`return 0`; `return 2` and `return 3` for different failures in `mcsm.sh`), a value
(`return ${year}`, `return 1` from `factorial`), while `$( … )` captures what a function prints
(`calc_luminance` prints its result, then returns 0).

### Powers and xor

`wsh-spec.sh` lists `**` as the power and `^` as bitwise xor, then writes `$[2 ^ 10]`; `ccratio.sh` uses `^`
as the power (`^ 2.4`); `set` lists `^=`.

### Logic words

`! && ||` (`wsh-spec.sh`), and `or` (`mcsm.sh`: `if ${args.1} == "-h" or ${args.1} == "--help"`).

### Empty and none

`dtypes.ini` writes `son :` (empty) beside `daughter : none`; `packing.sh` writes `note: ,`. Not written: is
an empty value an empty string or none?

### Single quotes

The lexer reads `'…'` as text exactly as written; `str.ini` names single quotes beside double quotes; the
owner's note in `src_v2/dtypes/string.rs` lists single-quoted strings. The string page has none: unquoted,
double-quoted and backquoted only.

### Multi-line strings

The string page (2026-07): the first non-empty line sets the indentation; blank lines at the start and end
are kept. `wsh spec.md` (2026-06): the indentation of the opening quotes sets it; the newline after the
opening quotes and the one at the end are trimmed.

### Slices and methods

`"abc"[1, -1]` (the string page, written twice, as if one were meant otherwise); `s[1..-1]` (`wsh spec.md`);
`${var:~1,-1}` (`wsh-spec.sh`). `.find` gives every index (string page) or one (`wsh spec.md`).

### Section markers

`[+]` and `[$]` (wconf samples, 2026-04); `[@]` (wdocs, `mapping-inline.ini`); `@` (`wsh-spec.sh`); `>>>`
(wconf syntax pages). [Formats](formats.md#syntax).

## Probably slips

- `mcsm.sh` writes full-width parentheses `（ ）` in two conditions, and compares with `${select_world}` where
  `${selected_world}` seems meant.
- `calendar.sh` writes `${date +%Y-%m-%d}`, a command inside `${ }`, where `$( )` seems meant.
- `wsh-spec.sh` writes `-of` for "older than"; bash writes `-ot`.
- `test_argparser.rs` gives `apt-get` the positionals of `reddit`.

## Not explained

- `$!( … )` in `argparse-v1.sh`, beside `$( … )`.
- `fn main --local`: options on a function.
- `pause?`, `call?`, `pass?`: commands marked with `?` in `wsh-spec.sh`.
- `toggle` and `opt` in argument specs (`"toggle opt [a|]"`).
- `echo -c` and its two hex digits; `echo -e`.
- `sell: 28,500` and `cost: 22,500?` in `pricing.ini`: a thousands separator, and a value marked uncertain.
- `SOFTWARE`: filled from a script's `metadata` function, inferred from `mcsm.sh`.
