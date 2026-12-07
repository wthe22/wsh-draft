# Pipes across languages

How shells and programming languages send one command's output into the next command's input (`a | b`), and
how languages pass a value along a chain of functions (`x |> f`). Piping stderr, and sending output to a
file: [redirection](redirection.md).

Marked *(tested)*: run on Windows with cmd.exe, Windows PowerShell 5.1 and bash 5.3 from Git for Windows. The
rest is from each language's documentation.

## Shells

Every shell here writes a pipe `a | b`.

| | What goes through | Each line in a loop |
|---|---|---|
| Batch (cmd.exe) | bytes | `for /f "delims=" %%l in ('a') do …`, which starts the loop only after `a` has ended *(tested)* |
| bash, zsh | bytes | `a \| while IFS= read -r l; do …; done` |
| fish | bytes | `a \| while read -l l; …; end` |
| PowerShell | .NET objects between its own commands; lines of text from a program | `a \| ForEach-Object { $_ }` |
| Nushell | values (tables, records, lists) between its own commands; text and bytes to and from a program | `a \| lines \| each {\|l\| … }` |
| YSH | bytes | `a \| for line in (io.stdin) { … }` |
| Elvish | values and bytes, side by side in one pipe | `a \| from-lines \| each {\|l\| … }` |
| xonsh | bytes | `for l in !(a): …` |

| | The last stage can set the script's variables | Status of the pipeline | Each stage's status | Fail when any stage fails |
|---|---|---|---|---|
| Batch | no: `echo hello\| set /p v=` leaves `v` empty *(tested)* | the last stage's *(tested)* | no form | no form |
| bash | no: `echo x \| read v` leaves `v` empty *(tested)*; with `shopt -s lastpipe` the last stage runs in the script while job control is off, as in a script *(tested)* | the last stage's: `false \| true` succeeds *(tested)* | `${PIPESTATUS[@]}`: `1 0` *(tested)* | `set -o pipefail`: the status of the rightmost failing stage *(tested)* |
| zsh | yes: the last stage runs in the shell itself | the last stage's | `$pipestatus` | `setopt pipefail` |
| fish | yes | the last stage's | `$pipestatus` | no form |
| PowerShell | yes: `"x" \| ForEach-Object { $v = $_ }` sets `$v` *(tested)* | `$?` is false when any program in it fails; `$LASTEXITCODE` holds the last program's code *(tested)* | no form | PowerShell 7.4 and later: `$PSNativeCommandUseErrorActionPreference = $true` makes a program's non-zero exit an error, which `$ErrorActionPreference = 'Stop'` turns into a stop |
| Nushell | no: a closure cannot change an outer `mut`; `each` returns new values instead | fails when any program in it fails (pipefail), by default in Nushell 0.111 and later | not checked | by default |
| YSH | yes: the last stage runs in the shell itself | `pipefail` is on | `_pipeline_status` | by default (`errexit` and `pipefail`) |
| Elvish | yes: every stage runs in the one process | no exit status: a failing stage raises an exception | not checked | by default; `try { … } catch e { … }` handles it |

## Libraries

| | Python | Ruby | Go | Rust | Bun Shell |
|---|---|---|---|---|---|
| `a \| b` | `p1 = Popen(a, stdout=PIPE)`, `p2 = Popen(b, stdin=p1.stdout)`, then `p1.stdout.close()` | `Open3.pipeline(a, b)` | `b.Stdin, _ = a.StdoutPipe()`, then start both and wait for both | `Command::new(b).stdin(Stdio::from(child_a.stdout.take().unwrap()))` | `` await $`a \| b` `` |
| status | `wait()` on each process | a list of statuses, one per stage | `Wait()` on each command returns its error | `wait()` on each child | not checked |
| a value into a program | `run(b, input=s)` | `Open3.capture2(b, stdin_data: s)` | `cmd.Stdin = strings.NewReader(s)` | write to `child.stdin` | `` $`b < ${Buffer.from(s)}` `` |
| through the system shell | `run("a \| b", shell=True)` | `system("a \| b")` | `exec.Command("sh", "-c", "a \| b")` | `Command::new("sh").args(["-c", "a \| b"])` | no shell: Bun reads the pipe itself, the same on Windows |

