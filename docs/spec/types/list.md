# List

## Spec

Nothing decided yet.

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
