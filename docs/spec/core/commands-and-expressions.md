# Commands and expressions

How scripting and computation share one language: where an expression starts, how values are written in
both.

## Usage

Nothing decided yet. Decided on their own subjects: `if` and `match` give a value ([if](../expression/if.md),
[match](../expression/match.md)); a command can return a value ([commands](../commands/README.md)).

## Not decided

- The whole subject. The owner likes the idea of an expression-first language like Rust; but for scripts,
  expressions and commands must be well thought out so that both work seamlessly (2026-12-05).
- A block as an expression whose last expression is its value: the owner leans towards it
  ([blocks](blocks.md)).
- The two main jobs read code differently: [product](../../design/product.md#scripting-and-computation).

## Change history

- **Earlier drafts:** formulas alone in the Excel sample, starting with `=`, `if … else` giving a value; in
  scripts, a calculation is `$[ … ]` and a command's result `$( … )`
  ([drafts](../../drafts/subjects.md#commands-and-expressions)).
