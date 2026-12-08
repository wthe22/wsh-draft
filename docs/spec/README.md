# Language specification

wsh, one file per subject, written as a guide: how to use it, then what is open, how it came to be, and what
was turned down. What wsh is for and the qualities it keeps: [product](../design/product.md). What the
earlier drafts hold on each subject: [drafts by subject](../drafts/subjects.md).

## A subject's file

Short and plain: a subject reads in a few minutes. Sections in this order; a section with nothing in it is
left out, except Usage.

- **Usage:** what its full `--help` would show: the syntax, then each option or form. A command also lists
  its exit statuses. A **Details** subsection gives the rules the help text has no room for. "Nothing decided
  yet" when empty.
- **Examples:** a few short use cases, each with its result as a comment. An example uses as little else as
  it can, and nothing likely to change, such as a command still being designed.
- **Notes:** a short list of gotchas and things to remember.
- **Not decided:** what is still open, one line each; the owner's direction and the options when there are
  any.
- **Change history:** newest first, one line a day: what the owner decided. The last line sums up the earlier
  drafts.
- **Design principles:** the ideas the subject follows, one line each.
- **Future ideas:** ideas the owner keeps for later, not designed yet, one line each, with where each comes
  from.
- **Rejected ideas:** what was ruled out by a constraint or a choice, where the idea comes from, and why not.
  A rejected idea is not proposed again unless the owner reopens it.

Usage, Examples and Notes hold only what the owner decided, in the owner's terms. What the agent concluded and
the owner has not said is tagged *(inferred)* where it stands. A decision is the best option known now, and
changes when the owner reopens it.

## Core

Rules every subject follows.

| File | Covers |
|---|---|
| [commands and expressions](core/commands-and-expressions.md) | How scripting and computation share one language |
| [lines](core/lines.md) | Lines, comments, continuing a line, chaining, redirection |
| [words](core/words.md) | Plain words, and who decides a word's type |
| [blocks](core/blocks.md) | `{ … }`, and whether a block gives a value |
| [variables](core/variables.md) | How a variable is written; special variables |
| [expansions](core/expansions.md) | `${ }`, `$( )`, `$[ ]`, `$"…"`, `$..`, variable modifiers |

## Commands

| File | Covers |
|---|---|
| [commands](commands/README.md) | What every command has: `--help`, a returned value |
| [echo](commands/echo.md) | Printing text |
| [dbg](commands/dbg.md) | Running a command only when debugging |
| [datetime](commands/datetime.md) | Dates and times from the clock |
| [input](commands/input.md) | Reading input: `input`, `read` |
| [argparse](commands/argparse.md) | Declaring and parsing a command's arguments |

## Statements

| File | Covers |
|---|---|
| [statements](statements/README.md) | `set` and `fn` |
| [set](statements/set.md) | Setting a variable; `unset` |
| [fn](statements/fn.md) | Defining and calling a function; `return` |

## Expression

| File | Covers |
|---|---|
| [if](expression/if.md) | `if`, `else if`, `else`; how a condition is written |
| [match](expression/match.md) | `match` with value patterns and `_` |
| [loop](expression/loop.md) | `loop`, `break`, `skip`; no `while` |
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

## Ideas

[ideas](ideas/README.md): the agent's scratch ideas, an improved version of the owner's latest draft, written
at the owner's request. Nothing in it is decided.
