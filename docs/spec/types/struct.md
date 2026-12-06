# Struct

Types a script defines, with named fields.

## Usage

```
struct Name { … }

$Name(field: value, …)    An instance, its fields given by name
$Name(value, …)           An instance, its fields given by position
```

### Details

- A script can define a struct.
- An instance is made by calling the struct with `$`, as a function is called ([fn](../statements/fn.md)).
- An instance is copied, never shared ([variables](../core/variables.md)).

## Examples

```
set you = $Person(name: "claude", age: 30)     # name "claude", age 30
set him = $Person("gpt", 99)                   # name "gpt", age 99
```

## Not decided

- How a field is written. The owner's prototype: `field name: string = ""`; open: the word `field`, how a
  type and a default are written, whether every field has a default ([drafts](../../drafts/subjects.md#struct)).
- The danger of fields given by position: with two fields of one type (`width: int`, `height: int`),
  `$Rect(3, 5)` takes them in the order the struct lists them, so a mix-up passes silently. The owner will
  think of something later.

## Change history

- **2026-12-06:** a script can define a struct; an instance is made with `$Name(…)`, its fields by name or by
  position; an instance is copied.

## Future ideas

- Methods, written with `fn` inside the struct: under consideration (the owner).
