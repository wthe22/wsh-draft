# match

`match` with value patterns and `_`.

## Usage

```
match value {
    pattern1 => {
        ...
    },
    pattern2 => {
        ...
    },
    _ => {
        ...
    },
}
```

### Details

- No parentheses around the value, as in [if](if.md).
- On a line of its own `match` is a command; inside an expression block it gives a value
  ([commands and expressions](../core/commands-and-expressions.md)).
- `_` matches any other value *(inferred)*.
- An arm is a value, one command or a `{ }` block, and arms are separated by commas *(inferred)*.

## Examples

```
match $n {
    0 => "none",
    1 => "one",
    _ => "many",
}
# "one" when $n is 1
```

## Change history

- **2026-12-05:** no parentheses around the value; `match` gives a value.
- **2026-07-05:** the owner's `match` page: `match (value) { pattern => { … }, _ => { … } }`.
- **Earlier drafts:** `case ${x} { 0 => return }` and `case <value> { <value>: <command> }`
  ([drafts](../../drafts/subjects.md#match)).

## Design principles

- **The same form as `if`:** the `{` marks where the value ends.

## Rejected ideas

| Idea | Why not |
|---|---|
| `match (value) { … }` (the owner's `match` page, 2026-07) | Parentheses dropped, as in `if` (the owner) |
