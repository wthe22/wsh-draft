# The code in the drafts

What the drafts' code builds, part by part, and where the AI-written parts leave the owner's design. Who
wrote which file: [README](README.md#who-wrote-what).

## Lexer

The owner's: `wtok/src/tokenizer.rs`, copied with small renames into `src_v1/utils/tokenizer.rs` and
`src_v2/lexer.rs`.

- **One pass over the characters**, with a capture function for each context; on an error, the message
  names the character offset.
- **A token is a type and its text**, with no position. Types: `Comment`, `Whitespace`, `Newline`, `Number`,
  `String`, `Substitution`, `FStringStart`, `FStringPart`, `FStringEnd`, `OpenOp`, `CloseOp`, `Op`.
- **How it reads each kind of token** is in that scope's spec file, under Discussion:
  [words](../spec/core/words.md), [numbers](../spec/types/int.md),
  [expansions](../spec/core/expansions.md), [strings](../spec/types/string.md),
  [newlines](../spec/core/lines.md).

## Parser

- **The owner's** (`wtok`, before the AI parser replaced it): a script is a list of comments and commands; a
  command is its position, its first word, and its other tokens as text, spaces dropped. Blocks are planned
  and commented out: `If`, `Loop`, `Conditional`.
- **The AI's** (`wtok/src/parser.rs`): an argument is a string, a number, a substitution, or a string with
  values whose parts are text and variable expressions (`{server.vanilla}`). Blocks are not parsed.
- **Neither joins tokens into words:** [words](../spec/core/words.md).

## Engine (v1)

The only part that runs. `wsh3 <script>` runs a script; with no argument it prompts `path >> ` and runs each
line typed.

- **One line at a time.** Blank lines and lines starting with `#` are skipped; there are no blocks,
  functions, or checks before running.
- **Per line:** split it into values and expand variables in the same pass; the first value names the
  command.
- **A builtin** gets the values; its table holds a function, usage and description for each
  ([commands](../spec/commands/README.md#in-the-earlier-drafts)).
- **Anything else runs as a program** with the values as text, sharing wsh's input and output; its exit
  status is returned.
- **Variables** live in one flat map; `cd` keeps `PWD`.

## Data types (v2)

- **`Value`** is a `Scalar`, a `List` of values, or a `Map` from `Key` to value.
- **`Scalar`** is `Str`, `Int` (64-bit), `Float` (64-bit) or `Bool`; **`Key`** is `Str` or `Int`.
- **Into Rust types** through `TryFrom`, failing with a `ConversionError`: incompatible type, out of range,
  parse failed, empty string, more than one character (for `char`).
- **What counts as false:** [bool](../spec/types/bool.md).
- Not yet built: date, time, datetime, none.
- `string.rs` holds only the owner's note of what is to come: unquoted, single-quoted, double-quoted and
  backquoted strings, and multi-line ones.

## Argument parser (v2)

The owner's `spec.rs` holds the spec types and compiles a spec into lookup tables (`SpecMap`): every name
gets an id, flags are found by letter or long name, and each name gets its action. The AI's `ai_spec.rs`,
`ai_parser.rs` and `ai_tokenizer.rs` compile and parse a full command line. The design:
[argparse](../spec/commands/argparse.md).

## Where the AI code leaves the design

- **It types every word by its look**, in the tokenizer, quoted words too (`from_string`: `true` and
  `false` become bools, then whole numbers, then decimals). Against "the command decides" and "a quoted value
  is always a string", and a program gets the value printed back: `007` arrives as `7`, `3.10` as `3.1`. Its
  own doc comment says quoted strings stay strings. `ai_tokenizer.rs` does the same to positionals (`42`
  becomes an integer before the command sees it), and `read` to the line it reads.
- **A missing variable stays as text:** `${UNDEFINED}` is passed on as `${UNDEFINED}`, silently. Against
  checking everything before running.
- **A line that fails to tokenize is skipped silently**, and `$( … )` and `$[ … ]` are passed on unworked,
  as their text.
- **`set` computes through 64-bit floats:** `"10" += "5"` gives `15.0`, a whole result turns back into an
  integer only when both sides were integers, and `*=` on a missing variable gives `0` without an error.
- **`unwrap` on user input:** a missing argument makes `read` and `run` panic instead of reporting it.
