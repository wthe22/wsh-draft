# Excel Functions

**Source:** the owner's Excel functions page (2026-07-05).

## Function List

Numbers
- `sum(list)`
- `average(list)`
- `min(list)`
- `max(list)`

Math
- `sin(x)`
- `cos(x)`
- `tan(x)`
- `sqrt(x)`
- `log(b, x)`
- `pow(b, x)`
- `nroot(x, n)`

## Examples

```
# Calculate subtotal
= $self.price * $self.qty

# Calculate total
= sum($self.subtotal)

# Check diff
= if ($self.paid - $self.total > 0) { "Overpaid" } else { "Underpaid" }
```

> **Not decided:** what `$self` is.

> **Interpretation:** the examples allow two readings. In `$self.price * $self.qty`, `$self` reads as one
> row; in `sum($self.subtotal)`, `sum` takes a list, so `$self.subtotal` reads as a whole column.
