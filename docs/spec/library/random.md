# Random

Random numbers: `$random`.

## Spec

**Source:** the owner, 2026-12-06: the scratchpad prototype and the owner's answers on it.

- `$random` can be used in computations.
- For now `$random` is built in. The plan is to make it an instance of a [struct](../types/struct.md), once
  structs are designed.
- `$random.int(1, 6)` gives a whole number from 1 to 6, and `$random.float(0, 2)` a number from 0 to 2, both
  uniform. Both ends are always included.
- `$random.weighted([1 2 3 4])` picks one item by the weights in the list and gives the chosen item's index
  ([list](../types/list.md#spec)).
- Every call changes `$random`: it moves to its next state.

## Notes

> **Interpretation:** the owner said "always include" of `$random`, adding "never be evil like other
> languages that trap beginners"; it may hold for every range in wsh.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `random` a command, kept out of computations as `input` is | rejected | 2026-12-06 | `input` is kept out only because it needs user input; random needs none (the owner) |
| The top end left out, as in PowerShell (`Get-Random -Minimum 1 -Maximum 7`), C# (`Next(1, 7)`) and Go (`IntN(6) + 1`) | rejected | 2026-12-06 | A trap for beginners (the owner) |
| `$random.set_seed(seed, [sequence])`, with `sequence` the generator's state, for saving and resuming | rejected | 2026-12-06 | A generator's state may be more than one number (the owner) |
