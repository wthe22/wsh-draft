# set

Setting a variable, and `unset`. How a variable is read: [variables](../core/variables.md).

## Spec

**Source:** the owner's `set` page (2026-07-05).

```
set num = 1
set str = "hello"
set date = 2026-06-29
```

**Source:** the owner, 2026-12-05.

`set` is a statement: it can be used in computations.

## Notes

> **Not decided:** the owner's page ends with an unfinished line, `set ` alone.

## Discussion

### The owner's prototypes

[`samples/scratchpad/dummy.sh`](../../../samples/scratchpad/dummy.sh) (2026-12-05) sets a value without `set` inside a block:
`n = 1`, `n = n * 2` ([blocks](../core/blocks.md#the-owners-prototypes)).

### Open

- **Two ways to set a value.** The prototype writes `set result = { … }` outside the block and `n = 1`
  inside it. Not decided: whether `name = value` is how a value is set inside a block only, everywhere (and
  `set` goes), or a shorthand beside `set`. Two forms for one thing is what the product's "easy to learn"
  rules out ([product](../../design/product.md#the-qualities)).

### In the earlier drafts

`set <options> var op value` (`wsh-spec.sh`):

- **Operators:** `= += -= *= /= %= ^=`. `+=` adds to a number and appends to a list:
  `set data."24 Sep".items += { … }`.
- **Type options:** `--int --str --float --datetime --date --time --bool --mapping --list --optional`, and
  `--const` (`argparse-v1.sh`).
- **What it names:** a path into a value (`set java.min_memory = 1024`, `set data."24 Sep".items`), a name
  built from text (`set $"luminance.{c}" = …`), or the variable another one names (`set ${color} /= 255`
  changes `r` when `color` holds `r`).
- **`unset var`** removes a variable.
- **Its type** is decided by the look of the value (inferred): [words](../core/words.md).

In the AI-written code, `set` computes through 64-bit floats (`"10" += "5"` gives `15.0`) and `*=` on a
missing variable gives `0` without an error ([engine](../../drafts/engine.md#where-the-ai-code-leaves-the-design)).
