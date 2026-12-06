# set

Setting a variable. How a variable is read and copied: [variables](../core/variables.md).

## Usage

```
set NAME = VALUE
```

### Details

- Creating a variable and changing one are written the same way ([variables](../core/variables.md)).
- A value is always copied: after `set him = $you`, changing `$him` leaves `$you` as it was
  ([variables](../core/variables.md)).

## Examples

```
set num = 1
set str = "hello"
set date = 2026-06-29

echo $str                # hello
```

## Not decided

- The owner's `set` page ends with an unfinished line, `set ` alone.
- The owner's prototype writes a calculation straight after `=` (`set n = $n * 2`) and a block as the value
  (`set result = { … }`) ([drafts](../../drafts/subjects.md#set)).
- The rest of the drafts' `set`: `+=` and the other operators, type options such as `--int` and `--const`,
  paths into a value (`set java.min_memory = 1024`), and `unset`.

## Change history

- **2026-07-05:** the owner's `set` page: `set num = 1`.
- **Earlier drafts:** `set <options> var op value`, with operators `= += -= *= /= %= ^=`, type options and
  `unset var` ([drafts](../../drafts/subjects.md#set)).
