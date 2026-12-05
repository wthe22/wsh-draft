# Language specification

The syntax of wsh as the owner decided it, with notes where needed. Nothing else: an idea or an open choice
belongs in [the scratchpad](../scratchpad/README.md), a design step or a prototype part; what only an older
draft has, in [drafts](../drafts/README.md). A decision here is the best option known now, and changes when
the owner reopens it ([design](../design/README.md#how-a-step-goes)).

## How it is written

The agent writes these pages from what the owner decides and from the owner's own pages, in the owner's
terms and as close to the owner's words as possible.

- **Plain text is the owner's.** Every statement, syntax line and example outside a note is the owner's.
- **Anything the agent adds is a note that says what it is.** Nothing inferred, guessed or interpreted is
  written as plain text:

  > **Inferred:** concluded from the owner's text or examples; the owner has not said it.

  > **Guessed:** no basis in the owner's text.

  > **Interpretation:** the agent's reading of words that can mean more than one thing.

  > **Not decided:** what the owner's text leaves unfinished, repeats or contradicts.

  A note decides nothing. It becomes spec only when the owner confirms it, and is then written as plain
  text.
- **Source.** Each page names where the owner said it.

## Types

| Page | Covers |
|---|---|
| [int](types/int.md) | Integer literals: bases, separators, leading zeros |
| [string](types/string/README.md) | The four string literals, escape sequences, multi-line dedent, methods, operators, interpolation |

## Statements

| Page | Covers |
|---|---|
| [set](statements/set.md) | Setting a variable |
| [if](statements/if.md) | `if`, `else if`, `else` |
| [match](statements/match.md) | `match` with value patterns and `_` |
| [fn](statements/fn.md) | Defining a function |

## Functions

| Page | Covers |
|---|---|
| [excel](functions/excel.md) | Spreadsheet-style functions (numbers, math) and formula examples |
