# if

`if`, `else if`, `else`, and how a condition is written. Operators in a condition:
[operators](operators.md).

## Usage

```
if condition {
    ...
} else if condition {
    ...
} else {
    ...
}
```

### Details

- No parentheses around the condition.
- `{ }` is always required; it marks where the condition ends.
- On a line of its own `if` is a command; inside an expression block it gives a value
  ([commands and expressions](../core/commands-and-expressions.md)).

## Examples

```
if $done {
    echo "All done"
} else {
    echo "Still working"
}

set label = if $paid { "Paid" } else { "Unpaid" }     # Paid
```

## Notes

- `{ }` is required even for a single command: `if $done echo Done` is an error *(inferred)*.

## Change history

- **2026-12-05:** no parentheses; `{ }` always required; `if` gives a value.
- **2026-07-05:** the owner's `if` page: `if (condition) { … } else if (condition) { … } else { … }`.
- **Earlier drafts:** one-line forms with no `{ }`, such as `if ${year} == "" echo Invalid year && continue`;
  the Excel sample uses `if` as a value ([drafts](../../drafts/subjects.md#if)).

## Design principles

- **`{ }` marks where the condition ends**, so no parentheses are needed, and no line looks guarded when it
  is not.

## Rejected ideas

| Idea | Why not |
|---|---|
| `if` and `match` as control flow only, in a `control/` folder | The owner wants them to give a value |
| `if (condition) { … }` (the owner's `if` page, 2026-07) | Explicit and adds safety, but feels like a chore; `{ }` already marks the end (the owner) |
| A one-line `if` without `{ }`, as in the samples | Without `{ }`, a second line can look guarded and always run: Apple's "goto fail" bug |
