# for

`for … in`, and a `for` that gives a value.

## Usage

Nothing decided yet on the form. The drafts write `for <var> in [<list / iter>] { … }`.

### Details

- A `for` gives the list of its body's values, one per round, the same form as [loop](loop.md).
- A round's value is its body's last expression ([blocks](../core/blocks.md)).
- `continue` skips a round: it adds nothing to the list.

## Examples

```
# the names of the paid orders, in upper case
set names = for o in $orders {
    if $o.paid == 0 { continue }
    $o.name.to_uppercase()
}
# ["ADA", "LIN"]
```

## Notes

- A `for` run only for what it does (`for f in $files { echo $f }`) still builds a list, which is thrown away
  *(inferred)*.

## Not decided

- Results other than a list: a map, a sum, the first item that fits.
- What `break` gives: the list so far, or nothing.
- `skip` in place of `continue` ([loop](loop.md)).

## Change history

- **2026-12-06:** a `for` collects its body's values into a list, one per round, the same form as `loop` (A).
- **2026-12-05:** a `for` that gives a value is useful; methods on the list (C) rejected; A and B under
  consideration.
- **Earlier drafts:** `for <var> in [<list / iter>] { … }`, over a written list, a mapping's keys or a
  command's result ([drafts](../../drafts/subjects.md#for)).

## Design principles

- **One form for `loop` and `for`:** both collect their body's values.
- **A complex `for` stays readable.** Python's `[o.name.upper() for o in orders if o.paid > 0]` is hard to
  read once the expression gets complex (the owner).

## Rejected ideas

| Idea | Why not |
|---|---|
| B: a word such as `yield` hands a value to the result: `set names = for o in $orders { if $o.paid > 0 { yield $o.name.to_uppercase() } }` | A instead, consistent with `loop` (the owner). Weighed: B shows where the list is built, but is one more word, and `yield` means a generator in Python and JavaScript |
| C: methods on the list with short functions, as Rust's iterators: `orders.filter(o => o.paid > 0).map(o => o.name.to_uppercase())` | Totally not beginner friendly (the owner) |
