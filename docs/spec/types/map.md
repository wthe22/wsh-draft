# Map

Maps: keys, nesting. Called mapping in `wsh-spec.sh` and `set --mapping`; map in the v2 code and the wconf
schema.

## Usage

Nothing decided yet.

## Not decided

- How a map is written and read. The drafts: `{x: 0, y: 0, z: 0}` or `{x:33 y:256 z:9}`, keys strings or
  integers, nesting, read as `${server.vanilla.patterns.1}` ([drafts](../../drafts/subjects.md#map)). A key
  is read with `.` ([expansions](../core/expansions.md)).

## Change history

- **Earlier drafts:** maps in wconf and the samples, with string or integer keys
  ([drafts](../../drafts/subjects.md#map)).
