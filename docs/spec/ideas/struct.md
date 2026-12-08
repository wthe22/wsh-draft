# Struct (idea)

```
struct Item {
    field id: str
    field price: float
    field stock: int = 0

    fn value() -> float {
        $self.price * $self.stock
    }
}

set pen: Item = {id: P1, price: 1.50}
set items: list[Item] = [{id: P1, price: 1.50}, {id: N1, price: 3.20, stock: 4}]
set pen.stock += 10
echo $pen.value()                            # 15.0
```

- A map becomes a struct wherever the type is known: `set x: T = …`, a parameter, a field, an item of
  `list[T]`, a value of `map[K, T]`, and data read in (`set items: list[Item] = $(csv items.csv)`).
- Each value is read by its field's type. A field with no default is required. A missing or unknown field is
  an error: before running in a literal, when read in data.
- Fields are given only by name: no positional form, so `width` and `height` are never swapped.
- A method is a `fn` inside the struct; `$self` is the instance. A computed value is a method only, not a
  field too.
- `set x.field = …` changes one field. An instance is copied, never shared (decided).

## Why

- One form for a value written in the script and for data read from a file: a map checked against the
  struct. wip asks for it: `{ name: "John Wick", age: 30 }`, "possible idea for list/map/struct syntax?".
- Answers two of struct's Not decided: the mix-up of positional fields, and whether every field has a
  default.

## Open

- Whether a method may change `$self`, and how that is marked.
