# Multi-Line Strings

**Source:** the owner's string page (2026-07-05), its examples of multi-line strings.

## Basic Usage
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

## Escape Sequences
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

## Leading/Trailing/Blank Lines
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

## Indentation Level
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
