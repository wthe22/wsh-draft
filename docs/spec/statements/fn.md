# Functions

Defining and calling a function, and what it gives back.

## Usage

```
fn function_name([args] ...) [-> data_type] {
    command_here
    ...
}
```

### Details

- `[ ]` marks a part that may be left out, and `...` a part that may repeat: a function may have no arguments
  or several, and `-> data_type` may be left out *(inferred)*.
- A function is never called without `$`.
- A method always takes `( )`, even with no arguments: `$random.int(1, 6)`, `"abc".len()`.

## Examples

```
set n = "abc".len()              # 3
set roll = $random.int(1, 6)     # 4
```

## Notes

- `$x.len` reads the key `len`; `$x.len()` calls the method ([expansions](../core/expansions.md)).

## Not decided

- How an argument is written, and how two arguments are separated.
- How a call is written, with its `$`.
- What `return` gives: the drafts give a status in some places and a value in others
  ([drafts](../../drafts/subjects.md#fn)).

## Change history

- **2026-12-06:** a function is never called without `$`; a method always takes `( )`.
- **2026-07-05:** the owner's functions page: `fn function_name([args] ...) [-> data_type] { … }`.
- **Earlier drafts:** `fn name { … }`, arguments read as `${args.1}`; called as `call name …` or by name
  alone; `return` gives a status or a value ([drafts](../../drafts/subjects.md#fn)).

## Design principles

- **A call can be seen.** A function call has its `$`, a method call its `( )`.

## Rejected ideas

| Idea | Why not |
|---|---|
| A function called without `$`: as a command (`double_it_until 1 100`) or as `factorial(5)` | The owner's feeling that it might cause a lot of problems |
| A method called without `( )` | A method is an expression (the owner) |
