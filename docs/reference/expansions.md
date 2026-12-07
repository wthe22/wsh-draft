# Expansions across languages

How shells put values into a command's words (a variable, a command's output, arithmetic, file names from a
pattern, a list as several arguments), and how programming languages put values into a string. Sending
output into a command: [pipes](pipes.md); into a file: [redirection](redirection.md).

Marked *(tested)*: run on Windows with cmd.exe, Windows PowerShell 5.1, bash 5.3 from Git for Windows,
Python 3.15, Perl and Node. The rest is from each language's documentation.

## Shells: values into a command

| | Variable | Command's output | Arithmetic |
|---|---|---|---|
| Batch (cmd.exe) | `%x%`; `!x!` after `setlocal EnableDelayedExpansion` | no form: `for /f "delims=" %%l in ('cmd') do set out=%%l` *(tested)* | no form: `set /a z=7/2` sets 3 *(tested)* |
| bash, zsh | `$x`, `${x}` | `$(cmd)`, `` `cmd` ``; bash 5.3 also `${ cmd; }`, run in the script itself *(tested)* | `$(( 7 / 2 ))` gives 3 *(tested)* |
| fish | `$x` | `(cmd)`, `$(cmd)` | no form: `math 7 / 2` |
| PowerShell | `$x`, `${x}` | `(cmd)` as an argument; `$(cmd)` also inside a string *(tested)* | `(7 / 2)` gives 3.5 |
| Nushell | `$x` | `(cmd)` | `(7 / 2)` gives 3.5 |
| YSH | `$x`, `${x}` | `$(cmd)` as text; `@(cmd)` as one argument per line | `$[1 + 2]`, which takes any expression |
| Elvish | `$x` | `(cmd)`: one value per line | no form: `+` is a command, `(+ 1 2)` its value |
| xonsh | `$X` for environment variables; a Python value with `@(x)` | `$(cmd)` as text; `!(cmd)` as an object with `.out` and `.rtn`; `@$(cmd)` split on whitespace into arguments | Python: `@(7 / 2)` |

Environment variables: Batch, bash, zsh, fish and YSH read them as variables; PowerShell `$env:PATH`,
Nushell `$env.PATH`, Elvish `$E:PATH`, xonsh `$PATH`.

### Text with values

| | Form | What may go inside | A name followed by text | No values |
|---|---|---|---|---|
| Batch | `"%x% and !y!"`: `%` and `!` expand in quotes and out | variables | `%x%s` | `%%` gives `%` in a script *(tested)* |
| bash, zsh | `"$x $(cmd) $((n + 1))"` | variables, commands, arithmetic | `${x}s` | `'…'` |
| fish | `"$x $(cmd)"`; `(cmd)` is not expanded in quotes | variables, commands | `{$x}s`, `"$x"s` | `'…'` |
| PowerShell | `"$x $(expr)"`; here-string `@"…"@` | a name; anything inside `$( )` | `${x}s` | `'…'`, `@'…'@` |
| Nushell | `$"($x) (expr)"`; `$'($x)'` has no escapes | anything inside `( )` | `$"($x)s"` | `"…"`, `'…'`, `` `…` ``, `r#'…'#` |
| YSH | `"$x $(cmd) $[expr]"`; `"""…"""` over several lines | variables, commands, expressions | `${x}s` | `'…'`, `'''…'''`, `u'…'`, `b'…'` |
| Elvish | no form: a value and text written side by side make one word, `$x's'` | | `$x's'` | every string |
| xonsh | Python f-strings `f"{x}"`; `pf"$HOME/{name}"` gives a path | any Python expression | `f"{x}s"` | `"…"` |

### Text after a variable

What `$file.txt` gives when `file` is `report`, and how an index or key is written.

