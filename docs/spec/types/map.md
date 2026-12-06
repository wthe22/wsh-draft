# Map

Maps: keys, nesting. Called mapping in `wsh-spec.sh` and `set --mapping`; map in the v2 code and the wconf
schema.

## Usage

```
{KEY: VALUE, KEY: VALUE, ...}
```

### Details

- Commas between items are required. A comma after the last item is allowed.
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

- Unlike a list, a map needs its commas: `{I: 1 V: 5}` is an error *(inferred)*.

## Not decided

- Which keys a map takes (the drafts: strings or integers), and nesting ([drafts](../../drafts/subjects.md#map)).

## Change history

- **2026-12-06:** `{KEY: VALUE, …}`, commas between items required, a comma after the last item allowed.
- **Earlier drafts:** maps in wconf and the samples, written `{x: 0, y: 0, z: 0}` or `{x:33 y:256 z:9}`
  ([drafts](../../drafts/subjects.md#map)).

## Rejected ideas

| Idea | Why not |
|---|---|
| Items without commas, as wconf's `{x:33 y:256 z:9}` | Commas are required in a map (the owner) |
