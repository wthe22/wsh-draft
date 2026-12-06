# List

## Usage

```
[ITEM ITEM ...]
[ITEM, ITEM, ...]
```

### Details

- Spaces and commas both separate items; commas are optional, and a comma after the last item is allowed.
- Nothing in a list is computed outside an expression block: `[1 -2]` is two items, `1` and `-2`
  ([commands and expressions](../core/commands-and-expressions.md)).
- The first item's index is 0.
- `"abc"[1, -1]` gives `"bc"` ([string](string.md)): one item removed from the start, one from the end
  *(inferred)*.

## Examples

```
set fruits = [apple banana coconut]
set fruits = [apple, banana, coconut]      # the same list
set fruits = [
    apple,
    banana,
    coconut,
]                                          # the same list

$random.weighted([1 2 3 4])                # 3: the index of the fourth item
```

## Not decided

- How an item is read, spread and appended. The drafts: by index as `${server.vanilla.patterns.1}`, spread
  with `$..`, appended to with `set … +=` ([drafts](../../drafts/subjects.md#list)).

## Change history

- **2026-12-06:** the first index is 0; commas between items optional; a comma after the last item allowed;
  `[1 -2]` is `[1, -2]`.
- **Earlier drafts:** lists in wconf and the samples, written `[pen, eraser, other]` or `[pen eraser other]`
  ([drafts](../../drafts/subjects.md#list)).

## Design principles

- **Spaces separate items,** so a list can hold arg-like things.
- **An index counts what is removed:** 0 from the start, and `-1` removes the last item.

## Rejected ideas

| Idea | Why not |
|---|---|
| The first index is 1 (decided for a few hours, 2026-12-06) | 0 fits the mental model of how many items to remove from the beginning or the end, as `-1` removes the last item (the owner) |