| | `$file.txt` | An index or key |
|---|---|---|
| Batch | `%file%.txt` gives `report.txt` | no lists or maps |
| bash | `report.txt` *(tested)* | `${arr[0]}`; `$arr[0]` gives `one[0]` *(tested)* |
| fish | `report.txt`: `.` ends a name | `$x[1]`, from 1; `$x[-1]`, `$x[2..3]` |
| PowerShell, in a command | the property `txt` of `$file`, here nothing *(tested)* | `$arr[0]`, `$o.name` *(tested)* |
| PowerShell, in a string | `"$file.txt"` gives `report.txt`; `"$o.name"` gives the object's text then `.name` *(tested)* | `"$($arr[0])"`, `"$($o.name)"`; `"$arr[0]"` gives `one two[0]` *(tested)* |
| Nushell | the field `txt` of `$file` (a cell path) | `$x.0`, `$x.name`, `$x.name?` (nothing when missing) |
| YSH | `report.txt` | `$[x[0]]`, `$[d.name]` |
| Elvish | `report.txt`: `.` is not allowed in a name | `$x[0]`, `$m[key]`, `$x[-1]` |
| Perl | `"$file.txt"` gives `report.txt` *(tested)* | `"$x[0]"` an item of `@x`; `"$h{k}"` a value of `%h`; `"@x"` the items joined by spaces *(tested)* |
| PHP | `"$file.txt"` gives `report.txt` | `"$a[0]"`, `"$o->p"`, `"{$o->m()}"` |
| Raku | `"$file.txt"` gives `report.txt`; `"$file.txt()"` calls the method `txt` | `"@x[0]"`, `"%h<k>"`, `"@x[]"` all items |
| Kotlin | `"$file.txt"` gives `report.txt` | `"${x[0]}"`, `"${o.name}"` |

### Words

| | Braces | Tilde | Globs | A value split into words |
|---|---|---|---|---|
| Batch | no form | no form: `%USERPROFILE%` | each program reads its own; `for %%f in (*.txt)` expands *(tested)* | yes: the value becomes part of the line before the line is read |
| bash | `{a,b}`, `{1..5}`, `{01..10..3}` *(tested)* | `~`, `~user` | `*`, `?`, `[ ]`; `**` with `shopt -s globstar`; `@( )`, `!( )` with `shopt -s extglob` | yes, on `$IFS`, then each piece is globbed *(tested)* |
| zsh | `{a,b}`, `{1..5}` | `~`, `~user`; `=cmd` gives the program's path | `*`, `?`, `[ ]`, `**`; qualifiers `*(.)` files, `*(/)` directories | no; `setopt shwordsplit` turns it on |
| fish | `{a,b}`; no ranges | `~`, `~user` | `*`, `**`; `?` unless the `qmark-noglob` feature flag is on | no; `(cmd)` is split on newlines |
| PowerShell | no form | in paths given to its own commands; a program gets `~` *(tested)* | its own commands read `*`, `?`, `[ ]` in paths; a program gets the text *(tested)* | no *(tested)* |
| Nushell | no form; `str expand` turns `{a,b}` into a list | `~`, `~/` | `*`, `**`, `?`, `[ ]`, for file commands (`ls`, `cp`, `rm`) and programs | no |
| YSH | `{a,b}` | `~` | `*`, `?`, `[ ]` written in the script; never in a value | no |
| Elvish | `{a b}`: items split by spaces | `~` | `*`, `**`, `?`; modifiers `*[type:dir]`, `*[nomatch-ok]` | no |
| xonsh | not checked | `~` | `*.txt`; `` g`*.txt` ``; a regex `` `.*\.txt` `` | no |

| | A list into several arguments | Process substitution | A variable named by a variable |
|---|---|---|---|
| Batch | `%*`, the script's arguments | no form | `call echo %%%name%%%` *(tested)*, `!%name%!` |
| bash | `"${arr[@]}"`, `"$@"` | `<(cmd)`, `>(cmd)` *(tested)* | `${!name}` *(tested)*; `declare -n` |
| zsh | `$arr`, `"${arr[@]}"` | `<(cmd)`, `>(cmd)`; `=(cmd)` a temporary file | `${(P)name}` |
| fish | `$list`: every list gives one argument per item | `(cmd \| psub)`, a temporary file | `$$name` |
| PowerShell | `@arr`, `@hash` (splatting) *(tested)*; an array given to a program gives one argument per item | no form | `(Get-Variable $name).Value` |
| Nushell | `...$list`, also to a program | no form | no form |
| YSH | `@arr`, `@[expr]`, `@(cmd)` | `<(cmd)`, `>(cmd)` | not checked |
| Elvish | `$@list` | no form | not checked |
| xonsh | `@(list)` | not checked | `${'PA' + 'TH'}` for an environment variable |

### Changing a value as it expands

Batch, bash and zsh change a value inside the expansion. Examples on `s=archive.tar.gz` *(tested in Batch and
bash)*.

