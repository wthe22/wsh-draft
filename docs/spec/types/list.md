# List

## Usage

Nothing decided yet beyond the index.

### Details

- The first item's index is 0.
- `"abc"[1, -1]` gives `"bc"` ([string](string.md)): one item removed from the start, one from the end
  *(inferred)*.

## Examples

```
$random.weighted([1 2 3 4])     # 3: the index of the fourth item
```

## Not decided

- How a list is written and read. The drafts: `[pen, eraser, other]` or `[pen eraser other]`, read by index as
  `${server.vanilla.patterns.1}`, spread with `$..`, appended to with `set … +=`
  ([drafts](../../drafts/subjects.md#list)).

## Change history

- **2026-12-06:** the first index is 0.
- **Earlier drafts:** lists in wconf and the samples ([drafts](../../drafts/subjects.md#list)).

## Design principles

- **An index counts what is removed:** 0 from the start, and `-1` removes the last item.

## Rejected ideas

| Idea | Why not |
|---|---|
| The first index is 1 (decided for a few hours, 2026-12-06) | 0 fits the mental model of how many items to remove from the beginning or the end, as `-1` removes the last item (the owner) |
