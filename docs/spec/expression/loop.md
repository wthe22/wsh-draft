# Loop

`loop`, `break` and `continue`; no `while`.

## Spec

**Source:** the owner, 2026-12-05.

wsh has no `while`.

**Source:** the owner, 2026-12-06.

`loop` can collect its body's values into a list.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| A `while` loop | rejected | 2026-12-05 | Easy to get wrong for beginners (the owner) |

### The owner's direction

- A `loop` that gives a value through `break value`, as in Rust: interesting (2026-12-05).
- Leaning towards a block being an expression whose last expression is its value:
  [blocks](../core/blocks.md).

### The owner's prototypes

[`samples/scratchpad/dummy.sh`](../../../samples/scratchpad/dummy.sh) (2026-12-05), its comments: "loop <N> times" and
"loops: skip (rename from continue), break".

- **`loop 3 { … }`** runs its body 3 times:

  ```
  loop 3 {
      set n = $n * 2
  }
  ```

- **`skip`** in place of `continue`; `break` stays.
- **Collecting** (2026-12-06): `set result = loop 3 { $random.int(1, 6) }` gives a list of 3 numbers.

Not in the spec yet: if `skip` is decided, the owner's [match](match.md) example (`continue` in an arm) and
the [for](for.md) proposal A (`continue` to skip a round) change with it.

### Open

- **How the two fit.** In Rust both rules hold together: a block gives its last expression, and a `loop`
  gives its `break` value, because its body's last expression runs every round and is thrown away.

  ```rust
  let size = { let w = 3; w * 2 };        // a block: its last expression, 6
  let n = loop { break 30; };             // a loop: its break value, 30
  ```

### In the earlier drafts

`loop { … }` with `break` and `continue` (`blocks.sh`, `calendar.sh`, `mcsm.sh`, `wsh-spec.sh`):

```
loop {
    if (${num} > ${max}) {
        break
    }
    echo $"{loops}: {num}"
    set loops += 1
    set num += num
}
```

The owner's [match](match.md) example also writes `continue` inside an arm.

`calendar.sh` wraps a loop in a function only to hand a value back: `input_year` loops until the year typed
is valid, then `return ${year}`.
