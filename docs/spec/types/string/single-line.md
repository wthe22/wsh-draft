# Single Line Strings

**Source:** the owner's string page (2026-07-05), its examples of single line strings.

There are three types of strings:
- Unquoted strings
- Double quoted strings
- Backquoted strings

## Basic Usage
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

## Escaping Special Characters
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

## Escape Sequences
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