| | Batch | bash | zsh |
|---|---|---|---|
| Default when not set | no form | `${x:-d}`; `${x:=d}` also sets it; `${x:?msg}` stops; `${x:+alt}` when set | as bash |
| Length | no form | `${#s}`: 14 | as bash |
| Part | `%s:~1,3%`: `rch`; `%s:~-2%`: `gz` | `${s:1:3}`: `rch` | as bash; `$s[2,4]` |
| Replace | `%s:a=A%`: every `a`; `%s:*.=%`: removes through the first `.` | `${s/a/A}` the first, `${s//a/A}` every | as bash |
| Remove a start or end | through `%s:*.=%` only | `${s#*.}`: `tar.gz`; `${s##*.}`: `gz`; `${s%.*}`: `archive.tar`; `${s%%.*}`: `archive` | as bash |
| Upper case | no form | `${s^^}`, `${s@U}` | `${(U)s}`, `${s:u}` |
| Quoted for reuse | no form | `${s@Q}`: `'archive.tar.gz'` | `${(q)s}` |
| Path parts | `%~dpnx1`, `%%~nxf`: only script arguments and `for` variables *(tested)* | through Remove: `${f##*/}` name, `${f%.*}` without extension | `${f:t}` name, `${f:h}` folder, `${f:r}` without extension, `${f:e}` extension |

The other shells call a command or a method instead:

| | Default | Length | Replace | Upper case | File name |
|---|---|---|---|---|---|
| fish | `set -q x; or set x d` | `string length $s` | `string replace a A $s` | `string upper $s` | `path basename $f`, `path extension $f` |
| PowerShell | `$x ?? 'd'` (PowerShell 7) | `$s.Length` | `$s.Replace('a', 'A')`, `$s -replace 'a', 'A'` | `$s.ToUpper()` | `Split-Path $f -Leaf`, `[IO.Path]::GetExtension($f)` |
| Nushell | `$x \| default 'd'` | `$s \| str length` | `$s \| str replace a A` | `$s \| str upcase` | `$f \| path basename`, `($f \| path parse).extension` |

## Languages: values into a string

