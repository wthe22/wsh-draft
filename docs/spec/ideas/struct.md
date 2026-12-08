# Struct (idea)

```
struct Rect {
    field width: float
    field height: float

    # A type function: no self. Called on the type: $Rect.square(4)
    fn square(size: float) -> Rect {
        return {width: $size, height: $size}
    }

    # A method: self first. Called on an instance: $r.area()
    fn area(self) -> float {
        $self.width * $self.height
    }
}

set r: Rect = {width: 3, height: 5}
set s = $Rect.square(4)
set r.width += 1
echo $r.area() $s.area()                     # 20.0 16.0
```

## Making one

- A map becomes a struct wherever the type is known: `set x: T = …`, a parameter, a field, an item of
  `list[T]`, a value of `map[K, T]`, a function's return value, and data read in
  (`set items: list[Item] = $(csv items.csv)`).
- Each value is read by its field's type. A field with no default is required. A missing or unknown field is
  an error: before running in a literal, when read in data.
- Fields are given only by name: no positional form, so `width` and `height` are never swapped.
- A field's default is worked out each time an instance is made: `field made: datetime = $(datetime)`.
- A type function that returns the struct is a constructor, as Rust's `Rect::square(4)` and Python's
  classmethod. It builds the value as a map, which its return type reads. A struct can have any number,
  named for what they take: `square`, `hex`, `parse`, `from_row`.

## Functions in a struct

- A `fn` whose first parameter is `self` is a method, called on an instance: `$r.area()`. `$self` is the
  instance.
- A `fn` without `self` is a type function, called on the type: `$Rect.square(4)`. `$Rect` is the type.
- A computed value is a method only, not a field too.
- `set x.field = …` changes one field. An instance is copied, never shared (decided).

## Why

- One form for a value written in the script and for data read from a file: a map checked against the
  struct. wip asks for it: `{ name: "John Wick", age: 30 }`, "possible idea for list/map/struct syntax?".
- `self` written in the parameter list (Rust, Python) shows which kind a `fn` is on its first line, and
  `$self` is declared like any other name.
- Other ways to make one are plain functions on the type: no special name, no overloading.

## Open

- `self` in the list, or a keyword for type functions: `static fn` (Swift, Java, C#, TypeScript).
- A check run after every instance is made, as Pydantic's validators or Kotlin's `init { }`, so a `price`
  below 0 is caught whether the item came from a literal, a file or a type function.
- Whether a method may change `$self`.
