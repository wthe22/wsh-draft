# Types

Which types there are, and schemas. Each type has its own file: [spec](../README.md#types).

## Spec

Nothing decided yet.

## Discussion

### In the earlier drafts

| Draft | Types |
|---|---|
| `wsh-spec.sh` | string, list, mapping, int, float, bool, none |
| wconf schema | str, int, float, bool, date, time, datetime, none, list, mapping, `any`, an enum `{…}`, unions `int \| none` |
| v2 code | string, integer (64-bit), float (64-bit), bool, list, map with string or integer keys |

Who decides a word's type: [words](../core/words.md).

**Schemas.** A wconf schema states the type of each value, so data read in is known to fit
([formats](../../drafts/formats.md#schemas)). `packing.sh` writes one inside a script
(`set schema."{date}/items/*" = { type: map, content: … }`), with entries like `paid: int | none` and
`variant/{name}/price: int`.
