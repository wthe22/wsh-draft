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
- `skip` goes to the next round, in place of `continue`; `break` leaves the loop.
- `loop` can collect its body's values into a list, one per round, the same form as [for](for.md).

## Not decided

- `loop 3 { … }`, running its body 3 times: the owner's prototype `set result = loop 3 { $random.int(1, 6) }`
  gives a list of 3 numbers ([drafts](../../drafts/subjects.md#loop)).
- A `loop` giving a value through `break value`, as in Rust: interesting (the owner). In Rust a block gives
  its last expression and a `loop` its `break` value, because the body's last expression runs every round and
  is thrown away:

  ```rust
  let size = { let w = 3; w * 2 };        // a block: its last expression, 6
  let n = loop { break 30; };             // a loop: its break value, 30
  ```

## Change history

- **2026-12-06:** `loop` can collect its body's values into a list; `skip` in place of `continue`.
- **2026-12-05:** no `while`.
- **Earlier drafts:** `loop { … }` with `break` and `continue`; a function wraps a loop only to hand a value
  back ([drafts](../../drafts/subjects.md#loop)).

## Rejected ideas

| Idea | Why not |
|---|---|
| A `while` loop | Easy to get wrong for beginners (the owner) |
| `continue`, as in C, bash, Python and Rust, and in the drafts | `skip` (the owner) |
