# Language specification

wsh, one file per scope: what the owner decided, its parsing rules, and everything discussed about it. What
wsh is for and the qualities it keeps: [product](../design/product.md).

## A scope's file

Sections in this order. Spec is always there; the others only when they hold something.

- **Spec:** only what the owner decided, in the owner's terms and as close to the owner's words as possible,
  with its source. It reads alone: what wsh is and does, stated plainly, with no reasons or history; every
  decision is here, even one reached in the Discussion. "Nothing decided yet" when empty. An example uses as
  little else as it can, and nothing likely to change, such as a command still being designed, so it stays
  right when another subject changes.
- **Parsing:** how the decided syntax is read, as the owner decided it.
- **Notes:** what the agent adds about Spec and Parsing. Each note says what it is:

  > **Inferred:** concluded from the owner's text or examples; the owner has not said it.

  > **Guessed:** no basis in the owner's text.

  > **Interpretation:** the agent's reading of words that can mean more than one thing.

  > **Not decided:** what the owner's text leaves unfinished, repeats or contradicts.

- **Discussion:** nothing in it is decided. The owner's verdicts and their reasons, the owner's direction,
  open questions, and what the earlier drafts hold on the scope. The drafts parts are the agent's reading of
  the [drafts](../drafts/README.md), waiting for the owner to check; *inferred* marks what the agent
  concluded instead of read.

A decision is the best option known now, and changes when the owner reopens it.

## Core

Rules every scope follows.

| File | Covers |
|---|---|
| [commands and expressions](core/commands-and-expressions.md) | How scripting and computation share one language |
| [lines](core/lines.md) | Lines, comments, continuing a line, chaining, redirection |
| [words](core/words.md) | Plain words, and who decides a word's type |
| [blocks](core/blocks.md) | `{ … }`, and whether a block gives a value |
| [variables](core/variables.md) | How a variable is written; special variables |
| [expansions](core/expansions.md) | `${ }`, `$( )`, `$[ ]`, `$"…"`, `$..`, variable modifiers |

## Commands

Not allowed in computations; a command can still return a value.

| File | Covers |
|---|---|
| [commands](commands/README.md) | What a command is; the builtins of the drafts, `clear` among them |
| [echo](commands/echo.md) | Printing text |
| [dbg](commands/dbg.md) | Running a command only when debugging |
| [datetime](commands/datetime.md) | Dates and times from the clock |
| [input](commands/input.md) | Reading input: `input`, `read` |
| [argparse](commands/argparse.md) | Declaring and parsing a command's arguments |

## Statements

Can be used in computations.

| File | Covers |
|---|---|
| [statements](statements/README.md) | What a statement is |
| [set](statements/set.md) | Setting a variable; `unset` |
| [fn](statements/fn.md) | Defining and calling a function; `return` |

## Expression

| File | Covers |
|---|---|
| [if](expression/if.md) | `if`, `else if`, `else`; how a condition is written |
| [match](expression/match.md) | `match` with value patterns and `_` |
| [loop](expression/loop.md) | `loop`, `break`, `continue`; no `while` |
| [for](expression/for.md) | `for … in`, and a `for` that gives a value |
| [operators](expression/operators.md) | Math, comparison, logic and bitwise operators; path tests |

## Types

| File | Covers |
|---|---|
| [types](types/README.md) | Which types there are; schemas |
| [string](types/string.md) | The string literals, escape sequences, multi-line dedent, methods, operations, interpolation |
| [int](types/int.md) | Integer literals: bases, separators, leading zeros |
| [float](types/float.md) | Decimal numbers |
| [bool](types/bool.md) | `true`, `false`; what counts as false |
| [datetime](types/datetime.md) | Dates, times, date-times |
| [none](types/none.md) | `none`, and empty values |
| [list](types/list.md) | Lists |
| [map](types/map.md) | Maps (mappings): keys, nesting |
| [struct](types/struct.md) | Types a script defines, with named fields |

## Library

Built-in values and their methods.

| File | Covers |
|---|---|
| [random](library/random.md) | Random numbers: `$random` |
| [env](library/env.md) | The environment: `$env`, `$sh`, `$args` |
