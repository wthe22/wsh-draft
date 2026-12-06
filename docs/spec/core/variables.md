# Variables

How a variable is written, and the special variables. Setting one: [set](../statements/set.md). Reading
parts of one: [expansions](expansions.md).

## Spec

**Source:** the owner, 2026-12-05.

The language does not tell creating a variable from changing one. A misspelt name is caught by tools:
[lsp](../../tooling/lsp.md).

**Source:** the owner, 2026-12-06.

A value is always copied, never shared: after `set him = $you`, changing `$him` leaves `$you` as it was. This
holds for every value, an instance of a [struct](../types/struct.md) too: `set r2 = $random` makes a second
generator that gives the same numbers as `$random`.

## Discussion

### The owner's prototypes

[`samples/scratchpad/dummy.sh`](../../../samples/scratchpad/dummy.sh) (2026-12-05) reads a variable as `$n`, in a calculation
(`set n = $n * 2`) and as a block's value ([blocks](blocks.md#the-owners-prototypes)).

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| Creating a variable written apart from changing it (Rust's `let`), so a misspelt `set nn = $n * 2` is an error | rejected | 2026-12-05 | Not a language design problem: tools catch it, as an LSP flags an unused variable (the owner; [lsp](../../tooling/lsp.md)) |
| A value shared between two names, as objects are in Python, JavaScript, Java and C# | rejected | 2026-12-06 | A trap for all levels of experience (the owner) |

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
  `txt` of `name`, or `name` followed by `.txt`? Decided: [expansions](expansions.md#spec).

**Special variables** (`wsh-spec.sh`; what the owner decided since: [env](../library/env.md)): constants `PID`, `SCRIPT`, `FN` (the current function); from the
environment `PATH`, `OS`, `HOSTNAME`; worked out when read `TIME`, `DATE`, `DATETIME`, `TMP`, `USERNAME`.
The samples also use `PWD` (kept by `cd`), `args`, and `SOFTWARE` (a script's metadata, filled by its
`metadata` function in `mcsm.sh`, inferred).

**The v1 engine** keeps every variable in one flat map ([engine](../../drafts/engine.md#engine-v1)).
