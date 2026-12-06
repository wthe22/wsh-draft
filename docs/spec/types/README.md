# Types

Which types there are, and schemas.

## Usage

Nothing decided yet.

## Not decided

- Which types wsh has. `wsh-spec.sh` lists string, list, mapping, int, float, bool and none; the wconf
  schema adds date, time, datetime, `any`, enums and unions (`int | none`).
- Schemas: a wconf schema states the type of each value, so data read in is known to fit; `packing.sh` writes
  one inside a script ([drafts](../../drafts/subjects.md#types)).
- Who decides a word's type: [words](../core/words.md).

## Change history

- **Earlier drafts:** the types of `wsh-spec.sh`, the wconf schema and the v2 code
  ([drafts](../../drafts/subjects.md#types)).
