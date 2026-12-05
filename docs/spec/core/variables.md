# Variables

How a variable is written, and the special variables. Setting one: [set](../statements/set.md). Reading
parts of one: [expansions](expansions.md).

## Spec

Nothing decided yet.

## Discussion

### In the earlier drafts

**How a variable is written**, newest first:

| Source | In a command | In a calculation | In a string |
|---|---|---|---|
| [Excel sample](../../../samples/excel.md), [string page](../types/string.md) | | `$name` | `{name}` |
| `wsh-spec.sh`, most samples | `${name}` | `{name}` | `{name}` |
| `blocks.sh` | `${args.1}` | `n` (`if (n == 0)`; the older copy in `wtok/tmp/wsh-sample/`: `$[n - 1]`) | `{loops}` |

The drafts disagree:

- The Excel sample writes `$self.price`, in a formula.
- The string page writes `$"Hello, {name}"`, with no `$` inside the braces.
- Older drafts: `${name}` in commands, `{name}` in calculations (`wsh-spec.sh`, most samples); bare `n` in
  calculations (`blocks.sh`).
- Not written anywhere: where `$name` ends. `${name}` marks its end; with `$name`, is `echo $name.txt` the key
  `txt` of `name`, or `name` followed by `.txt`?

**Special variables** (`wsh-spec.sh`): constants `PID`, `SCRIPT`, `FN` (the current function); from the
environment `PATH`, `OS`, `HOSTNAME`; worked out when read `TIME`, `DATE`, `DATETIME`, `TMP`, `USERNAME`.
The samples also use `PWD` (kept by `cd`), `args`, and `SOFTWARE` (a script's metadata, filled by its
`metadata` function in `mcsm.sh`, inferred).

**The v1 engine** keeps every variable in one flat map ([engine](../../drafts/engine.md#engine-v1)).
