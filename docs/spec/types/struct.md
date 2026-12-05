# Struct

Types a script defines, with named fields.

## Spec

**Source:** the owner, 2026-12-06.

- A script can define a struct: `struct Person { … }`.
- An instance is made by calling the struct with `$`, as a function is called
  ([fn](../statements/fn.md#spec)). Its fields are given by name or by position:

  ```
  set you = $Person(name: "claude", age: 30)
  set him = $Person("gpt", 99)
  ```

- An instance is copied, never shared ([variables](../core/variables.md#spec)).

## Discussion

### The owner's direction

- Methods, written with `fn` inside the struct: under consideration (2026-12-06).
- Fields given by position are wanted, but they are a danger: with two fields of one type (`width: int`,
  `height: int`), `$Rect(3, 5)` takes them in the order the struct lists them, so a mix-up passes silently.
  The owner will think of something for it later (2026-12-06).

### The owner's prototypes

[`samples/scratchpad/dummy.sh`](../../../samples/scratchpad/dummy.sh) (2026-12-06):

```
struct Person {
    field name: string = ""
    field age: int = 0
}
```

Not decided beyond the Spec: the word `field`, how a field's type and default are written, and whether every
field has a default.
