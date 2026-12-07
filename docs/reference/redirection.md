# Redirection across languages

How shells and programming languages send a command's output (stdout and stderr) to a file, to the other
stream, to a pipe, or nowhere. Input redirection (`<`, here-documents) is not covered.

Marked *(tested)*: run on Windows with cmd.exe and Windows PowerShell 5.1. The rest is from each language's
documentation.

## Shells

| | Batch (cmd.exe) | bash (zsh) | fish | PowerShell | Nushell |
|---|---|---|---|---|---|
| stdout to a file | `> f` | `> f` | `> f` | `> f` | `o> f`, or `\| save f` |
| append | `>> f` | `>> f` | `>> f` | `>> f` | `o>> f`, or `\| save -a f` |
| stderr to a file | `2> f` | `2> f` | `2> f` | `2> f` | `e> f` |
| both to one file | `> f 2>&1` | `&> f` | `&> f` | `*> f` | `o+e> f` |
| stderr goes where stdout goes | `2>&1` | `2>&1` | `2>&1` | `2>&1` | no form |
| stdout to stderr | `>&2` | `>&2` | `>&2` | not allowed *(tested)* | `print -e` |
| pipe stderr with stdout | `2>&1 \|` | `\|&` | `&\|` | `2>&1 \|` | `o+e>\|` |
| pipe stderr alone | | | `2>\|` | | `e>\|` |
| discard | `> nul` | `> /dev/null` | `> /dev/null` | `> $null` | `\| ignore` |
| refuse to overwrite | no form | `set -o noclobber`, then `>\|` forces (zsh: `>!` too) | `>? f` | `Out-File -NoClobber` | `save` overwrites only with `-f` |
| a block | `( … ) > f` | `{ …; } > f`; the rest of the script: `exec > f` | `begin; …; end > f` | `& { … } > f` | not checked |

- **Nushell** also takes long names: `out>`, `err>`, `out+err>`, and `e+o>` in place of `o+e>`. There is no
  pipe form for stdout alone (`o>|` is a parse error): stdout is what `|` carries.
- **xonsh** takes bash's numbers and also words: `o> f` / `out> f`, `e> f` / `err> f`, `a> f` / `all> f`
  (both), `e>o` / `err>out` (same as `2>&1`), `o>e` / `out>err` (same as `1>&2`).
- **YSH** takes bash's forms, and `fopen >f { … }` for a block.

## Libraries

| | Python | Ruby | Go | Rust | Bun Shell |
|---|---|---|---|---|---|
| stdout to a file | `run(cmd, stdout=f)` | `system(*cmd, out: "f")` | `cmd.Stdout = f` | `.stdout(file)` | `` $`cmd > ${Bun.file("f")}` `` |
| both to one | `stderr=STDOUT` | `err: [:child, :out]` | `cmd.Stderr = cmd.Stdout`, or `CombinedOutput()` | one file `try_clone()`d, or `std::io::pipe()` (Rust 1.87) | `&>` |
| discard | `stdout=DEVNULL` | `out: File::NULL` | leave it `nil` | `Stdio::null()` | `.quiet()` stops printing; still captured |
| capture both apart | `capture_output=True` → `.stdout`, `.stderr`, `.returncode` | `Open3.capture3` → `out, err, status` | a `bytes.Buffer` each | `.output()` → `.stdout`, `.stderr`, `.status` | the result → `.stdout`, `.stderr`, `.exitCode` |
| when nothing is set | shown | shown | **discarded** (the null device) | `status()` shows, `output()` captures | shown and captured |
| print to stderr | `print(…, file=sys.stderr)` | `warn` | `fmt.Fprintln(os.Stderr, …)` | `eprintln!` | `console.error` |

