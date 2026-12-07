# List

## Usage

```
[ITEM, ITEM, ...]
```

### Details

- Commas separate items. A comma after the last item is always allowed.
- Nothing in a list is computed outside an expression block
  ([commands and expressions](../core/commands-and-expressions.md)).
- The first item's index is 0.
- `"abc"[1, -1]` gives `"bc"` ([string](string.md)): one item removed from the start, one from the end
  *(inferred)*.

## Examples

```
set fruits = [apple, banana, coconut]
set fruits = [
    apple,
    banana,
    coconut,
]                                          # the same list

$random.weighted([1, 2, 3, 4])             # 3: the index of the fourth item
```

## Notes

- `[1 -2]` is an error: two items need a comma between them *(inferred)*.

## Not decided

- How an item is read, spread and appended. The drafts: by index as `${server.vanilla.patterns.1}`, spread
  with `$..`, appended to with `set … +=` ([drafts](../../drafts/subjects.md#list)).

## Change history

- **2026-12-07:** commas separate items; a comma after the last item is always allowed. An arg-like list gets
  its own command, function or syntax later.
- **2026-12-06:** the first index is 0; commas between items optional; a comma after the last item allowed;
  `[1 -2]` is `[1, -2]`.
- **Earlier drafts:** lists in wconf and the samples, written `[pen, eraser, other]` or `[pen eraser other]`
  ([drafts](../../drafts/subjects.md#list)).

## Design principles

- **Commas separate items,** and a comma after the last item is always allowed, unlike JSON.
- **An index counts what is removed:** 0 from the start, and `-1` removes the last item.

## Future ideas

- A command, a function or a special syntax for an arg-like list, apart from the normal list (the owner).

## Rejected ideas

| Idea | Why not |
|---|---|
| Spaces separating items, so a list can hold arg-like things (decided 2026-12-06) | Not feasible in a normal list; an arg-like list gets its own command, function or syntax (the owner) |
| The first index is 1 (decided for a few hours, 2026-12-06) | 0 fits the mental model of how many items to remove from the beginning or the end, as `-1` removes the last item (the owner) |
