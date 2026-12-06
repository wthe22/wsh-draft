# Variables

How a variable is written and copied. Setting one: [set](../statements/set.md). Reading parts of one:
[expansions](expansions.md). Special variables: [env](../library/env.md).

## Usage

```
$name    The value of the variable name
```

### Details

- A variable is always read with `$`, in a condition too: `if !$name.contains("ball") { … }`.
- Creating a variable and changing one are written the same way. A misspelt name is caught by tools
  ([lsp](../../tooling/lsp.md)).
- A value is always copied, never shared: after `set him = $you`, changing `$him` leaves `$you` as it was.
  This holds for every value, an instance of a [struct](../types/struct.md) too.

## Examples

```
set count = 1
set count = 2                # changed, written the same way

set r2 = $random
echo $random.int(1, 6)       # 4
echo $r2.int(1, 6)           # 4: r2 is a copy, so it gives the same numbers
```

## Notes

- A misspelt `set` makes a new variable. The editor flags it; the language does not.

## Change history

- **2026-12-06:** a value is always copied, never shared; a variable is always read with `$`.
- **2026-12-05:** creating and changing a variable are not told apart; tools catch a misspelt name.
- **Earlier drafts:** `${name}` in commands, `{name}` in calculations and strings; the Excel sample and the
  string page write `$name` ([drafts](../../drafts/subjects.md#variables)).

## Design principles

- **No sharing traps.** Changing one variable never changes another.
- **What a tool can catch is left to tools,** not to extra syntax.

## Rejected ideas

| Idea | Why not |
|---|---|
| Creating a variable written apart from changing it (Rust's `let`), so a misspelt `set nn = $n * 2` is an error | Not a language design problem: tools catch it, as an LSP flags an unused variable (the owner) |
| A value shared between two names, as objects are in Python, JavaScript, Java and C# | A trap for all levels of experience (the owner) |
