# Map

Called mapping in `wsh-spec.sh` and `set --mapping`; map in the v2 code and the wconf schema.

## Spec

Nothing decided yet.

## Discussion

### In the earlier drafts

From wconf and the samples:

- **Written** `{x: 0, y: 0, z: 0}` or `{x:33 y:256 z:9}`: spaces around keys and values are trimmed, so a key
  may hold spaces (`{soy sauce: 30}`). It may span lines and end with a comma.
- **Keys** are strings or integers (`set colors = { 0: [0, 0, 0], A: [0, 255, 0] }`); a schema may require
  integer keys.
- **Nesting** in the samples: `set server = { vanilla: { name: Vanilla, patterns: [server.jar] } }`.
- **Read** as `${server.vanilla.patterns.1}`, a key from another variable as `${colors.{c}}`, the keys as
  `${var:keys}` ([expansions](../core/expansions.md)).
- **The v2 code:** a `Map` from `Key` (`Str` or `Int`) to value
  ([engine](../../drafts/engine.md#data-types-v2)).
