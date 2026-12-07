# Reading a script and finding mistakes across shells and languages

How shells and languages read a script: what a line can be, whether the whole file is read before any of it
runs, and which mistakes are found before running.

Marked *(tested)*: run on Windows with cmd.exe, Windows PowerShell 5.1, bash 5.3 from Git for Windows,
Tcl 8.6, Python 3.15, Perl 5.42, Node 26 and Rust 1.98. fish, Nushell, Elvish and YSH: from their
documentation and source code. The rest is from each language's documentation.

## Syntax

Each sets a variable to a computed value, calls a function for its effect, and tests a value.

```
Batch       set /a total=price * qty
            call :backup world
            if %total% gtr 100 (echo big)

bash        total=$(( price * qty ))
            backup world
            if (( total > 100 )); then echo big; fi

fish        set total (math "$price * $qty")
            backup world
            if test $total -gt 100; echo big; end

Tcl         set total [expr {$price * $qty}]
            backup world
            if {$total > 100} { puts big }

PowerShell  $total = $price * $qty
            backup world
            if ($total -gt 100) { "big" }

Nushell     let total = $price * $qty
            backup world
            if $total > 100 { print big }

Elvish      var total = (* $price $qty)
            backup world
            if (> $total 100) { echo big }

YSH         var total = price * qty
            backup world
            if (total > 100) { echo big }

Python      total = price * qty
            backup("world")
            if total > 100: print("big")

Perl        my $total = $price * $qty;
            backup("world");
            print "big\n" if $total > 100;

Lua         local total = price * qty
            backup("world")
            if total > 100 then print("big") end

JavaScript  const total = price * qty
            backup("world")
            if (total > 100) console.log("big")

Rust        let total = price * qty;
            backup("world");
            if total > 100 { println!("big"); }
```

## What a line is

| | A line is | Computing |
|---|---|---|
| Batch | a command; `set` and `if` are commands | `set /a`, a command |
| bash | a command, or `name=value` | `$(( … ))` |
| fish | a command; `set` is a command | `math`, a command |
| Tcl | a command; `set`, `if` and `proc` are commands | `expr`, a command |
| PowerShell | a command or an expression | in any expression |
| Nushell | a command or an expression | in any expression |
| Elvish | a command; `var` and `if` are special commands | commands: `+`, `*`, `>` |
| YSH | a command; an expression after `var`, `setvar`, `call` or `=`, or inside `( … )` | in an expression |
| Python, Perl, Lua, JavaScript, Rust | a statement or an expression | in any expression |

## When the file is read

| | Read before running | A syntax error on the last line | A syntax error in code that never runs | A line added to the file while it runs | Check only, without running |
|---|---|---|---|---|---|
| Batch | one line, or one `( … )` block, at a time | the lines above it run *(tested)* | never found, under a label never reached *(tested)* | runs *(tested)* | no form |
| bash | one command at a time; a function, `if … fi` or loop whole | the lines above it run *(tested)* | found when that command is reached *(tested)* | runs *(tested)* | `bash -n` |
| fish | the whole file | nothing runs | found before running | does not run | `fish -n` |
| Tcl | the whole file into memory, then one command at a time | the lines above it run *(tested)* | never found: a `proc` body is text until called *(tested)* | does not run *(tested)* | no form |
| PowerShell | the whole file | nothing runs *(tested)* | found before running *(tested)* | does not run *(tested)* | no flag; `[Parser]::ParseFile` from a script |
| Nushell | the whole file | nothing runs | found before running | does not run | `nu-check` |
| Elvish | the whole file | nothing runs | found before running | does not run | `elvish -compileonly` |
| YSH | one command at a time, as bash | the lines above it run | found when that command is reached | not stated | `ysh -n` |
| Python | the whole file | nothing runs *(tested)* | found before running | does not run *(tested)* | `python -m py_compile` |
| Perl | the whole file | nothing runs *(tested)* | found before running | does not run *(tested)* | `perl -c` |
| Lua | the whole file | nothing runs | found before running | does not run | `luac -p` |
| JavaScript | the whole file | nothing runs *(tested)* | found before running | does not run *(tested)* | `node --check` |
| Rust | compiled before running | not compiled | not compiled | — | `cargo check` |

