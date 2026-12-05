# If

`if`, `else if`, `else`, and how a condition is written. Operators in a condition:
[operators](operators.md).

## Spec

**Source:** the owner's `if` page (2026-07-05), without the parentheses, as the owner decided on
2026-12-05.

```
if condition {
    ...
} else if condition {
    ...
} else {
    ...
}
```

**Source:** the owner, 2026-12-05.

- No parentheses around the condition.
- `{ }` is always required: a reliable marker of where the condition ends.
- `if` gives a value, so it can be used in computations.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `if` and `match` give a value | accepted | 2026-12-05 | So they can be used in computations (the owner) |
| `if` and `match` as control flow only, in a `control/` folder | rejected | 2026-12-05 | The owner wants them to give a value |
| `if condition { … }`: no parentheses, `{ }` always required, as in Rust | accepted | 2026-12-05 | A reliable marker of where the condition ends; a very good option (the owner) |
| `if (condition) { … }`, parentheses around the condition (the owner's `if` page, 2026-07) | rejected | 2026-12-05 | Explicit and adds safety, but feels like a chore; `{ }` already marks the end (the owner) |
| A one-line `if` without `{ }`, as in the samples | rejected | 2026-12-05 | `{ }` is always required. Without it, a second line can look guarded and always run: Apple's "goto fail" bug |

### In the earlier drafts

The [Excel sample](../../../samples/excel.md) uses `if` as a value:
`= if ($self.paid - $self.total > 0) { "Overpaid" } else { "Underpaid" }`.

Older forms, one line, the command on the same line as the condition, no `{ }`:

- `if ${year} == "" echo Invalid year && continue` (`calendar.sh`), no parentheses;
- `if (${user_input} == "") return 0` (`mcsm.sh`), with parentheses.

**Probably slips** in `mcsm.sh`: full-width parentheses `（ ）` in two conditions, and a comparison with
`${select_world}` where `${selected_world}` seems meant.
