# List

## Spec

**Source:** the owner, 2026-12-06.

For now the first item's index is 1. Whether it is 0 or 1 is not settled.

## Notes

> **Not decided:** the [string](string.md#string-operations) page's `"abc"[1, -1] -> "bc"` counts from 0.

## Discussion

### In the earlier drafts

From wconf and the samples:

- **Written** `[pen, eraser, other]` or `[pen eraser other]`: items split by spaces, or by a comma with spaces
  around it; a comma inside an item is escaped. A list may span lines and end with a comma.
- **An item** is read by its index, `${server.vanilla.patterns.1}`, and the length as `${var:len}`
  ([expansions](../core/expansions.md)).
- **Spread** into several arguments with `$..` ([for](../expression/for.md)).
- **Appended to** with `set … +=` ([set](../statements/set.md)).
- **The v2 code:** a `List` of values ([engine](../../drafts/engine.md#data-types-v2)).
