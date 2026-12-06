# List

## Spec

**Source:** the owner, 2026-12-06.

The first item's index is 0.

## Notes

> **Inferred:** the [string](string.md#string-operations) page's `"abc"[1, -1] -> "bc"` fits: one item
> removed from the start, one from the end. So does `wsh-spec.sh`'s `${var:~1,-1}`, "exclude 1st and last".

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| The first index is 1, for now | replaced | 2026-12-06 | Replaced by 0 the same day |
| The first index is 0 | accepted | 2026-12-06 | It fits the mental model of how many items to remove from the beginning or the end, as `-1` removes the last item (the owner) |

### In the earlier drafts

From wconf and the samples:

- **Written** `[pen, eraser, other]` or `[pen eraser other]`: items split by spaces, or by a comma with spaces
  around it; a comma inside an item is escaped. A list may span lines and end with a comma.
- **An item** is read by its index, `${server.vanilla.patterns.1}`, and the length as `${var:len}`
  ([expansions](../core/expansions.md)).
- **Spread** into several arguments with `$..` ([for](../expression/for.md)).
- **Appended to** with `set … +=` ([set](../statements/set.md)).
- **The v2 code:** a `List` of values ([engine](../../drafts/engine.md#data-types-v2)).
