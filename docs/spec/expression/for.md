# For

`for … in`.

## Spec

Nothing decided yet.

## Discussion

### In the earlier drafts

`for <var> in [<list / iter>] { … }` (`wsh-spec.sh`). In the samples:

- `for color in [r g b] { … }`, over a written list (`ccratio.sh`);
- `for c in [$..{colors:keys}] { … }`, over a mapping's keys spread into a list (`ccratio.sh`, `mcsm.sh`);
- `for f in [$..(glob -d $"{world_dir}*")] { … }`, over a command's result spread into a list (`mcsm.sh`).

Spreading with `$..` and `:keys`: [expansions](../core/expansions.md).
