# datetime

Dates and times from the clock. The type: [datetime](../types/datetime.md).

## Spec

**Source:** the owner, 2026-12-06.

- One command gives dates and times: `datetime`, the name for now.
- It can be used in computations.

## Notes

> **Not decided:** how the two groups of commands, usable in computations and not, are named. Until then
> [commands](README.md#spec) says a command is not allowed in a computation, and `datetime` is the
> exception.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| The time as variables that change by themselves (the drafts' `TIME`, `DATE`, `DATETIME`) | rejected | 2026-12-06 | A command (the owner). Weighed: Batch's `%time%` gives another value each time it is read, written in the PC's locale |
| A command for each: `date`, `time`, `datetime` | rejected | 2026-12-06 | One command for all, `datetime` for now (the owner) |
| A command not allowed in computations | rejected | 2026-12-06 | It must be usable in computations (the owner). Weighed: Excel's `TODAY()` is allowed in a formula |

### Open

- **The whole command:** the owner designs and compares it later (2026-12-06).

### In the earlier drafts

- `wsh-spec.sh`: `TIME`, `DATE` and `DATETIME`, variables worked out when read.
- `calendar.sh`: `${date +%Y-%m-%d}`, the program `date`.