## Found before running

Each mistake is in a branch that never runs, so only a check before running can find it.

| | A misspelt variable | A misspelt command or function | Wrong arguments to a built-in | Wrong arguments to the script's own function | A wrong type |
|---|---|---|---|---|---|
| Batch | no *(tested)* | no *(tested)* | no | no | no types |
| bash | no *(tested)* | no *(tested)* | no *(tested)* | no | no types |
| fish | no | no | no: a built-in reads its options as it runs | no | no types |
| Tcl | no *(tested)* | no *(tested)* | no *(tested)* | no | no types |
| PowerShell | no, even under `Set-StrictMode` *(tested)* | no *(tested)* | no *(tested)* | no | as it runs |
| Nushell | yes | no: an unknown name runs as a program | yes: flags, count and types | yes | yes, where known when parsed |
| Elvish | yes | no: an unknown name runs as a program; yes under `pragma unknown-command = disallow` | as it runs | as it runs | no types |
| YSH | not stated | no: an unknown name runs as a program | not stated | not stated | as it runs |
| Python | no *(tested)* | no *(tested)* | no *(tested)* | no | no: type hints are not checked |
| Perl | yes, under `use strict` *(tested)* | no *(tested)* | some: `length(1, 2)` *(tested)* | no | no types |
| Lua | no: an unknown name is a global | no | no | no | no types |
| JavaScript | no *(tested)* | no *(tested)* | no | no | no types |
| Rust | yes | yes | yes *(tested)* | yes | yes |

## Beyond syntax and features

Behaviour, cost and notes. Not needed to compare the syntax and the features.

### What reading the whole file costs *(tested)*

A file of 10,000 lines: 1,000 functions of an `if`, a `for` loop and text, each followed by two settings.
Each time is an average of 5 to 10 runs on the same Windows machine.

| | Start-up | Reading 10,000 lines | Measured with |
|---|---|---|---|
| bash | 35 ms | 9 ms | `bash -c :` against `bash -n` |
| Perl | 30 ms | 22 ms | `perl -e 0` against `perl -c` |
| Node | 59 ms | 8 ms; function bodies only checked | `node -e 0` against `node --check` |
| Python | 54 ms | 55 ms, to bytecode | `python -c pass`; `compile()` inside Python |
| PowerShell 5.1 | 190 ms | 39 ms | `powershell -NoProfile -Command 0`; `Parser::ParseFile` inside PowerShell |

A script of 500 lines takes at most 3 ms to read whole in any of them.

### Passes

A language that reads the whole file goes over it several times, each pass once:

- Python: text, then tokens, a syntax tree, a table of which names are local, and bytecode.
- Nushell: a command defined with `def` can be called above its definition, so the `def`s are collected
  before the full parse, which checks each call against the command's signature.
- JavaScript (V8): a quick pass checks a function body's syntax; the body is read in full on its first call.
- Tcl: a braced body (`proc`, `if`, `expr {…}`) is compiled to bytecode the first time it runs, and kept.

### Read again each time it runs

A command that reads its own text as it runs reads it every time the line runs, and finds a mistake in it
only then: fish `math "$a +"`, bash `$(( 1 + ))` *(tested)*, Batch `set /a x=1+` *(tested)*, Tcl
`expr "$a + 1"` (unbraced). In a loop of 10,000 rounds, the text is read 10,000 times.

### Notes

- bash and Batch run lines added to the file while it runs *(tested)*: editing a running script changes what
  it does.
- bash, Batch, Tcl and YSH stop at a syntax error after the lines above it have run *(tested in bash, Batch
  and Tcl)*: the work is left half done.
- bash goes on to the next line after the error in `$(( 1 + ))` *(tested)*.
- Batch replaces `%var%` when it reads the line or the whole `( … )` block, so inside a block a variable set
  in that block reads its old value, unless written `!var!` with delayed expansion.
- `perl -c` runs `BEGIN` blocks and `use` lines: checking a file runs part of it.
- Checkers apart from the language find more before running: ShellCheck (bash), PSScriptAnalyzer
  (PowerShell), pyflakes and mypy (Python), luacheck (Lua), ESLint and TypeScript (JavaScript).
