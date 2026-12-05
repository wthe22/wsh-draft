# For

`for … in`, and a `for` that gives a value.

## Spec

Nothing decided yet.

## Discussion

### The owner's direction

- A `for` that gives a value is useful (2026-12-05).
- Python's form, `[o.name.upper() for o in orders if o.paid > 0]`, is hard to read once the expression gets
  complex.

### Proposal: how a `for` gives a value

The same task in each idea: the names of the paid orders, in upper case. The sketches write names bare
(`o.paid`) only to keep them short; how a variable is written is not decided.

Without any new feature, a list is built by hand:

```
set names = []
for o in orders {
    if (o.paid > 0) { set names += o.name.to_uppercase() }
}
```

**A. The body's value is collected.** A block's value is its last expression ([blocks](../core/blocks.md)),
so a `for` gives the list of its body's values, one per round; `continue` skips a round.

```
set names = for o in orders {
    if (o.paid == 0) { continue }
    o.name.to_uppercase()
}
```

One rule shared with blocks, no new word, and a complex body reads like any loop. A `for` run only for what
it does (`for f in files { echo $f }`) still builds a list, which is thrown away.

**B. A word adds to the result.** A `for` gives a list only of what its body hands over with a word such as
`yield`; a round may hand over none, one or several.

```
set names = for o in orders {
    if (o.paid > 0) { yield o.name.to_uppercase() }
}
```

The reader sees where the list is built, and a `for` with no `yield` gives nothing. One more word to learn;
in Python and JavaScript `yield` means something else (a generator), so another word may fit better: `give`,
`add`, `collect`.

**C. Methods on the list**, with short functions, as Rust's iterators:

```
set names = orders.filter(o => o.paid > 0).map(o => o.name.to_uppercase())
```

Reads well as a chain, but needs functions written inside an expression (`o => …`), a new concept for a
newcomer, and is not a `for` at all.

**Recommended: A.** It follows the direction for blocks, and a complex `for` stays an ordinary loop body.
If a `for` building a list without saying so feels hidden, B.

**Answer:**

### In the earlier drafts

`for <var> in [<list / iter>] { … }` (`wsh-spec.sh`). In the samples:

- `for color in [r g b] { … }`, over a written list (`ccratio.sh`);
- `for c in [$..{colors:keys}] { … }`, over a mapping's keys spread into a list (`ccratio.sh`, `mcsm.sh`);
- `for f in [$..(glob -d $"{world_dir}*")] { … }`, over a command's result spread into a list (`mcsm.sh`).

Spreading with `$..` and `:keys`: [expansions](../core/expansions.md).
