# Commands and expressions

How scripting and computation share one language: where an expression starts, how values are written in
both.

## Usage

```
if …, for …, loop …, match …     On a line of their own: commands
$( … ), $[ … ]                   Expression blocks: what is inside is evaluated
```

### Details

- `if`, `for`, `loop`, `match` and the like are commands. Inside an expression block they are expressions
  and give a value.
- Evaluation only happens in expression blocks. Outside them nothing is computed: `[1 -2]` is the list
  `[1, -2]`, not `[-1]`.
- As a command's argument, `for` is a word: `echo for name in $items { … }` does not run the `for`
  *(inferred)*.

## Examples

```
for n in [1 -2] {
    echo $n
}
# 1
# -2: two items, nothing is computed
```

## Not decided

- Which block holds an expression: `$( … )`, `$[ … ]` or another (the owner: "inside $() or $[] i think? or
  something").
- Whether the right side of `set =` and a condition are expression places without a block. The owner's
  prototypes write `set result = for name in $items { … }`, `set n = $n * 2` and `if !$name.contains("ball")`.
- A block as an expression whose last expression is its value: the owner leans towards it
  ([blocks](blocks.md)).
- The two main jobs read code differently: [product](../../design/product.md#scripting-and-computation).

## Change history

- **2026-12-06:** `if`, `for` and the like are commands, and expressions inside an expression block;
  evaluation only happens in expression blocks.
- **2026-12-05:** the owner likes the idea of an expression-first language like Rust; but for scripts,
  expressions and commands must be well thought out so that both work seamlessly.
- **Earlier drafts:** formulas alone in the Excel sample, starting with `=`, `if … else` giving a value; in
  scripts, a calculation is `$[ … ]` and a command's result `$( … )`
  ([drafts](../../drafts/subjects.md#commands-and-expressions)).

## Design principles

- **Commands first.** A line is a command; computing is asked for with an expression block (the owner's
  original design).
