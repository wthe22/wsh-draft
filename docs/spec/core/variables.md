# Variables

How a variable is written, and the special variables. Setting one: [set](../statements/set.md). Reading
parts of one: [expansions](expansions.md).

## Spec

Nothing decided yet.

## Discussion

### The owner's prototypes

[`samples/scratchpad/dummy.sh`](../../../samples/scratchpad/dummy.sh) (2026-12-05) reads a variable as `$n`, in a calculation
(`set n = $n * 2`) and as a block's value ([blocks](blocks.md#the-owners-prototypes)).

### Open

- **Creating a variable or changing one.** In the prototype `set n = 1` creates `n` and `set n = $n * 2`
  changes it, in the same form. So a misspelt name silently creates a new variable: with `set nn = $n * 2`
  the loop changes nothing and no error is given. The product wants misspelt names found before running
  ([product](../../design/product.md#scripts-first-checked-first)). Rust separates the two: `let mut n = 1;`
  creates, `n = n * 2;` changes, and a misspelt `nn = n * 2;` is an error.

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
