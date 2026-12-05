# Date and time

Dates, times and date-times.

## Spec

Nothing decided yet. The owner's [set](../statements/set.md) page writes `set date = 2026-06-29`.

## Discussion

### In the earlier drafts

**Written** (`dtypes.ini`, `testing.ini`):

| Type | Written | Notes |
|---|---|---|
| date | `2000-02-29` | |
| time | `14:48:00` | |
| datetime | `2022-04-12_14:48:00+07:00` | `_` between date and time, then the offset |

Dates compare: `if (${date1} < date2)` (`wsh-spec.sh`). `set` takes `--datetime --date --time`. The
special variables `TIME`, `DATE`, `DATETIME` are worked out when read ([variables](../core/variables.md)).

The owner's lexer reads `2026-06-29` as the number `2026` and the word `-06-29`
([int](int.md#in-the-earlier-drafts)); the v2 code has no date or time types yet.
