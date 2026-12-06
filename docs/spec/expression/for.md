# for

`for … in`, and a `for` that gives a value.

## Usage

Nothing decided yet on the form. The drafts write `for <var> in [<list / iter>] { … }`.

### Details

- A `for` can collect into a list, as [loop](loop.md) can.

## Not decided

- **How a `for` gives a value:** A and B are both strong, but something still feels missing (the owner); the
  agent recommends A. The task in each: the names of the paid orders, in upper case.

  ```
  # A: the body's value is collected, one per round; continue skips a round
  set names = for o in $orders {
      if $o.paid == 0 { continue }
      $o.name.to_uppercase()
  }

  # B: a word such as yield hands a value to the result; a round may hand none or several
  set names = for o in $orders {
      if $o.paid > 0 { yield $o.name.to_uppercase() }
  }
  ```

  A shares one rule with blocks and needs no new word, but a `for` run only for what it does still builds a
  list. B shows where the list is built, but is one more word, and `yield` means a generator in Python and
  JavaScript (`give`, `add`, `collect` may fit better).
- **What A and B leave unsaid:** seeing at the start that a `for` builds a list; results other than a list (a
  map, a sum, the first item that fits); what `break` gives, the list so far or nothing.

## Change history

- **2026-12-06:** a `for` can collect into a list, as `loop` can.
- **2026-12-05:** a `for` that gives a value is useful; methods on the list (C) rejected; A and B under
  consideration.
- **Earlier drafts:** `for <var> in [<list / iter>] { … }`, over a written list, a mapping's keys or a
  command's result ([drafts](../../drafts/subjects.md#for)).

## Design principles

- **A complex `for` stays readable.** Python's `[o.name.upper() for o in orders if o.paid > 0]` is hard to
  read once the expression gets complex (the owner).

## Rejected ideas

| Idea | Why not |
|---|---|
| C: methods on the list with short functions, as Rust's iterators: `orders.filter(o => o.paid > 0).map(o => o.name.to_uppercase())` | Totally not beginner friendly (the owner) |
