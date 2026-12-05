# String Methods and Operations

**Source:** the owner's string page (2026-07-05), its methods and operations.

## String Methods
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

> **Not decided:** the trim examples call `.trim()`, `.trim_start()` and `.trim_end()` with no argument,
> so with the default `' '`, and remove `-`. The default and the examples disagree.

## String Operations
```
"A" + "B" -> "AB"
"A" * 3 -> "AAA"

"abc"[0] -> "a"
"abc"[-1] -> "c"

"abc"[1, -1] -> "bc"
"abc"[1, -1] -> "bc"

```

> **Not decided:** the owner's page writes `"abc"[1, -1] -> "bc"` twice, as above.
