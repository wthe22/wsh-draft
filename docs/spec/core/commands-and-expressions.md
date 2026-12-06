# Commands and expressions

How scripting and computation share one language: where an expression starts, how values are written in
both.

## Usage

```
if …, for …, loop …, match …     On a line of their own: commands
$[ … ]                           Expression block: what is inside is evaluated
```

### Details

- `if`, `for`, `loop`, `match` and the like are commands. Inside `$[ … ]` they are expressions and give a
  value: `set result = $[for name in $items { … }]`.
- Evaluation only happens in `$[ … ]`. Outside it nothing is computed: `[1 -2]` is the list `[1, -2]`, not
  `[-1]`, and `set n = $[$n * 2]` needs its `$[ ]`.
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

- Whether an `if` condition needs `$[ … ]`. The owner's prototype writes `if !$name.contains("ball") { … }`.
- A block as an expression whose last expression is its value: the owner leans towards it
  ([blocks](blocks.md)).
- The two main jobs read code differently: [product](../../design/product.md#scripting-and-computation).

## Change history

- **2026-12-06:** `if`, `for` and the like are commands, and expressions inside `$[ … ]`; evaluation only
  happens in `$[ … ]`.
- **2026-12-05:** the owner likes the idea of an expression-first language like Rust; but for scripts,
  expressions and commands must be well thought out so that both work seamlessly.
- **Earlier drafts:** formulas alone in the Excel sample, starting with `=`, `if … else` giving a value; in
  scripts, a calculation is `$[ … ]` and a command's result `$( … )`
  ([drafts](../../drafts/subjects.md#commands-and-expressions)).

## Design principles

- **Commands first.** A line is a command; computing is asked for with `$[ … ]` (the owner's original
  design).

## Rejected ideas

| Idea | Why not |
|---|---|
| Computing without a block after `set =`, as the owner's prototypes `set result = for name in $items { … }` and `set n = $n * 2` | Better to use `$[ … ]` (the owner) |
| `$( … )` as the expression block | `$[ … ]` (the owner) |
