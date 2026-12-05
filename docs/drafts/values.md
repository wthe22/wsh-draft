# Values in the drafts

Data types, literals, strings, lists and maps, and how a word gets its type. Where drafts disagree, the
newest comes first and [conflicts](conflicts.md) has the details.

## Who decides a word's type

- **In wsh, the command decides** (the owner's account of the original design, given on 2026-12-05; no
  draft writes it down): the parser keeps a plain word as written and passes it on; the command it goes to
  knows what it needs and converts it.
- **In wconf, the look decides**: an unquoted value is typed by how it looks; a quoted value is always a
  string ([formats](formats.md#wconf)). A configuration has no command, so its reader decides by the look.
- **`set` decides by the look**, since it receives a value with no declared type: `set num = 1` stores a
  number, `set str = "hello"` a string, `set date = 2026-06-29` a date ([set](../spec/statements/set.md)).
  `set` also takes the type as an option ([below](#set)).

The AI-written code types every word in the tokenizer instead: [engine](engine.md#where-the-ai-code-leaves-the-design).

## Types

| Draft | Types |
|---|---|
| `wsh-spec.sh` | string, list, mapping, int, float, bool, none |
| wconf schema | str, int, float, bool, date, time, datetime, none, list, mapping, `any`, an enum `{…}`, unions `int \| none` |
| v2 code | string, integer (64-bit), float (64-bit), bool, list, map with string or integer keys |

## Literals

From `dtypes.ini`, `testing.ini` and the [integer page](../spec/types/int.md):

| Type | Written | Notes |
|---|---|---|
| int | `90`, `999_999_999`, `0x1F`, `0o17`, `0b1010`, `-5` | `_` separates digits; leading zeros are ignored, `010` is 10 |
| float | `0.03928`, `999_999_999.99` | |
| bool | `true`, `false` | |
| date | `2000-02-29` | |
| time | `14:48:00` | |
| datetime | `2022-04-12_14:48:00+07:00` | `_` between date and time, then the offset |
| none | `none` | An empty value (`son :`) is also written: [conflicts](conflicts.md#empty-and-none) |
| string | anything else | |

## Strings

From the [string page](../spec/types/string/README.md), the newest.

| Kind | Written | Escapes |
|---|---|---|
| unquoted | `Hello World` | none |
| double-quoted | `"Hello World"` | `\b \t \n \f \r \e \" \\ \xHH \uHHHH \UHHHHHHHH` |
| backquoted | `` `C:\Program Files` `` | none; a backquote is written twice |
| triple double-quoted | `"""` on its own lines | as double-quoted, and `\` at a line's end joins it with the next |
| triple backquoted | ```` ``` ```` on its own lines | none |
| interpolated | `$"Hello, {name}"`, `$"""…"""` | `{{` for a literal `{`; a format after `:` |

**Multi-line strings:** the first non-empty line sets the base indentation and every line is dedented by it;
a line indented less is an error; the closing quotes sit at a lower indentation than the text; blank lines
at the start and end are kept; no newline is added at the end. A single `\` on the first line marks the base
indentation, so text may start deeper than it.

**Methods:** `.len()`, `.to_uppercase()`, `.to_lowercase()`, `.trim(chars)`, `.trim_start`, `.trim_end`
(remove repeatedly), `.remove_prefix(str)`, `.remove_suffix(str)` (remove once), `.replace`,
`.replace_first`, `.replace_last`, `.split(chars)`, `.split_first`, `.split_last`, `.contains`,
`.starts_with`, `.ends_with`, `.find` (every index), `.find_first`, `.find_last`. Whitespace is Unicode's
`White_Space`.

**Operations:** `"A" + "B"` joins, `"A" * 3` repeats, `"abc"[0]` and `"abc"[-1]` index, `"abc"[1, -1]` slices.

## Lists and mappings

From wconf and the samples:

- **List:** `[pen, eraser, other]` or `[pen eraser other]`: items split by spaces, or by a comma with spaces
  around it; a comma inside an item is escaped. A list may span lines and end with a comma.
- **Mapping:** `{x: 0, y: 0, z: 0}` or `{x:33 y:256 z:9}`: spaces around keys and values are trimmed, so a key
  may hold spaces (`{soy sauce: 30}`). It may span lines and end with a comma.
- **Keys** are strings or integers (`set colors = { 0: [0, 0, 0], A: [0, 255, 0] }`); a schema may require
  integer keys.
- **Nesting** in the samples: `set server = { vanilla: { name: Vanilla, patterns: [server.jar] } }`.

## set

`set <options> var op value` (`wsh-spec.sh`):

- **Operators:** `= += -= *= /= %= ^=`. `+=` adds to a number and appends to a list:
  `set data."24 Sep".items += { … }`.
- **Type options:** `--int --str --float --datetime --date --time --bool --mapping --list --optional`, and
  `--const` (`argparse-v1.sh`).
- **What it names:** a path into a value (`set java.min_memory = 1024`, `set data."24 Sep".items`), a name
  built from text (`set $"luminance.{c}" = …`), or the variable another one names (`set ${color} /= 255`
  changes `r` when `color` holds `r`).
- **`unset var`** removes a variable.

## Schemas

A wconf schema states the type of each value, so data read in is known to fit
([formats](formats.md#schemas)). `packing.sh` writes one inside a script (`set schema."{date}/items/*" = {
type: map, content: … }`), with entries like `paid: int | none` and `variant/{name}/price: int`.
