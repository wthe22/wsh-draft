# Match

`match` with value patterns and `_`.

## Spec

**Source:** the owner's `match` page (2026-07-05).

Syntax:
```
match (value) {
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

**Source:** the owner, 2026-12-05.

`match` gives a value, so it can be used in computations.

## Notes

> **Not decided:** the page writes `match (value)`, with parentheses. Whether `match` drops them as `if`
> does ([if](if.md)) is not decided.

> **Inferred:** from the example, an arm is one command or a `{ }` block, arms are separated by commas, and
> `match` takes a command's result directly.

## Discussion

### Verdicts

The verdict that `if` and `match` give a value: [if](if.md#verdicts).

### In the earlier drafts

- `case ${x} { 0 => return }`, one arm a line (`mcsm.sh`);
- `case <value> { <value>: <command> }` (`wsh-spec.sh`);
- the parsed result of [argparse](../commands/argparse.md) is matched with `match`.
