# Ideas

The agent's scratch ideas: an improved version of the owner's latest draft (`samples/wip/`), written at the
owner's request on 2026-12-08 and tried in [the AI draft samples](../../../samples/ai-draft-1/README.md).
**Nothing here is decided**; the decided spec is the rest of [spec](../README.md).

## The core

1. A line starting with a keyword (`set`, `if`, `for`, `loop`, `match`, `fn`, `struct`, `return`, …) is a
   statement. Its value parts are expressions: `set n = $n * 2`.
2. A line starting with a bare word is a command: a builtin, the script's own function, or a program. Its
   arguments are words: `setup_venv .venv 3.14`.
3. Any other line is an expression, and its value must be used: `$items.append($x)`.
4. `$( … )` runs one command and gives its value.
5. A failure stops the function and passes to its caller, until `||` handles it.

| File | Covers |
|---|---|
| [lines](lines.md) | The three kinds of line; values from blocks |
| [calls](calls.md) | Functions called as commands; parameters as arguments and options; `main` and `--help`; `$( )` |
| [errors](errors.md) | Failures, `\|\|`, `fail`, `$err`, `ignore` |
| [values](values.md) | Literals, types, conversion, reading parts, operators |
| [struct](struct.md) | Fields, a map made into a struct, methods (`self`) and type functions (`$Rect.square(4)`) |
| [enum](enum.md) | A fixed set of names, written bare where the type is known |
| [output](output.md) | Redirection and pipes |

## Where these ideas go against the decided spec

The owner welcomes it here (2026-12-08): the draft is for improving the design, even when it breaks the
spec.

- Expressions after `set =` and in conditions, with no `$[ ]`: rejected on 2026-12-06
  ([set](../statements/set.md)). wip's conditions and struct method point this way.
- A function called as a command, without `$`: [fn](../statements/fn.md) says never. wip calls
  `setup_venv .venv "3.14"`.
- A struct made from a map where its type is known, in place of `$Name(…)`, and no positional fields
  ([struct](../types/struct.md)).
- A method names `self` first: wip writes `fn total() -> float`.
- `[0, -1]` picks two items, as in wip; [list](../types/list.md) infers `"abc"[1, -1]` as a slice.
- `echo … >e` in place of `1>&2 echo …` ([echo](../commands/echo.md)), as in wip.
