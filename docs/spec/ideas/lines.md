# Lines (idea)

The first token of a line decides its kind.

```
set n = $n * 2             Statement: starts with a keyword; its value parts are expressions
pip install -e .           Command: starts with a bare word; its arguments are words
$items.append($x)          Expression: starts with anything else: $, a number, a quote, [ { (
```

- Keywords: `set`, `if`, `else`, `for`, `loop`, `match`, `fn`, `struct`, `field`, `return`, `break`, `skip`.
- Expression places: the right of `set =`, a condition, `match`'s value, `return`'s value, the list after
  `for … in`, and an expression line. No `$[ ]` in them.
- In a command's words, `$[ … ]` computes: `echo $[$n + 1]`.
- An expression line's value must be used: the line is the last of a block that gives a value, or a call
  that gives nothing (`$items.append($x)`). Otherwise an error before running:
  `$lines.skip(1)` → *value not used: skip() gives a new list; write `set lines = $lines.skip(1)`*.
- At the prompt, a value alone on a line is printed instead.
- A command line's value is dropped; what it prints is shown. `$( )` keeps the value.
- A block's last line is its value where the block is used as a value:
  `set label = if $paid { "Paid" } else { "Unpaid" }`, a `for` collecting a list, a function's body.
- A script's top-level lines run first, then `main` if there is one. Functions and structs can be written
  in any order.

## Why

- A reader and the parser know a line's kind from its first token, without knowing what is defined.
- wip already reads this way: "lines starting with $ will not be executed as commands", conditions such as
  `if not $versions.contains($py_version)`, and the struct method `$self.qty * $self.price`.
- The value-not-used error catches wip's `$lines.skip(1)`, which changes nothing.

## Open

- Whether `$[ ]` is still the form for computing in a command's words. `( )` as in Nushell: clean, but too
  implicit (the owner, 2026-12-09): `echo hello (world!)` would run `world!`. Tried instead:
  [draft 2](../../../samples/ai-draft-2/README.md).
