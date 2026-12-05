# Bool

`true` and `false`, and what counts as false.

## Spec

Nothing decided yet.

## Discussion

### In the earlier drafts

**Written** (`dtypes.ini`, `testing.ini`): `true`, `false`. `wsh-spec.sh` also lists `true` and `false` as
commands ([commands](../commands/README.md#in-the-earlier-drafts)).

**What counts as false** in the v2 code (AI-written, inferred): `false`, `0`, `0.0`, `""`, an empty list and
an empty map.
