# loop

`loop`, `break` and `continue`; no `while`.

## Usage

```
loop {
    ...
}
```

### Details

- wsh has no `while`.
- `loop` can collect its body's values into a list.

## Not decided

- `loop 3 { … }`, running its body 3 times, and `skip` in place of `continue` (the owner's prototype,
  [drafts](../../drafts/subjects.md#loop)). If `skip` is decided, a `continue` inside a `match` arm or a
  `for` changes with it.
- How collecting is written. The owner's prototype: `set result = loop 3 { $random.int(1, 6) }` gives a list
  of 3 numbers.
- A `loop` giving a value through `break value`, as in Rust: interesting (the owner). In Rust a block gives
  its last expression and a `loop` its `break` value, because the body's last expression runs every round and
  is thrown away:

  ```rust
  let size = { let w = 3; w * 2 };        // a block: its last expression, 6
  let n = loop { break 30; };             // a loop: its break value, 30
  ```

## Change history

- **2026-12-06:** `loop` can collect its body's values into a list.
- **2026-12-05:** no `while`.
- **Earlier drafts:** `loop { … }` with `break` and `continue`; a function wraps a loop only to hand a value
  back ([drafts](../../drafts/subjects.md#loop)).

## Rejected ideas

| Idea | Why not |
|---|---|
| A `while` loop | Easy to get wrong for beginners (the owner) |
