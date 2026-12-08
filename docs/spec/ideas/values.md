# Values (idea)

## Literals

```
3   3.14   1_000   0xFF               Numbers
"text"   `raw`   $"Hi {name}"         Text
true   false   none
2026-12-08   2026-12-08_09:30:00      A date, a date-time
[a, b, c]   {key: value}              A list, a map: bare words in them are text (decided)
```

- In other expression places, text is quoted: `$sh.OS_NAME == "windows"`.

## Types

`str`, `int`, `float`, `bool`, `none`, `date`, `datetime`, `path`, `ver`, `list[T]`, `map[K, V]`,
[structs](struct.md), [enums](enum.md), and `T | none`.

- A typed place reads a value into its type: a parameter, a field, `set x: T = …`. In
  `set colors: map[str, list[int]] = {0: […]}` the key `0` is text.
- Converting: the type's name as a command, as wip writes it: `$(int $text)`, `$(ver 3.14)`, `$(path $where)`.
  A value that does not fit fails.
- An untyped `set` takes the literal's own type.

## Reading parts

```
$m.key            One key
$m[$k]            The key held in $k
$m[name, age]     Several keys: a list                        (wip)
$s[0]             One item
$s[0, -1]         Several items: "Jk" from "John Wick"        (wip)
$s[0:+4]          4 items from 0: "John"                      (wip)
$s[2:-2]          From 2, all but the last 2: "hn Wi"         (wip)
$s[2:]            From 2 to the end
```

- From text the result is text; from a list, a list.
- A range past the end gives what is there; one index past the end fails.

## Operators

- `+ - * / %`, and `**` for a power. `/` always gives a float.
- `== != < > <= >=`; `not`, `and`, `or`.
- `+` joins text and lists; `*` repeats text.
- Comparing two different types is an error before running: `$(input) == 1`.

## Lists and maps

- A map keeps its keys in the order they were added.
- `for [key, value] in $map { … }` takes each pair apart in the loop's head.
- `1..12` is a range, both ends included, as `$random.int`.
- A method that changes its value gives nothing and stands on its own line: `$items.append($x)`. Every other
  method gives a new value, and its value must be used ([lines](lines.md)).

## Open

- `**` or `^` for a power: the drafts disagree.
- How a word is read where there is no type: by its look, as `set` and wconf do.
