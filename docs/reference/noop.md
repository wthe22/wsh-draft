# Doing nothing across languages

How shells and programming languages write a step that does nothing: a no-op command or statement, a body
left empty, an empty branch, a function that does nothing. Discarding a command's output:
[redirection](redirection.md).

Marked *(tested)*: run on Windows with cmd.exe, Windows PowerShell 5.1, bash 5.3 from Git for Windows,
Nushell 0.117, Python 3.15, Perl 5.42, Node 26 and Rust. The rest is from each language's documentation.

## Shells

| | Do nothing | Do nothing and fail | Empty body | Empty `case` branch |
|---|---|---|---|---|
| Batch (cmd.exe) | `rem`, which keeps the errorlevel; `(call )` sets it to 0 *(tested)* | `(call)` sets errorlevel 1 *(tested)* | no form: `if 1==1 ()` stops the script with `) was unexpected at this time.`; write `rem` inside *(tested)* | no `case` |
| bash | `:`, `true` *(tested)* | `false` *(tested)* | no form: `if true; then fi` and `f() { }` are syntax errors; write `:` inside *(tested)* | `*) ;;` *(tested)* |
| zsh | `:`, `true` | `false` | allowed: `f() {}` | `*) ;;` |
| fish | `true`; there is no `:` | `false` | allowed: `if true; end`, `function f; end` | `case '*'` with nothing after it |
| PowerShell | no command; a lone `;` is an empty statement *(tested)* | no form | allowed: `if ($x) {}`, `function f {}` *(tested)* | `switch ($x) { 1 {} }` *(tested)* |
| Nushell | no command; `null` as a statement *(tested)* | no form | allowed: `if true {}`, `def f [] {}` *(tested)* | `match $x { 1 => {}, _ => {} }` *(tested)* |
| Elvish | `nop`, which takes any arguments and options | `fail "msg"` raises an exception | allowed: `if $true { }`, `fn f { }` | no `case` |

YSH keeps `:`, `true` and `false`.

A do-nothing passed as a value: PowerShell `{}` *(tested)*; Nushell `{||}` *(tested)*; Elvish `$nop~` or
`{ }`; in bash and zsh the command name `:`, as in `trap : INT` *(tested in bash)*.

## Languages

| | Do-nothing statement | Empty body | Empty branch | A function that does nothing |
|---|---|---|---|---|
| Python | `pass`, `...` *(tested)* | not allowed: a body needs a statement *(tested)* | `case _: pass` *(tested)* | `lambda: None` *(tested)* |
| Ruby | `nil` | allowed: `def f; end`, `if x; end` | `when 1` with nothing after it | `-> {}` |
| Perl | `;`, `1;` *(tested)* | `{}`; braces are required: `if (1) print "x"` is a syntax error *(tested)* | no `switch` | `sub {}` |
| JavaScript | `;` *(tested)* | `{}` *(tested)* | `case 1: break;` | `() => {}` *(tested)* |
| C, C++ | `;`, `(void)0;` | `{}` | `case 1: break;` | C++ `[]{}` |
| Java | `;` | `{}` | `case 1: break;`, `case 1 -> {}` | `() -> {}` |
| C# | `;` | `{}` | `case 1: break;`: a branch cannot fall into the next | `() => {}` |
| Go | no form | `{}` | `case 1:` with nothing after it | `func() {}` |
| Rust | `()` *(tested)* | `{}` *(tested)* | `_ => {}`, `_ => ()` *(tested)* | `\|\| {}` *(tested)* |
| Swift | no form: a lone `;` is an error | `{}` | `default: break`: a `case` must hold a statement | `{}` |
| Kotlin | `Unit` | `{}` | `else -> {}` | `{}` |
| Lua | `;` (Lua 5.2 and later) | `if x then end`, `do end` | no `switch` | `function() end` |
| Ada | `null;` | not allowed: write `null;` | `when others => null;` | `procedure P is null;` (Ada 2005 and later) |
| PL/SQL | `NULL;` | not allowed: write `NULL;` | `ELSE NULL;` | no form |

Machine code has an instruction for it: `nop` on x86 (the byte `0x90`) and on ARM.

## Beyond syntax and features

- **`:` reads its arguments.** Arguments are expanded before `:` ignores them: `: ${x:=5}` sets `x`, and
  `: "$(cmd)"` runs `cmd` *(tested)*. `: > f` creates `f` or empties it *(tested)*. `: '…'` serves as a
  block comment only with single quotes.
- **`:` is a special builtin, `true` is not.** Under POSIX rules (`bash --posix`), `x=1 :` keeps `x` set
  after the command and `x=1 true` does not; a failed redirection on `:` (`: < /missing`) stops the script.
  Plain bash does neither *(tested)*.
- **`trap '' INT` and `trap : INT`.** The first ignores the signal, and programs the script starts ignore it
  too. The second runs a no-op on the signal, and programs the script starts get the default action.
- **Batch.**
  - `rem` keeps the errorlevel; `(call )` sets it to 0 and `(call)` to 1, so the space matters. `ver >nul`
    and `cd .` also set it to 0 *(tested)*.
  - `::` is a label used as a comment. Two `::` lines in a row inside a `( … )` block print
    `The system cannot find the drive specified.` *(tested)*; `rem` is safe there.
- **PowerShell's `$null` is output.** `$null` as a statement writes a null to the output:
  `@(& { $null }).Count` is 1 and `@(& {}).Count` is 0 *(tested)*. `true` and `:` are not commands on
  Windows *(tested)*; on Linux and macOS `true` runs the program.
- **Nushell's `{}`.** Alone, `{}` is an empty record; after `if`, `def` and `=>` it is an empty block, and
  a `match` branch written `=> {}` gives nothing *(tested)*.
- **An empty statement after `if`.** In JavaScript `if (n > 5); n = 99;` sets `n` to 99 whatever `n` was:
  the `;` is the body *(tested)*. C, C++, Java and C# read it the same way. C# warns (CS0642), GCC with
  `-Wempty-body` (part of `-Wextra`), Java with `-Xlint:empty`. Perl, Rust, Go and Swift require braces, so
  the mistake cannot be written.
- **An empty branch that falls through.** In JavaScript, C, C++ and Java, `case 1:` with nothing after it
  runs the next branch *(tested in JavaScript)*. Go never falls through, C# forbids it, Swift needs a
  statement in every `case`.
- **C before C23.** A label right before `}` (`default: }`) is an error; write `default: ;` or `break;`.
  C23 and C++23 allow it.
- **Python.** A docstring alone is a body *(tested)*. `...` is the `Ellipsis` value as a statement, common
  in stubs; `pass` is a keyword.
- **Perl warns on a useless constant, except 0 and 1.** Under `-w`, `2;` warns
  `Useless use of a constant (2) in void context` and `1;` does not *(tested)*.
- **Rust warns on a lone `;`** (`unnecessary trailing semicolon`) and not on `();` *(tested)*. A match
  branch must hold an expression: `1 =>,` is a syntax error *(tested)*.
- **Ada and PL/SQL forbid an empty body**, so doing nothing is always written out as `null;`.
