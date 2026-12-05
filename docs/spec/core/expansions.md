# Expansions

Forms starting with `$` that put a value into a command: a variable, a command's result, a calculation,
text with values, a spread list.

## Spec

**Source:** the owner, 2026-12-06.

- `.` after a variable reads a key: `$name.txt` is the key `txt` of `name`. Text right after a variable is
  written inside a string: `$"{name}.txt"`.
- `.` with `( )` calls a method: `$random.int(1, 6)` ([fn](../statements/fn.md#spec)). Keys and methods
  have separate names: a key `len` and a method `len()` can both exist.

Text with values (`$"…"`): [string](../types/string.md#string-interpolation).

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `.` after a variable reads a key, so text right after a variable needs `$"{name}.txt"` | accepted | 2026-12-06 | The trade-off is worth the gains (the owner) |

### Open

- **The risk** the owner sees in `.` reading a key and `.name()` calling a method, to think about later
  (2026-12-06). One seen in chat: `echo $file.txt`, meant as a file name, reads a key.

### In the earlier drafts

From `wsh-spec.sh` and the lexer. Each is one argument, whatever it holds, unless spread with `$..`.

| Form | Gives |
|---|---|
| `${var}` | A variable's value |
| `${var.subkey}` | A key of a mapping or an index of a list: `${server.vanilla.patterns.1}` |
| `${colors.{c}}` | A key taken from another variable |
| `$(cmd)` | A command's result; any command allowed |
| `$(cmd)?` | A command's exit status |
| `$[calc]` | A calculation; variables allowed, commands not ([operators](../expression/operators.md)) |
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
`${UNDEFINED}`: [engine](../../drafts/engine.md#where-the-ai-code-leaves-the-design).
