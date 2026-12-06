# Match

`match` with value patterns and `_`.

## Spec

**Source:** the owner's `match` page (2026-07-05), without the parentheses, as the owner decided on
2026-12-05; the example replaced at the owner's request, 2026-12-06.

Syntax:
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

Example:
```
match $n {
    0 => "none",
    1 => "one",
    _ => "many",
}
```

**Source:** the owner, 2026-12-05.

- No parentheses around the value, as in [if](if.md).
- `match` gives a value, so it can be used in computations.

## Notes

> **Inferred:** from the owner's examples, an arm is a value, one command or a `{ }` block, and arms are
> separated by commas. The earlier example (below) also takes a command's result directly.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `match value { … }`: no parentheses, as `if` | accepted | 2026-12-05 | The same form as `if`, whose `{` marks where the condition ends (the proposal); the owner said yes |
| `match (value) { … }` (the owner's `match` page, 2026-07) | rejected | 2026-12-05 | Parentheses dropped, as in `if` (the owner) |

The verdict that `if` and `match` give a value: [if](if.md#verdicts).

### The owner's earlier example

The example of the owner's `match` page, replaced on 2026-12-06: it used `input -m`, rejected since
([input](../commands/input.md#verdicts)), and a spec example keeps to syntax that is unlikely to change (the
owner).

```
match $(input -m "1 + 1 = ?") {
    2 => echo Correct,
    11 => {
        echo ...
    },
    _ => {
        echo Wrong
        continue
    },
}
```

### In the earlier drafts

- `case ${x} { 0 => return }`, one arm a line (`mcsm.sh`);
- `case <value> { <value>: <command> }` (`wsh-spec.sh`);
- the parsed result of [argparse](../commands/argparse.md) is matched with `match`.
