# String

The string literals, escape sequences, multi-line dedent, methods, operations and interpolation. From the
owner's string page (2026-07-05).

## Usage

````
Hello World         Unquoted string: no escaping
"Hello World"       Double quoted string: supports escape sequences
`Hello World`       Backquoted string: what you see is what you get

"""                 Triple doublequote string: multi-line, escape sequences, dedent
  text
"""

```                 Triple backquote string: multi-line, literal, dedent
  text
```

$"Hello, {name}"    String interpolation
````

Escape sequences, in `"…"` and `"""…"""` only:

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

Methods:

```
# Length of the string
.len() -> int

# Case conversion
.to_uppercase() -> str
.to_lowercase() -> str

# Trim string (repeatedly remove)
.trim(chars: list|str = ' ') -> str
.trim_start(chars: list|str = ' ') -> str
.trim_end(chars: list|str = ' ') -> str

# Strip string (remove once)
.remove_prefix(str) -> str
.remove_suffix(str) -> str

# Replaces all occurrences of a string with another string
.replace(str, str) -> str
.replace_first(str, str) -> str
.replace_last(str, str) -> str

# Splits the string into parts
.split(chars: list|str = ' ') -> list[str]
.split_first(n: int = 1, chars: list|str = ' ') -> list[str]
.split_last(n: int = 1, chars: list|str = ' ') -> list[str]

# Check string (true/false)
.contains(str) -> bool
.starts_with(str) -> bool
.ends_with(str) -> bool

# Find the index of a substring
.find(str) -> list[int]
.find_first(str) -> int
.find_last(str) -> int
```

Operations: `+` joins, `*` repeats, `[ ]` takes characters by index.

### Details

- Unquoted strings do not support escaping special characters.
- Backquoted strings do not support escape sequences. To write a backquote in one, double it.
- Multi-line strings:
  - Just type the text and indent it. No trailing newline is added.
  - The first non-empty line marks the base indentation level; the rest are dedented by it: the string is
    `shift+tab`-ed until the first line is unindented. The position of the opening quotes doesn't matter.
  - The closing quotes are indented less than the text, otherwise they are not a closing quote.
  - Blank lines at the start, in the middle and at the end are kept.
  - A single backslash on the first line marks the base indentation level. It is the only special rule of
    triple backquoted strings.
  - A line indented less than the base level is an error.
  - In `"""…"""`, escape sequences work, and a backslash at the end of a line joins the next line to it. In
    triple backquotes neither works.
- In `$"…"`, `{name}` puts in a value, and `{{` writes a `{` *(inferred)*. A value takes a format after `:`:
  `{"Name":L;W 12}`.

## Examples

Single-line strings:

```
Hello World                                         # Hello World
"Hello World"                                       # Hello World
`Hello World`                                       # Hello World

"\"How to write double quotes?\", he asked."        # "How to write double quotes?", he asked.
`error: ``return`` is a reserved keyword`           # error: `return` is a reserved keyword
"Escape Sequences \U0001F44B"                       # Escape Sequences 👋
```

Multi-line strings, dedented by the first line:

````
# Position of opening quote doesn't matter.
    """
  fn main() {
      println!("Hello, world!");
  }
"""

# Equivalent to above, but with triple backquotes
    ```
  fn main() {
      println!("Hello, world!");
  }
```
````

Both give:

```
fn main() {
    println!("Hello, world!");
}
```

Escape sequences and joined lines, in triple double quotes:

```
"""
  Hello escape sequences \U0001F44B
  
  Use backslash to \
  represent a very long line \
  like this!
"""
```

Gives:

```
Hello escape sequences 👋

Use backslash to represent a very long line like this!
```

In triple backquotes, the same text stays as written:

```
Hello escape sequences \U0001F44B

Use backslash to \
represent a very long line \
like this!
```

Blank lines are kept, at the start, in the middle and at the end, in both kinds:

```
"""

    1 blank line at the beginning.


    2 blank lines in the middle.
    3 blank lines at the end.



"""
```

Gives:

```

1 blank line at the beginning.


2 blank lines in the middle.
3 blank lines at the end.



```

A backslash on the first line marks the base indentation level, in both kinds:

```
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
```

Gives:

```
  ####
##   ##
    ##
   ##
  ##
  ##

  ##
```

Methods:

```
"abc".len()                                    # 3
"aBc".to_uppercase()                           # "ABC"
"aBc".to_lowercase()                           # "abc"
"----Hello----".trim()                         # "Hello"
"----Hello----".trim_start()                   # "Hello----"
"----Hello----".trim_end()                     # "----Hello"
"report-alex.xlsx".remove_prefix("report-")    # "alex.xlsx"
"report-alex.xlsx".remove_suffix(".xlsx")      # "report-alex"
"2026-06-27".split("-")                        # ["2026", "06", "27"]
"2026-06-27".split_first("-")                  # ["2026", "06-27"]
"2026-06-27".split_last("-")                   # ["2026-06", "27"]
```

Operations:

```
"A" + "B"          # "AB"
"A" * 3            # "AAA"
"abc"[0]           # "a"
"abc"[-1]          # "c"
"abc"[1, -1]       # "bc"
```

Interpolation:

```
$"Hello, {name}"                         # Hello, Ada

$"""
Hello, {name}
Hello, {{name}}
"""                                      # Hello, Ada
                                         # Hello, {name}   (inferred)

$"{"Name":L;W 12} | {"Age":R;W 3}"
```

## Notes

- `"$name"` prints `$name`: in `"…"` a `$` is just a `$`. Only `$"…"` puts in values.
- No trailing newline is added to a multi-line string.
- A line indented less than the first line is an error:

  ```
      """
    fn main() {
        println!("Hello, world!");
  }
  """
  # Error: indentation of the following row is less than the first row
  ```

- A method always takes `( )`: `"abc".len()` ([fn](../statements/fn.md)).

## Not decided

- The trim examples call `.trim()`, `.trim_start()` and `.trim_end()` with no argument, so with the default
  `' '`, and remove `-`: the default and the examples disagree.
- The owner's page writes `"abc"[1, -1] -> "bc"` twice, as if one were meant otherwise.
- What the format after `:` holds: `L` and `R` seem to align, `W 12` to set the width *(inferred)*.
- Single-quoted strings: the owner's lexer reads `'…'` as written; the string page has none
  ([drafts](../../drafts/subjects.md#string)).

## Change history

- **2026-07-05:** the owner's string page: the literals, escape sequences, multi-line dedent, methods,
  operations and interpolation.
- **Earlier drafts:** single-quoted strings; multi-line indentation set by the opening quotes (`wsh spec.md`);
  slices as `s[1..-1]`; formats such as `{contrast_ratio:.3f}` ([drafts](../../drafts/subjects.md#string)).

## Design principles

- **Backquotes: what you see is what you get.** Their one special rule is the backslash on the first line of
  a multi-line string.
