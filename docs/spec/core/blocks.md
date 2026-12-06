# Blocks

`{ … }`: the body of `if`, `match`, `loop`, `for` and `fn`, and whether a block gives a value.

## Usage

Nothing decided yet.

## Not decided

- **A block as an expression**, as in Rust, whose last expression is its value: the owner leans towards it
  (2026-12-05). The owner's prototype:

  ```
  set result = {
      set n = 1
      loop 3 {
          set n = $n * 2
      }
      $n
  }
  ```

  Its last line, `$n` alone, is its value: `result` is 8 *(inferred)*.
- **Which line is the value.** Rust marks it by leaving out the `;`; wsh lines have no `;`. What a block
  gives when its last line is `set` or a command such as `echo`.
- **A line holding only a value is never run.** In bash a line `$n` runs whatever `n` holds; the product rules
  out a value run as code ([product](../../design/product.md#the-qualities)). In the prototype the same line
  gives the block its value.

## Change history

- **Earlier drafts:** every block is `{ … }` after its statement; a `match` arm may be one command
  ([drafts](../../drafts/subjects.md#blocks)).
