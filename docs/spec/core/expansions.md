# Expansions

Forms starting with `$` that put a value into a command: a variable, a key, a method's result, text with
values.

## Usage

```
$name.key          A key of a variable
$name.method()     A method's result
$"…{name}…"        Text with values (string)
$[ … ]             An expression block (commands and expressions)
```

### Details

- `.` after a variable reads a key: `$name.txt` is the key `txt` of `name`. Text right after a variable is
  written inside a string: `$"{name}.txt"`.
- `.` with `( )` calls a method: `$random.int(1, 6)` ([fn](../statements/fn.md)).
- Keys and methods have separate names: a key `len` and a method `len()` can both exist.
- Text with values: [string](../types/string.md).

## Examples

```
echo $user.name            # Ada: the key name of user
echo $"{file}.txt"         # report.txt
echo $random.int(1, 6)     # 4
```

## Notes

- `echo $file.txt` reads the key `txt` of `file`. For a file name, write `$"{file}.txt"`.

## Not decided

- The risk the owner sees in `.` reading a key and `.name()` calling a method, to think about later. One
  seen in chat: `echo $file.txt`, meant as a file name.
- The drafts' other forms: `${ }`, `$( )`, `$..` spreading, `$!( )`, and modifiers after `:`
  ([drafts](../../drafts/subjects.md#expansions)).

## Change history

- **2026-12-06:** `.` after a variable reads a key; `.` with `( )` calls a method.
- **Earlier drafts:** `${var}`, `$(cmd)`, `$[calc]`, `$"…{var}…"`, `$..` spreading a list, and modifiers
  after `:` such as `${var:len}` ([drafts](../../drafts/subjects.md#expansions)).

## Rejected ideas

| Idea | Why not |
|---|---|
| Text right after a variable joins it, so `$name.txt` is `name` then `.txt` | `.` reads a key instead: the trade-off is worth the gains (the owner) |
