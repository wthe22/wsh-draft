# Prototype

The agent's prototype of the wsh interpreter, in `crates/proto/` (package `wsh-proto`). It exists so the
owner can see each piece of the interpreter working, review it, and write the final version in `crates/wsh/`.
It follows [the spec](../spec/README.md); where the spec is silent, a part's proposal names the choice and
the owner decides it.

The parts are designed from [the coding experience](../design/README.md), which comes first: no part starts
before the design steps it depends on are settled.

## The parts

Built in this order, one at a time. The owner may reorder, merge or split them.

| Part | Covers |
|---|---|
| Architecture outline | The stages from source text to a running script, the module of each, the words used for each concept, how an error knows its place in the source, how both crates are tested against the same scripts |
| Data model | The types of values, how they compare, convert and print, whether a value is copied or shared |
| Lexer | Source text to tokens: words, the four kinds of strings and their dedent, numbers, dates, comments |
| Parser | Tokens to a syntax tree: statements, commands, expressions and their precedence |
| Engine | Running the tree: variables and scopes, calling functions and commands, control flow, running programs, errors |
| API and command line | How a program embeds the engine; the `wsh-proto` command: run a script, show its tokens or tree, an interactive prompt |
| Builtins | The string methods and the functions the spec pages list |

## How a part goes

1. **Proposal.** The agent writes the part's file here (`architecture.md`, `data-model.md`, …): what the
   part does, the words it brings, each open choice with its options and a recommended default, and what it
   leaves to later parts. About 150 lines, so it is read in one sitting.
2. **Proposal review.** The owner answers each choice in the file. A choice that is part of the language also
   goes into [`../spec/`](../spec/README.md), written by the agent as the owner decided it.
3. **Code.** Once the owner approves the proposal, the agent builds the part in `crates/proto/` with its
   tests: only what the approved proposal says.
4. **Code review.** The owner reviews the code; the agent fixes what the review finds, until the owner
   accepts it.
5. **The owner's version** in `crates/wsh/`, when and how the owner chooses.

A step starts only when the owner says so; the next part starts only after the owner accepts the last.

## Status

| Part | Proposal | Code | Owner's version |
|---|---|---|---|
| Architecture outline | not started | not started | not started |
| Data model | not started | not started | not started |
| Lexer | not started | not started | not started |
| Parser | not started | not started | not started |
| Engine | not started | not started | not started |
| API and command line | not started | not started | not started |
| Builtins | not started | not started | not started |
