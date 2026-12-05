# String

The string literals, escape sequences, multi-line dedent, methods, operations and interpolation.

## Spec

**Source:** the owner's string page (2026-07-05).

### Overview

Single line strings:
- Double quote strings `(")` (supports escape sequences)
- Backquote strings ```(`)``` (used like literal strings)

Multi-line strings:
- Triple doublequote strings `(""")` (supports escape sequences, dedent)
- Triple backquote strings ````(```)```` (literal string, dedent)

Double quoted strings:
Standard double quoted strings (supports escape sequences)

Backquoted strings:
Almost like literal string.
What you see is what you get.
But if you absolutely must use backquotes,
there is a way... (just double it)


Backslash escape sequences:
```
\b         - backspace       (U+0008)
\t         - tab             (U+0009)
\n         - linefeed        (U+000A)
\f         - form feed       (U+000C)
\r         - carriage return (U+000D)
\e         - escape          (U+001B)
\"         - quote           (U+0022)
\\         - backslash       (U+005C)
\xHH       - unicode         (U+00HH)
\uHHHH     - unicode         (U+HHHH)
\UHHHHHHHH - unicode         (U+HHHHHHHH)
```

### Examples

#### Single Line Strings
There are three types of strings:
- Unquoted strings
- Double quoted strings
- Backquoted strings

##### Basic Usage
Code:
```
Hello World
"Hello World"
`Hello World`
```
Output:
```
Hello World
```

##### Escaping Special Characters
Using double quotes at a double quoted string:
```
"\"How to write double quotes?\", he asked."
```

Output:
```
"How to write double quotes?", he asked.
```


Using backquotes at a backquoted string:
```
`error: ``return`` is a reserved keyword`
```

Output:
```
error: `return` is a reserved keyword
```

Unquoted strings do not support escaping special characters.

##### Escape Sequences
Backquote strings does not support escape sequences.

Code:
```
"Only Double Quoted Strings Supports\nEscape Sequences \U0001F44B"
```

Output:
```
Only Double Quoted Strings Supports
Escape Sequences 👋
```


#### Multi-Line Strings
##### Basic Usage
Just type your text and add indentation to it. No trailing new line is added.
The first non-empty line marks the base indentation level.
The rest will be dedented based on it.

Code:
````
# Position of opening quote doesn't matter.
    """
  fn main() {
      println!("Hello, world!");
  }
"""
# Less indent the closing triple quote,
# otherwise it isn't considered a closing quote. 

# Equivalent to above, but with triple backquotes
    ```
  fn main() {
      println!("Hello, world!");
  }
```
````

Output:
```
fn main() {
    println!("Hello, world!");
}
```
The string is `shift+tab`-ed until the first line is unindented.

##### Escape Sequences
Escape sequences can be used in triple double quotes too.
Also, escape sequences won't work in triple backquotes.

Code:
```
"""
  Hello escape sequences \U0001F44B
  
  Use backslash to \
  represent a very long line \
  like this!
"""
```

Output:
```
Hello escape sequences 👋

Use backslash to represent a very long line like this!
```

If attempted at a triple backquoted string, output:
```
Hello escape sequences \U0001F44B

Use backslash to \
represent a very long line \
like this!
```

##### Leading/Trailing/Blank Lines
Both triple double quotes and triple backquotes allow leading/trailing blank lines.

Code:
```
"""

    1 blank line at the beginning.


    2 blank lines in the middle.
    3 blank lines at the end.



"""
```

Output:
```

1 blank line at the beginning.


2 blank lines in the middle.
3 blank lines at the end.



```

##### Indentation Level
Both allow use of a single backslash at the first line to mark the base indentation level.
This is the only special rule for triple backquoted strings, otherwise it will be impossible
to freely mark the base indentation level in a triple backquoted string.

Code:
````
# With triple double quotes
"""
  \
    ####
  ##   ##
      ##
     ##
    ##
    ##

    ##
"""

# With triple backquotes
```
  \
    ####
  ##   ##
      ##
     ##
    ##
    ##

    ##
```
````

Output:
```
  ####
##   ##
    ##
   ##
  ##
  ##

  ##
```

Any subsequent lines must be indented at or more than the base level.
Less than this level is considered an error.

Invalid Code:
```
    """
  fn main() {
      println!("Hello, world!");
}
"""
# Error: indentation of the following row is less than the first row
```

### String Methods
```
# Length of the string
.len() -> int
"abc".len() -> 3

# Case conversion
.to_uppercase() -> str
.to_lowercase() -> str
"aBc".to_uppercase() -> "ABC"
"aBc".to_lowercase() -> "abc"

# Trim string (repeatedly remove)
.trim(chars: list|str = ' ') -> str
.trim_start(chars: list|str = ' ') -> str
.trim_end(chars: list|str = ' ') -> str
"----Hello----".trim() -> "Hello"
"----Hello----".trim_start() -> "Hello----"
"----Hello----".trim_end() -> "----Hello"


# Strip string (remove once)
.remove_prefix(str) -> str
.remove_suffix(str) -> str
"report-alex.xlsx".remove_prefix("report-") -> "alex.xlsx"
"report-alex.xlsx".remove_suffix(".xlsx") -> "report-alex"

# Replaces all occurrences of a string with another string
.replace(str, str) -> str
.replace_first(str, str) -> str
.replace_last(str, str) -> str

# Splits the string into parts
.split(chars: list|str = ' ') -> list[str]
.split_first(chars: list|str = ' ') -> list[str]
.split_last(chars: list|str = ' ') -> list[str]
"2026-06-27".split("-") -> ["2026", "06", "27"]
"2026-06-27".split_first("-") -> ["2026", "06-27"]
"2026-06-27".split_last("-") -> ["2026-06", "27"]

# Check string (true/false)
.contains(str) -> bool
.starts_with(str) -> bool
.ends_with(str) -> bool

# Find the index of a substring
.find(str) -> list[int]
.find_first(str) -> int
.find_last(str) -> int
```

### String Operations
```
"A" + "B" -> "AB"
"A" * 3 -> "AAA"

"abc"[0] -> "a"
"abc"[-1] -> "c"

"abc"[1, -1] -> "bc"
"abc"[1, -1] -> "bc"

```

### String Interpolation
```
$"Hello, {name}"

$"""
Hello, {name}
Hello, {{name}}
"""

$"{"Name":L;W 12} | {"Age":R;W 3}"
```

## Notes

> **Not decided:** the trim examples call `.trim()`, `.trim_start()` and `.trim_end()` with no argument,
> so with the default `' '`, and remove `-`. The default and the examples disagree.

> **Not decided:** the owner's page writes `"abc"[1, -1] -> "bc"` twice, as in String Operations.

## Discussion

### In the earlier drafts

**Which kinds of string:** the owner's note in `src_v2/dtypes/string.rs` lists unquoted, single-quoted,
double-quoted and backquoted strings, and multi-line ones.

**The drafts disagree:**

- **Single quotes:** the owner's lexer reads `'…'` as text exactly as written; `str.ini` names single quotes
  beside double quotes; the note in `string.rs` lists single-quoted strings. The string page has none:
  unquoted, double-quoted and backquoted only.
- **Multi-line strings:** the string page (2026-07): the first non-empty line sets the indentation; blank
  lines at the start and end are kept. `wsh spec.md` (2026-06): the indentation of the opening quotes sets
  it; the newline after the opening quotes and the one at the end are trimmed.
- **Slices:** `"abc"[1, -1]` (the string page, written twice, as if one were meant otherwise); `s[1..-1]`
  (`wsh spec.md`); `${var:~1,-1}` (`wsh-spec.sh`, [expansions](../core/expansions.md)).
- **`.find`** gives every index (the string page) or one (`wsh spec.md`).

**In `dtypes.ini`**, a value that is no other type is a string.

**Whitespace** is Unicode's `White_Space` property (`wsh spec.md`).

**The owner's lexer:** `"…"` with `\` escapes, and `'…'` read as text exactly as written. Inside `$"…"`:
text parts and `{…}` variables; `{{` is a literal `{`.

**Interpolation:** `$"…{var}…"` holds variables; calculations and commands are not allowed (`wsh-spec.sh`;
`blocks.sh`: "Command substitution in fstring is unsupported"). A value takes a format after `:`:
`{contrast_ratio:.3f}` (`ccratio.sh`).
