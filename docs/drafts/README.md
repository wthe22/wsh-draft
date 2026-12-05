# The owner's earlier drafts

What the owner designed before this repository, read from the drafts and written down so that no proposal
starts without it. Read the page on a subject before discussing or proposing anything on it.

**State:** written by the agent from the drafts; waiting for the owner to check. Where the agent concluded
something instead of reading it, the text says *inferred*.

## Pages

| Page | Covers |
|---|---|
| [language.md](language.md) | Lines, blocks, functions, expansions and variables, as the samples and spec write them |
| [values.md](values.md) | Data types, literals, strings, lists and maps, `set`, and who decides a word's type |
| [arguments.md](arguments.md) | The builtin commands and the argument parser: how a command declares and reads its arguments |
| [engine.md](engine.md) | The code as built: lexer, parser, engine, data types, and where the AI-written parts leave the design |
| [formats.md](formats.md) | wconf (configuration) and wdocs (documents): their goals and syntax |
| [conflicts.md](conflicts.md) | Where the drafts disagree with each other, and what they leave unexplained |

## Sources

Newest first. Paths outside this repository are under `D:\workspace\software\`.

| Source | Dates | Holds |
|---|---|---|
| The owner's spec pages, written into [`docs/spec/`](../spec/README.md) | 2026-07 | The owner's latest pages: integers, strings, `set`, `if`, `match`, `fn` |
| The owner's Excel functions page, kept as [`samples/excel.md`](../../samples/excel.md) | 2026-07 | Formula functions and formula examples |
| `wsh3/spec/wsh spec.md` | 2026-06 | An earlier string page |
| `wsh3/src/src_v2/` | 2026-01 to 06 | Lexer, data types, argument parser: the owner's and the AI's side by side |
| [`samples/argparse-v1.sh`](../../samples/argparse-v1.sh), from `wsh3/samples/` | 2026-03 | How a script declares its arguments |
| [`samples/v1/`](../../samples/v1/), from `wsh3/samples/v1/` | 2026-01 | Sample scripts, with the same programs in Batch and Python to compare; `wsh-spec.sh` is an overview of the whole language |
| `wtok/` | 2026-01 to 03 | Tokenizer and parser experiments over the same samples, with `.tok` and `.ast` dumps; CSV reading experiments |
| `wsh3/src/src_v1/` | 2025-09 to 2026-01 | A line-by-line shell that runs |
| `wsh3/tmp/v1/conf spec/`, `conf sample/` | 2025-02 to 10 | wconf, the configuration format, and sample files in it |
| `wsh3/tmp/v1/doc spec/` | 2025-01 | wdocs, the document format |
| `wdoc/` | | A document editor experiment (GPUI): text layout and input; not read further |

Not part of wsh: `wsh3/tmp/v1/others/` (English notes, a web client), `wsh3/tmp/v1/ref/` (OpenDocument and
TOML PDFs), `csvtest/` (the CSV experiments `wtok` copied).

## Who wrote what

The owner wrote every spec page, sample and format draft without AI. The code is partly AI-written; the
agent's reading of it, for the owner to correct:

| Code | Written by | How it shows |
|---|---|---|
| `wtok/src/tokenizer.rs`, and its copies `src_v1/utils/tokenizer.rs` and `src_v2/lexer.rs` | owner | wtok's history: the owner's first commit and refactors ("Use Result instead of Option and add error messages", "Inline unreusable codes") |
| `wtok/src/parser.rs` | AI | The commit "Use AI-made parser"; the owner's own parser is the version before it |
| `src_v2/argparse/ai_*.rs` | AI | The file names |
| `src_v2/argparse/spec.rs`, `parser.rs`, `tokenizer.rs` | owner | Unfinished (`spec.rs` does not compile yet). The type definitions in `spec.rs` are the same as `ai_spec.rs`; the compiling part (`SpecMap`) is the owner's own |
| `tests/v2/test_argparser.rs` | owner, inferred | Specs of real programs (`reddit`, `apt-get`, `pacman`), one still a copy of another |
| `src_v1/commands/` except `set.rs`; `shell.rs`, `execute.rs`, `main.rs` | owner, inferred | One plain template for every command, few comments |
| `src_v1/utils/argparser.rs`, `dtypes.rs`, `tokens.rs`, `commands/set.rs` | AI, inferred | The owner's TODO names exactly these four for cleanup; a comment over every branch, a doc comment on every helper, long repetitive tests |
| `src_v2/dtypes/key.rs`, `scalar.rs`, `value.rs` | AI, inferred | The same `// ====== … ======` banners as `ai_tokenizer.rs`; `string.rs` is the owner's two-line note |
| `wtok/src/biter.rs`, `csvb.rs` | not settled | Not read; the notes beside them are an AI conversation and an AI-style research note on CSV |

## How the owner designs

What the drafts show about the way the owner works, not stated as rules anywhere:

- **Real programs first.** A feature is tried on a whole program the owner needs (a calendar menu, colour
  contrast ratios, a Minecraft server manager, packing records), written in wsh beside Batch and Python.
- **Familiar forms from shells.** `$(…)`, `${…}`, `&&`, `1>&2`, path tests like `-e`, path parts like Batch's
  `%~dpnx1`, `match` arms like Rust's.
- **Goals written first.** Every wconf file opens with its goals, syntax and behaviour, and a rejected option
  with its reason ([formats](formats.md#wconf)).
- **Tested against real tools.** The argument parser is checked by describing `pacman`, `dd`, `ping` and
  `apt-get` with it.