- **zx** pipes with `` await $`a`.pipe($`b`) ``; a `` $`a | b` `` string is run by bash.
- **Python** closes `p1.stdout` in the script so that `a` learns when `b` has stopped reading.

## Value pipes

Languages that pass a value to a function in a chain, without a process.

| | Form | Where the value goes |
|---|---|---|
| F#, OCaml | `x \|> f a` | the last argument: `f a x` |
| Elixir | `x \|> f(a)` | the first argument: `f(x, a)` |
| R 4.1 and later | `x \|> f(a)`; from R 4.2, `x \|> f(a, y = _)` | the first argument; `_` puts it in a named argument instead |
| Julia | `x \|> f` | the only argument: `f(x)` |
| Hack | `x \|> f(a, $$)` | where `$$` stands |
| JavaScript (a proposal at stage 2) | `x \|> f(a, %)` | where `%` stands; the token is not final |
| PowerShell | `x \| f` | the parameter that takes pipeline input (`ValueFromPipeline`), one object at a time |
| Nushell | `x \| f` | `$in` inside `f` |
| Method chains: Python, Ruby, Rust, JavaScript, C# | `x.f(a).g()` | the object the method is called on |

## Where they differ

- **What goes through.**
  - In Batch, bash, zsh, fish, YSH and xonsh a pipe carries bytes, and the receiving program decides what
    they mean. YSH sends structured data as JSON: `json write (x) | …` and `… | json read (&x)`.
  - PowerShell sends objects between its own commands. To a program it writes the objects as they would
    show on screen, so `Get-Process | findstr Handles` matches the table's header line *(tested)*.
  - Nushell sends values between its own commands and text to a program.
  - Elvish's pipes carry both: `put` writes values, `echo` writes bytes; `from-lines` turns lines of bytes
    into values and `to-lines` turns values back into lines.
- **Running at the same time.** Every stage starts at once, and data flows while they run; a stage waits
  when its pipe is empty or full. A pipe holds little (64 KiB on Linux), so a script that reads a program's
  stdout to the end before its stderr can wait forever when the program fills stderr first. Python's
  `communicate()` reads both together. PowerShell passes objects one at a time, and `Select-Object -First 1`
  stops the commands before it: `1..100000000 | Select-Object -First 1` returns at once *(tested)*.
- **When the reader stops early.**
  - On Linux and macOS, a program that writes to a pipe nobody reads any more is killed by SIGPIPE, and bash
    reports 141. `yes | head -n 1` under `set -o pipefail` gives 141, so the pipeline fails though nothing
    went wrong *(tested)*.
  - Windows has no such signal: the write fails with an error, and the program decides what to do. Python
    prints `BrokenPipeError` and exits with 120 *(tested)*.
- **Batch runs a builtin in a pipe in a new cmd.exe.**
  - Each side that is a builtin or a parenthesized block runs as `cmd /S /D /c" … "`:
    `echo %%cmdcmdline%%| more` prints `C:\WINDOWS\system32\cmd.exe  /S /D /c" echo %cmdcmdline%"`
    *(tested)*. What that side sets is lost: `(set w=1) | more` leaves `w` empty *(tested)*.
  - That side is read twice, so special characters need escaping twice: `echo a^&b | more` prints `a` and
    runs `b` as a command; `echo a^^^&b | more` prints `a&b` *(tested)*.
  - A space before `|` is part of the text: `echo hi | …` sends `hi ` *(tested)*.
- **Text encoding on Windows.**
  - A pipe has no encoding; each program writes in its own. Often it is the console's code page (an OEM
    code page such as 437 or 850 by default); some write UTF-8 or UTF-16: `cmd /u /c echo hi` sends the bytes
    `68 00 69 00 20 00 0d 00 0a 00` *(tested)*.
  - PowerShell encodes the text it sends to a program with `$OutputEncoding`: US-ASCII by default in Windows
    PowerShell 5.1, so `é` arrives as `?` *(tested)*; UTF-8 in PowerShell 7. It decodes a program's output
    with `[Console]::OutputEncoding`.
  - Whether PowerShell passes bytes between two programs untouched: [redirection](redirection.md), under
    "What the file gets".
