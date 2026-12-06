# datetime

Dates and times from the clock. The type: [datetime](../types/datetime.md).

## Usage

```
datetime …

Give dates and times from the clock.
```

### Details

- One command gives dates and times: `datetime`, the name for now. Its options are not designed yet.

## Not decided

- The whole command, its name too: the owner designs and compares it later.

## Change history

- **2026-12-06:** one command for dates and times, `datetime` for now, not variables.
- **Earlier drafts:** `TIME`, `DATE` and `DATETIME`, variables worked out when read; `calendar.sh` runs the
  program `date` ([drafts](../../drafts/subjects.md#datetime-command)).

## Rejected ideas

| Idea | Why not |
|---|---|
| Variables that change by themselves: the drafts' `TIME`, `DATE`, `DATETIME`, as Batch's `%time%` | A command (the owner). Batch's `%time%` gives another value each time it is read, in the PC's locale |
| A command each: `date`, `time`, `datetime` | One command for all (the owner) |
