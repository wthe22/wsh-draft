# loop

`loop`, `break` and `skip`; no `while`.

## Usage

```
loop {
    ...
    skip     # go to the next round
    break    # leave the loop
}
```

### Details

- wsh has no `while`.
- `skip` goes to the next round, in place of `continue`.
- `break` leaves the loop. It gives no value.
- Inside `$[ … ]`, `loop` can collect its body's values into a list, one per round, the same form as
  [for](for.md).

## Not decided

- `loop 3 { … }`, running its body 3 times: the owner's prototype collects 3 rolls,
  `set result = loop 3 { $random.int(1, 6) }`, now written inside `$[ … ]` ([drafts](../../drafts/subjects.md#loop)).

## Change history

- **2026-12-06:** `loop` can collect its body's values into a list; `skip` in place of `continue`; `break`
  gives no value.
- **2026-12-05:** no `while`.
- **Earlier drafts:** `loop { … }` with `break` and `continue`; a function wraps a loop only to hand a value
  back ([drafts](../../drafts/subjects.md#loop)).

## Future ideas

- `break` leaving N nested loops, as bash's and PHP's `break 2`, or a named loop, as `break outer` in Java, Go
  and Swift (the owner).

## Rejected ideas

| Idea | Why not |
|---|---|
| A `while` loop | Easy to get wrong for beginners (the owner) |
| `continue`, as in C, bash, Python and Rust, and in the drafts | `skip` (the owner) |
| `break VALUE` giving the loop a value, as Rust's `let n = loop { break 30; };`, Ruby's and Zig's | `break` returns no value (the owner). Weighed: it stops at the first item that fits and gives it back; a function's `return` does that too |
