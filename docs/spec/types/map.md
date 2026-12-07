# Map

Maps: keys, nesting. Called mapping in `wsh-spec.sh` and `set --mapping`; map in the v2 code and the wconf
schema.

## Usage

```
{KEY: VALUE, KEY: VALUE, ...}
```

### Details

- Commas separate items, as in a [list](list.md). A comma after the last item is always allowed.
- A key is read with `.`: `$name.key` ([expansions](../core/expansions.md)).
- A `for` over a map gets one key and its value each round, as a pair ([for](../expression/for.md)).

## Examples

```
set numerals = {I: 1, V: 5, X: 10}
set numerals = {
    I: 1,
    V: 5,
    X: 10,
}                                    # the same map
echo $numerals.V                     # 5
```

## Notes

- A key or a value with a space in it is quoted: `{"soy sauce": 30}` *(inferred)*.

## Not decided

- Which keys a map takes (the drafts: strings or integers), and nesting ([drafts](../../drafts/subjects.md#map)).

## Change history

- **2026-12-07:** commas separate items, as in a list; a comma after the last item is always allowed.
- **2026-12-06:** `{KEY: VALUE …}`; commas optional, as in a list; a comma after the last item allowed.
- **Earlier drafts:** maps in wconf and the samples, written `{x: 0, y: 0, z: 0}` or `{x:33 y:256 z:9}`
  ([drafts](../../drafts/subjects.md#map)).

## Design principles

- **Commas separate items,** as in a list, and a comma after the last item is always allowed, unlike JSON.

## Rejected ideas

| Idea | Why not |
|---|---|
| Spaces separating items, so a map can hold arg-like things (decided 2026-12-06) | The same as a list: not feasible there (the owner) |
