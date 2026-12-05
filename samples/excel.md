# Excel Functions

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
