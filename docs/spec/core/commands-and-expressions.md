# Commands and expressions

How scripting (statements and commands first) and computation (expressions first) share one language.

## Spec

Nothing decided here yet. Decided in their own scopes:

- a command cannot be used in computations ([commands](../commands/README.md));
- a statement can be used in computations ([statements](../statements/README.md));
- `if` and `match` give a value ([if](../expression/if.md), [match](../expression/match.md)).

## Discussion

### The owner's direction

- The owner likes the idea of an expression-first language like Rust; but for scripts, expressions and
  commands must be well thought out so that both work seamlessly (2026-12-05).
- The two main jobs read code differently: [product](../../design/product.md#scripting-and-computation).

### Open

- **What "used in computations" means.** A command can return a value: `input` does, and never sets a
  variable ([input](../commands/input.md)); the owner's `match` example takes it,
  `match $(input -m "1 + 1 = ?") { … }`. So "a command cannot be used in computations" is not about giving
  a value. It may mean that a command is not allowed where a computation runs (a calculation, a formula
  inside another program). *Interpretation.*

### In the earlier drafts

**Formulas alone** ([Excel sample](../../../samples/excel.md)): a formula for a computed column starts with
`=`, and `$self` is the current row (inferred; `sum($self.subtotal)` reads it as a whole column instead):

```
= $self.price * $self.qty
= sum($self.subtotal)
= if ($self.paid - $self.total > 0) { "Overpaid" } else { "Underpaid" }
```

`if … else` gives a value. Functions: `sum`, `average`, `min`, `max` of a list; `sin`, `cos`, `tan`, `sqrt`,
`log(b, x)`, `pow(b, x)`, `nroot(x, n)`.

**In scripts**, a calculation is written `$[ … ]` and a command's result `$( … )`
([expansions](expansions.md)).