- **Python** `contextlib.redirect_stdout(f)` redirects a block, but only Python's own output, not a program's.
- **Go** takes any `io.Writer` as a target; `io.MultiWriter` writes to several at once.
- **Bun Shell** writes bash-style redirections inside the template, and a target can be a JavaScript value:
  `Bun.file(…)`, a `Buffer`, a typed array or an `ArrayBuffer`. A failed command throws unless `.nothrow()`.

## Where they differ

- **Numbers or words.** Batch, bash, fish and PowerShell name a stream by number. PowerShell has six: 1
  success, 2 error, 3 warning, 4 verbose, 5 debug, 6 information, and `*` for all. Nushell and xonsh use words
  (`o`, `e`, `o+e`; `out`, `err`, `all`).
- **Order.** In Batch and bash, redirections apply left to right: `> f 2>&1` puts both streams in `f`;
  `2>&1 > f` sends stderr to the screen and stdout to `f` *(tested in cmd)*. The joined forms (`&>`, `*>`,
  `o+e>`, `a>`) have no order to get wrong.
- **A digit next to `>`** is read as a stream number. In Batch, `echo 5>f` redirects handle 5, so it prints
  `ECHO is off.` and `f` is empty; `echo hi > f` writes `hi ` with a trailing space *(both tested)*. Batch
  scripts therefore often put the redirection in front: `>&2 echo …`, `>f echo hi`. bash's `echo 2>f` takes the
  2 the same way.
- **Where a redirection may stand.** Batch and bash accept it anywhere in the command, in front too *(tested in
  cmd)*. PowerShell accepts it only after the command name: in `> f echo hi`, `>` is read as a command name
  *(tested)*. Nushell writes it after the command.
- **What the file gets:**
  - Windows PowerShell 5.1's `>` writes UTF-16LE with a BOM *(tested: bytes `FF FE 68 00 69 00` for `hi`)*.
    PowerShell 7 writes UTF-8 without a BOM.
  - PowerShell 7.4 and later keep a program's stdout bytes when redirected to a file or another program.
    Earlier versions, and stderr merged with `2>&1`, decode the output to text and write it again, which breaks
    binary data.
  - PowerShell writes objects formatted as on screen, so a table is cut at the console width
    (`$PSDefaultParameterValues['Out-File:Width'] = 2000` widens it).
  - Nushell's `save` converts structured data by the file's extension (`{a: 1} | save foo.json` writes JSON);
    `--raw` writes it as is.
  - The other shells and the libraries write a program's bytes unchanged.
- **Overwriting.** `>` replaces a file silently in every shell; each has an opt-in to refuse (the table). Only
  Nushell's `save` refuses by default. In the libraries the script opens the file itself and picks the mode:
  create only if new (Python `open(f, "x")`, Rust `OpenOptions::create_new`, Go `os.O_EXCL`) or append.
- **Capturing stderr in a variable:**
  - bash: by swapping, which loses stdout (`err=$(cmd 2>&1 >/dev/null)`), or through a temp file; both
    streams apart only through a temp file.
  - Batch: a temp file.
  - PowerShell: `-ErrorVariable e` for cmdlets; for a program, `2>&1`, then sorting the error records out.
  - Nushell: `complete` gives `{stdout, stderr, exit_code}`.
  - xonsh: `!(cmd)` gives an object with `.out`, `.err`, `.returncode`.
  - The libraries: the "capture both apart" row.
- **PowerShell's limits.** Streams merge only into stream 1 (`n>&1`). `1>&2` and `<` are parse errors:
  "reserved for future use" *(tested)*. To write to stderr: `[Console]::Error.WriteLine(…)`; `Write-Error`
  writes an error record to stream 2. In 5.1, `2>&1` on a program wraps each stderr line in an error record,
  which stops the script under `$ErrorActionPreference = 'Stop'`.
- **To a file and the screen at once.** `cmd | tee f` with the `tee` program, in bash and fish; `Tee-Object` in PowerShell; `tee` in
  Nushell; none in Batch. zsh writes to every target given: `cmd > a > b` fills both files, and
  `cmd > f | less` writes the file and pipes.
