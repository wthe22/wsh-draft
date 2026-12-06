# set

Setting a variable. How a variable is read and copied: [variables](../core/variables.md).

## Usage

```
set NAME = VALUE
set NAME = $[ … ]     Compute the value
set [A, B] = PAIR     Set two names from a pair
set NAME += VALUE     Add to it
set NAME -= VALUE     Subtract from it
set NAME *= VALUE     Multiply it
set NAME /= VALUE     Divide it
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

set count = 0
set count += 1           # 1
set count *= 10          # 10
set count = $[$count * 2]       # 20
```

## Not decided

- The owner's `set` page ends with an unfinished line, `set ` alone.
- `%=` and `^=`: the meaning of `^` is not decided ([operators](../expression/operators.md)).
- What `+=` does to a list: the drafts append to it.
- A block as the value: the owner's prototype writes `set result = { … }`
  ([drafts](../../drafts/subjects.md#set)).
- The rest of the drafts' `set`: type options such as `--int` and `--const`, paths into a value
  (`set java.min_memory = 1024`), and `unset`.

## Change history

- **2026-12-06:** `+=`, `-=`, `*=` and `/=`; computing with `$[ … ]`; `set [key, value] = $pair`.
- **2026-07-05:** the owner's `set` page: `set num = 1`.
- **Earlier drafts:** `set <options> var op value`, with operators `= += -= *= /= %= ^=`, type options and
  `unset var` ([drafts](../../drafts/subjects.md#set)).

## Rejected ideas

| Idea | Why not |
|---|---|
| A calculation straight after `=`, as the owner's prototype `set n = $n * 2` | Better to use `$[ … ]` (the owner) |
