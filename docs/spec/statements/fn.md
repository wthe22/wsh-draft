# Functions

Defining and calling a function, and what it gives back.

## Spec

**Source:** the owner's functions page (2026-07-05).

```
fn function_name([args] ...) [-> data_type] {
    command_here
    ...
}
```

**Source:** the owner, 2026-12-05.

`fn` is a statement: it can be used in computations.

**Source:** the owner, 2026-12-06.

- A function is never called without `$`.
- A method always takes `( )`, even with no arguments: `$random.int(1, 6)`, `"abc".len()`.

## Notes

> **Interpretation:** `[ ]` marks a part that may be left out, and `...` a part that may repeat: a function
> may have no arguments or several, and `-> data_type` may be left out.

> **Not decided:** how an argument is written, and how two arguments are separated.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| A function called without `$`: as a command (`double_it_until 1 100`) or as `factorial(5)` | rejected | 2026-12-06 | The owner's feeling that it might cause a lot of problems |
| A method called without `( )` | rejected | 2026-12-06 | A method is an expression (the owner) |

### In the earlier drafts

**Defining:** `fn name { … }`, with options after the name (`fn main --local`, not explained); names may
hold dots, grouping functions (`fn config.default`, `fn doc.help`).

**Arguments:** read as `${args.1}`, `${args.2}`, … in the samples, where the spec page names them in the
definition, with a return type. `ccratio.sh` starts at `${args.0}`, the others at `${args.1}`, as if `args.0`
were the function's name. Declaring them with the argument parser: [argparse](../commands/argparse.md).

**Calling:** `call calc_luminance ${colors.{c}}` in most samples; by name alone in others
(`double_it_until 1 100` in `blocks.sh`, `reddit-post "Question" anon -M 26 "Am I wrong?"` in
`argparse-v1.sh`).

**What `return` gives** — the drafts disagree:

- a status: `return 0`; `return 2` and `return 3` for different failures in `mcsm.sh`;
- a value: `return ${year}`, `return 1` from `factorial`;
- while `$( … )` captures what a function prints: `set f5 = $(factorial 5)`; `calc_luminance` prints its
  result, then returns 0.
