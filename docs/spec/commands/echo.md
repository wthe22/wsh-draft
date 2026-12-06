# echo

## Usage

```
echo [OPTIONS] [TEXT...]

Print text to stdout, then a newline.

Options:
  -n            Leave out the newline; the text shows at once
  -c            Clear the line before printing
  --fg COLOR    Text colour
  --bg COLOR    Background colour
  --help        Show this help

COLOR is a name (red, bright-red), a digit H (C), RGB (F80) or RRGGBB (FF8800).

Exit status:
  0   Printed
  1   Failed to print
  2   Invalid argument
```

### Details

- Words are joined by one space; quotes keep the text as written. `echo` alone prints an empty line
  *(inferred)*.
- Only an unquoted word is an option, and a variable's value never is: `echo "-n"` prints `-n`, and so does
  `echo $x` with `x` holding `-n`.
- Colour names: `black` `red` `green` `yellow` `blue` `magenta` `cyan` `white`, and the same with `bright-`.
  They ignore case.
- A digit `H` is Batch's `color` digit *(inferred)*: `0` black, `1` blue, `2` green, `3` cyan, `4` red,
  `5` magenta, `6` yellow, `7` white; `8` to `F` are their `bright-` versions.
- `RGB` is short for `RRGGBB`: `F80` is `FF8800`.
- To print to stderr, redirect: `1>&2 echo …`.
- When the output is not a terminal, wsh decides what happens to colours and `-c`, not `echo`.

## Examples

```
echo Hello     world                 # Hello world
echo "Hello     world"               # Hello     world
echo $"Total: {total}"               # Total: 42

echo -n "Loading..."
echo " done"                         # Loading... done

echo -n "Copying 1 of 2"
echo -n -c "Copying 2 of 2"
echo -c Done                         # one line, updated in place: Done

echo --fg red "File not found"       # red text
echo --fg FF8800 --bg 1 " Saved "    # orange on blue

1>&2 echo "Server not found"         # to stderr
```

## Notes

- Spaces between unquoted words are not kept. Quote the text to keep them.
- A quoted option is text: `echo "-n"` prints `-n`.
- Decimals, padding and other formatting are done in `$"…"`, not by `echo`.

## Not decided

- The exit statuses: above is the drafts' template.
- Whether hex digits ignore case too: `ff8800`.
- What colours and `-c` do when the output is not a terminal.
- The redirection syntax ([lines](../core/lines.md)).

## Change history

- **2026-12-06:** options `-n`, `-c`, `--fg`, `--bg`; formatting left to `$"…"`; stderr by redirection;
  colour names ignore case.
- **Earlier drafts:** `echo [-n] [-c] [strings]`, with `-e`, and `-c <bg><fg>` for colours
  ([drafts](../../drafts/subjects.md#echo)).

## Design principles

- **`echo` only prints.** Formatting is the job of `$"…"`; handling output that is not a terminal is wsh's.
- **One command for output.** stderr is a redirection, not a second command or an option.
- **Named colours follow the terminal's theme.** `RGB` and `RRGGBB` give an exact colour.

## Rejected ideas

| Idea | Why not |
|---|---|
| An escape option, as bash's `echo -e` | `"…"` already reads `\e` and `\n` |
| `-e` for stderr, as Nushell's `print -e` | Redirect instead; bash users read `-e` as escapes |
| `println`, `eprint`, `eprintln`, as in Rust | Longer, and more commands to maintain |
| `-c <bg><fg>`, two digits as Batch's `color 0A` (the drafts) | `--fg` and `--bg` instead; `-c` clears the line |
| Only colour names and `RRGGBB` | `RGB` is useful, and digits are kept too |
| PowerShell's or Batch's colour names | The same name is a different colour in each: PowerShell's `Red` is bright red |
| `echo` dropping colours when not a terminal, as `ls --color=auto` | wsh decides that; `echo` keeps no state |
