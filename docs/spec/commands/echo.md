# echo

Printing text.

## Spec

**Source:** the owner, 2026-12-05; what it writes and its options, 2026-12-06: the scratchpad prototype
(`sample-draft.sh`) and the owner's answers on it.

`echo` is a command: it is not allowed in computations ([commands](README.md#spec)).

- `echo` writes to stdout. Text formatting is not a concern of `echo`: formatting uses `$"…"`.
- Unquoted words are joined by one space; a quoted string keeps its spaces:

  ```
  echo Hello                # Hello
  echo Hello  world         # Hello world
  echo "Hello  world"       # Hello  world
  ```

- `-n`: no newline at the end. The output is always flushed.
- `-c`: clears the line before writing.
- `--bg COLOR` and `--fg COLOR`: the background and text colours. A colour is a single hex digit `H`, `RGB`,
  `RRGGBB` or an ANSI name: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`, and the
  same with `bright-` (`bright-red`). Colour names ignore case: `Red` and `RED` are `red`.
- `echo` has no option for stderr: its output is redirected, with a syntax like `1>&2`, not final yet
  ([lines](../core/lines.md)).
- Output that is not a terminal is not `echo`'s to manage: the program detects it, or a flag is given.

## Notes

> **Interpretation:** `H` is a digit of Batch's `color` command, `0` black to `F` bright white (the table
> below). `RGB` is short for `RRGGBB`, as in CSS: `F80` is `FF8800`.

> **Inferred:** a colour is written without `#`, which starts a comment ([lines](../core/lines.md#spec)).

> **Inferred:** `-c` clears the line the cursor is on, so it rewrites what `echo -n` left. The screen ends
> with one line, `Done`:
>
> ```
> echo -n Copying 1/3
> echo -n -c Copying 2/3
> echo -c Done
> ```

> **Inferred:** `echo` alone writes an empty line; every menu in the drafts uses it.

> **Not decided:** whether hex digits ignore case too: `ff8800` and `FF8800`.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `println`, `eprint` and `eprintln` beside `echo`, as Rust's `println!`, `eprint!` and `eprintln!` | rejected | 2026-12-06 | Longer, and more commands to maintain (the owner) |
| An option for escapes, as bash's `echo -e` | rejected | 2026-12-06 | Formatting is not a concern of `echo`; `$"…"` does it (the owner). `"…"` already reads `\e` and `\n`; bash needs `-e` only because its own quotes do not |
| `-e` for stderr, as Nushell's `print -e` | rejected | 2026-12-06 | Redirect instead, with a syntax like `1>&2` (the owner). Weighed: bash and fish read `-e` as escapes; with `1>&2 echo` it would be two ways |
| `-c <bg><fg>`: colours by two hex digits, as Batch's `color 0A` (the drafts) | rejected | 2026-12-06 | The owner's prototype gives colours `--bg` and `--fg`, and `-c` clears the line |
| A colour by an ANSI name or `#RRGGBB` only, no single digit, so each colour has one way to write it | rejected | 2026-12-06 | `H`, `RGB`, `RRGGBB` and ANSI names are all allowed; RGB is useful (the owner) |
| ANSI names, not PowerShell's or Batch's | accepted | 2026-12-06 | Terminal themes use them (Windows Terminal: `red`, `brightRed`), so a script's colours follow the user's theme; the same name is a different colour in each system (the table below) |
| The names `black` … `white`, and `bright-black` … `bright-white` | accepted | 2026-12-06 | The agent's recommendation; fine (the owner) |
| Colour names ignore case | accepted | 2026-12-06 | Case is not that important (the owner) |
| `echo` leaves colour and `-c` out when the output is not a terminal, as `ls --color=auto` and git do | rejected | 2026-12-06 | The program detects it or a flag is given, so `echo` keeps no state (the owner) |

### Open

- **Output that is not a terminal:** how the program detects it, or which flag is given. The owner decides
  later (2026-12-06).

### The 16 colours

| Digit | Batch | PowerShell | ANSI |
|---|---|---|---|
| 0 | Black | Black | black |
| 1 | Blue | DarkBlue | blue |
| 2 | Green | DarkGreen | green |
| 3 | Aqua | DarkCyan | cyan |
| 4 | Red | DarkRed | red |
| 5 | Purple | DarkMagenta | magenta |
| 6 | Yellow | DarkYellow | yellow |
| 7 | White | Gray | white |
| 8 | Gray | DarkGray | bright black |
| 9 | Light Blue | Blue | bright blue |
| A | Light Green | Green | bright green |
| B | Light Aqua | Cyan | bright cyan |
| C | Light Red | Red | bright red |
| D | Light Purple | Magenta | bright magenta |
| E | Light Yellow | Yellow | bright yellow |
| F | Bright White | White | bright white |

The digits are the Windows console's, not ANSI's: `1` is blue in Batch, ANSI's colour 1 is red.

### In the earlier drafts

| Source | Written |
|---|---|
| `wsh-spec.sh` | `echo [-n] [-c] [strings]` |
| v1 code (runs) | `echo [-n] [strings]`, "Display a line of text" |
| the samples | `echo -e`; `echo -c <bg><fg>`, colours by two hex digits |

*Inferred* from `ccratio.sh`: `-c` takes Batch's `color` digits, background then text, and turns them into
ANSI codes; `-e` is used to write `$"\e[…m"`.

`echo` needs no quotes around its text: `echo What do you want to do?` ([lines](../core/lines.md)).
