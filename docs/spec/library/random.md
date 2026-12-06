# Random

Random numbers: `$random`.

## Usage

```
$random.int(MIN, MAX)        A whole number from MIN to MAX
$random.float(MIN, MAX)      A number from MIN to MAX
$random.weighted(WEIGHTS)    The index of an item, picked by the weights in a list
```

### Details

- Both ends are always included. `int` and `float` are uniform.
- `weighted` gives the chosen item's index, counted from 0 ([list](../types/list.md)).
- Every call changes `$random`: it moves to its next state.
- For now `$random` is built in.

## Examples

```
echo $random.int(1, 6)              # 4: a die roll; 6 can come up
echo $random.float(0, 2)            # 1.37
echo $random.weighted([1 2 3 4])    # 3: index 3 comes up 4 times in 10
```

## Notes

- The top end is included: `$random.int(1, 6)` can give 6, where PowerShell, C# and Go leave it out.

## Not decided

- Whether every range in wsh includes both ends. The owner said "always include" of `$random`, adding "never
  be evil like other languages that trap beginners".
- Seeding `$random`, and saving and resuming its state.

## Change history

- **2026-12-06:** `$random.int`, `$random.float` and `$random.weighted`, both ends included; built in for now,
  a struct instance later.

## Design principles

- **No traps for beginners.** Both ends of a range are included.

## Future ideas

- `$random` as an instance of a [struct](../types/struct.md), once structs are designed (the owner's plan).

## Rejected ideas

| Idea | Why not |
|---|---|
| The top end left out, as PowerShell (`Get-Random -Minimum 1 -Maximum 7`), C# (`Next(1, 7)`) and Go (`IntN(6) + 1`) | A trap for beginners (the owner) |
| `$random.set_seed(seed, [sequence])`, `sequence` the state, for saving and resuming | A generator's state may be more than one number (the owner) |
