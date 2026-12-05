# Blocks

`{ … }`: the body of `if`, `match`, `loop`, `for` and `fn`, and whether a block gives a value.

## Spec

Nothing decided yet.

## Discussion

### The owner's direction

- Leaning towards a block being an expression, as in Rust, whose last expression is its value (2026-12-05).

  ```rust
  let size = {
      let w = 3;
      w * 2          // no `;`: the block's value, 6
  };
  ```

### Open

- **Which line is the value.** Rust marks it by leaving out the `;`; wsh lines have no `;`. What a block
  gives when its last line is a statement such as `set`, or a command such as `echo`, is not decided.

### In the earlier drafts

Every block is `{ … }` after its statement: `if (…) { … }`, `match (…) { … }`, `loop { … }`,
`for … in […] { … }`, `fn name { … }`. A `match` arm may be one command instead of a block
([match](../expression/match.md)). The owner's parser plans blocks but does not parse them yet
([engine](../../drafts/engine.md#parser)).
