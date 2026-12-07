# for

`for … in`, and a `for` that gives a value.

## Usage

```
for <var> in <list/iterable> {
    commands here
    <optional value>
}
```

### Details

- Each round, `<var>` holds the next item. It is named bare after `for` and read as `$var` in the body
  (`{var}` in `$"…"`).
- The value at the end is optional. With it, a `for` inside `$[ … ]` gives the list of these values, one per
  round, the same form as [loop](loop.md).
- A round's value is its body's last expression ([blocks](../core/blocks.md)).
- `skip` skips a round: it adds nothing to the list.
- Over a map, each round gets one key and its value, as a pair; `set [key, value] = $pair` takes it apart
  ([map](../types/map.md)).
- As a command's argument, `for` is a word: `echo for name in $items { … }` passes the word `for`
  *(inferred)*. `echo $[for …]` gives the list ([commands and expressions](../core/commands-and-expressions.md)).

## Examples

```
set num = 0
for word in [apple, banana, coconut] {
    set num += 1
    echo $"{num}. {word}"
}
# 1. apple
# 2. banana
# 3. coconut

# the names of the paid orders, in upper case
set names = $[for o in $orders {
    if $o.paid == 0 { skip }
    $o.name.to_uppercase()
}]
# ["ADA", "LIN"]

for pair in {I: 1, V: 5, X: 10} {
    set [key, value] = $pair
    echo $"{key}: {value}"
}
# I: 1
# V: 5
# X: 10
```

## Not decided

- What a `for` with no value at the end gives, and whether a last line that is a command, such as `echo`, is
  a value.
- What `<list/iterable>` covers besides lists and maps: a range, a file's lines.
- Results other than a list: a map, a sum, the first item that fits.
- What `break` gives: the list so far, or nothing.

## Change history

- **2026-12-06:** `for <var> in <list/iterable> { … }`, the value at the end optional; a `for` collects its
  body's values into a list, one per round, the same form as `loop` (A), inside `$[ … ]`; over a map, pairs.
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
