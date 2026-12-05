
## Match
Syntax:
```
match (value) {
    pattern1 => {
        ...
    },
    pattern2 => {
        ...
    },
    _ => {
        ...
    },
}
```

Example:
```
match $(input -m "1 + 1 = ?") {
    2 => echo Correct,
    11 => {
        echo ...
    },
    _ => {
        echo Wrong
        continue
    },
}
```
