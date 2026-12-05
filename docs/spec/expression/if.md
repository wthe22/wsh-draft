# If

`if`, `else if`, `else`, and how a condition is written. Operators in a condition:
[operators](operators.md).

## Spec

**Source:** the owner's `if` page (2026-07-05).

```
if (condition) {
    ...
} else if (condition) {
    ...
} else {
    ...
}
```

**Source:** the owner, 2026-12-05.

`if` gives a value, so it can be used in computations.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `if` and `match` give a value | accepted | 2026-12-05 | So they can be used in computations (the owner) |
| `if` and `match` as control flow only, in a `control/` folder | rejected | 2026-12-05 | The owner wants them to give a value |

### In the earlier drafts

The [Excel sample](../../../samples/excel.md) uses `if` as a value:
`= if ($self.paid - $self.total > 0) { "Overpaid" } else { "Underpaid" }`.

Older forms, one line, the command on the same line as the condition:

- `if ${year} == "" echo Invalid year && continue` (`calendar.sh`), no parentheses;
- `if (${user_input} == "") return 0` (`mcsm.sh`), with parentheses.

**Probably slips** in `mcsm.sh`: full-width parentheses `（ ）` in two conditions, and a comparison with
`${select_world}` where `${selected_world}` seems meant.