| | Form | What may go inside | Format | A literal `{` or `$` | No values |
|---|---|---|---|---|---|
| Python | `f"{x}"`; `t"{x}"` (3.14) gives a template object, not text | any expression | `{x:.2f}`, `{x:>{w}}`, `{x!r}`, `{x=}` *(tested)* | `{{` *(tested)* | `"…"`, `'…'` |
| JavaScript | `` `${x}` ``; tagged `` tag`…${x}…` `` hands the parts to a function *(tested)* | any expression | no form: call a function | `` \${ `` | `"…"`, `'…'` |
| Ruby | `"#{x}"`; heredoc `<<~EOS` | any expression | no form: `format("%.2f", x)` | `\#{` | `'…'` |
| Perl | `"$x @a $a[0] $h{k}"` | variables and items; `@{[ expr ]}` for any expression *(tested)* | no form: `sprintf` | `\$`, `\@` | `'…'` |
| PHP | `"$x {$a['k']} {$o->m()}"` | variables, items, properties, method calls | no form: `sprintf` | `\$` | `'…'` |
| Kotlin | `"$x ${expr}"` | any expression | no form: `"%.2f".format(x)` | `\$`; Kotlin 2.2: `$$"…"` makes `$$x` a value and `$` text | none: every string takes values |
| Swift | `"\(x)"` | any expression | no form built in: `String(format: "%.2f", x)`; a type can add forms such as `"\(x, digits: 2)"` | `\\(` | raw `#"…"#`, where `\#(x)` is still a value |
| C# | `$"{x}"`; raw `$"""…"""` | any expression | `{x,8:F2}`: width and format | `{{`; `$$"""…{{x}}…"""` makes one `{` text | `"…"` |
| Rust | `format!("{x}")`, `println!("{x}")` | a name only; `format!("{}", expr)` for anything else | `{x:>8.3}`, `{x:?}` | `{{` | every string outside these macros |
| Go | no form | | `fmt.Sprintf("%s %.2f", s, f)` | `%%` | every string |
| Lua | no form | | `string.format("%s %.2f", s, f)` | `%%` | every string |
| Java | no form: string templates were previewed in Java 21 and 22, then removed | | `String.format("%.2f", x)`, `"%.2f".formatted(x)` | `%%` | every string |
| Raku | `"$x {expr} $x.m()"` | any expression inside `{ }` | no form: `$x.fmt('%.2f')` | `\$`, `\{` | `'…'` |
| Tcl | `"$x [cmd]"` | commands inside `[ ]`; `[expr {…}]` for arithmetic | no form: `format` | `\$`, `\[` | `{…}` |

### Library functions

Expansion a language does not have in its syntax, done by a function.

| | Environment variables in text | `~` | Globs |
|---|---|---|---|
| Python | `os.path.expandvars("$H/${H}")`; on Windows also `%H%` *(tested)* | `os.path.expanduser("~/x")` | `glob.glob("**/*.txt", recursive=True)`, `Path.glob` |
| Go | `os.ExpandEnv("$H/${H}")` | no function: `os.UserHomeDir()` | `filepath.Glob("*.txt")`, no `**` |
| Ruby | no function | `File.expand_path("~/x")` | `Dir.glob("**/*.txt")` |
| Node | no function | no function: `os.homedir()` | `fs.globSync("**/*.txt")` (Node 22 and later) |
| .NET (C#, PowerShell) | `Environment.ExpandEnvironmentVariables("%H%")`; PowerShell's own forms: `$ExecutionContext.InvokeCommand.ExpandString('$file!')` *(tested)* | no function: `Environment.GetFolderPath(…)` | `Directory.GetFiles(dir, "*.txt")` |

Rust's standard library has none of these; the `glob` and `shellexpand` crates add them.

## Beyond syntax and features

- **Order in bash.** Braces first; then tilde, variables, arithmetic, command and process substitution, left
  to right; then word splitting; then globs; then quotes are removed. So `n=3; echo {1..$n}` prints
  `{1..3}`, not a range *(tested)*. zsh expands `$n` before braces, so there it is a range.
- **Word splitting in bash.** An unquoted value is split on spaces and each piece globbed:
  `f="my file.txt"` gives two arguments, `my` and `file.txt`; `p='*.txt'` gives the matching files; an empty
  value gives no argument at all *(tested)*. `"$f"` keeps one argument. zsh, fish, PowerShell, Nushell, YSH
  and Elvish never split a value.
- **A value is not read again as code.** `x='$(echo hi)'; echo $x` prints `$(echo hi)` *(tested)*. Batch's
  `call` reads a line twice, which is how `call echo %%%name%%%` reaches a variable named by a variable
  *(tested)*.
- **Batch expands `%x%` when the line or block is read.**
  - In a `( … )` block, `%x%` holds the value from before the block: `set x=new` then `echo %x%` in the same
    block prints the old value; `!x!` with delayed expansion prints `new` *(tested)*.
  - With delayed expansion on, `!` in text is lost: `echo Hello!` prints `Hello` *(tested)*.
  - The value becomes part of the line before it is read, so its special characters act:
    `set "p=C:\Program Files (x86)\x"` then `if 1==1 ( echo %p% )` stops the script with
    `\x was unexpected at this time.` *(tested)*.
  - A variable that is not set gives nothing in a script and stays as written at the prompt: `echo
    [%nosuchvar%]` prints `[]` in a script and `[%nosuchvar%]` at the prompt *(tested)*.
- **What command output loses.** bash removes every newline at the end: `$(printf 'a\n\n\n')` gives `a`
  *(tested)*. fish splits `(cmd)` on newlines; `"$(cmd)"` stays one argument. Elvish removes the last
  newline and gives one value per line. PowerShell gives a string for one line of a program's output and an
  array of lines for more *(tested)*.
- **Where the command runs.** bash runs `$(cmd)` in a copy of the shell, so `r=$(q=2; echo $q)` leaves `q`
  unchanged *(tested)*. bash 5.3's `${ cmd; }` runs in the shell itself: `z=${ y=2; echo out; }` sets `y`
  *(tested)*; `${| cmd; }` gives what `cmd` puts in `REPLY` *(tested)*.
- **A glob that matches nothing.** bash passes the pattern as written: `printf '[%s]' *.nomatch` prints
  `[*.nomatch]` *(tested)*; `shopt -s nullglob` gives nothing, `shopt -s failglob` an error. zsh and Elvish
  stop with an error. fish does not run the command, except `set`, `for`, `count` and `path`, which get
  nothing. YSH gives nothing. Nushell's file commands fail; a program gets the pattern.
- **Globs on Windows.** cmd.exe and PowerShell pass `*.txt` to a program as written *(tested)*; each program
  expands it or not. bash on Windows expands it before starting the program.
- **PowerShell reads only a name in a string.** `"$o.name"` gives the object's text then `.name`;
  `"$arr[0]"` gives `one two[0]`, as an array in a string is its items joined by spaces *(tested)*. In a
  command, `$file.txt` reads a property *(tested)*.
- **Perl reads `@` in a string.** `"user@example.com"` prints `user.com` *(tested)*; under `use strict` it
  does not compile *(tested)*.
- **fish lists join text.** `a$list` gives one argument per item, and an empty list removes the whole word.
- **Python's `expandvars`** leaves a variable that is not set as written: `$NOPE` stays `$NOPE` *(tested)*.
