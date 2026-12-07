# Reading a file line by line across languages

How shells and programming languages loop over the lines of a text file: the usual form, what each line
holds, and what happens when the file is missing or its text is bad. Writing files is not covered.

Tested on Windows: cmd.exe, Windows PowerShell 5.1, Python 3.15, Rust, and Git for Windows' bash, gawk and
Perl; bash, awk (mawk) and Perl also on Linux. Lua, Raku, Nushell, YSH, Go, PowerShell 7 and Python before
3.15: from their documentation and source.

## The usual form

```
Batch       for /f "usebackq delims=" %%L in ("file.txt") do echo %%L

bash        while IFS= read -r line || [[ -n $line ]]; do
                …
            done < file.txt

PowerShell  Get-Content file.txt | ForEach-Object { $_ }
            switch -File file.txt { default { $_ } }         # faster

Python      with open("file.txt", encoding="utf-8") as f:
                for line in f:
                    line = line.rstrip("\n")

Perl        open(my $fh, '<', 'file.txt') or die $!;
            while (my $line = <$fh>) { chomp $line; … }

awk         awk '{ print NR ": " $0 }' file.txt

Lua         for line in io.lines("file.txt") do … end

Raku        for 'file.txt'.IO.lines -> $line { … }

Nushell     open --raw file.txt | lines | each {|line| … }

YSH         cat file.txt | for line in (io.stdin) { … }
            while read --raw-line (&line) { … } < file.txt

Rust        for line in BufReader::new(File::open("file.txt")?).lines() {
                let line = line?;
            }

Go          f, err := os.Open("file.txt")
            if err != nil { return err }
            defer f.Close()
            s := bufio.NewScanner(f)
            for s.Scan() { line := s.Text() }
            if err := s.Err(); err != nil { return err }
```

## What a line holds

Bold: a line changed or lost without an error.

| | Line ending | CRLF (`\r\n`) | Last line with no newline | Empty lines | The rest of the line |
|---|---|---|---|---|---|
| Batch | removed | removed | given | **skipped** | **changed:** a line starting with `;` is skipped; without `delims=`, only its first word; `!` is lost under delayed expansion |
| bash | removed | **`\r` kept** | **dropped** without `\|\| [[ -n $line ]]` | given | kept with `IFS=` and `-r`; a plain `read` **trims spaces and drops `\`** |
| PowerShell | removed | removed; a lone CR also ends a line | given | given | kept |
| Python | kept as `\n` | becomes `\n`; so does a lone CR | given, without `\n` | given | kept |
| Perl | kept; `chomp` removes it | **`\r` kept** (Linux, Cygwin); Windows-native builds remove it | given | given | kept |
| awk | removed | **`\r` kept** on Linux; Git for Windows' gawk removes it | given | given | kept in `$0`, also split into fields `$1` … `$NF` |
| Lua | removed | **`\r` kept**, except on Windows | given | given | kept |
| Raku | removed | removed | given | given | kept |
| Nushell | removed | removed | given | given; `--skip-empty` drops them | kept |
| YSH | removed | not stated | not stated | not stated | kept |
| Rust | removed | removed; a lone CR does not end a line | given | given | kept |
| Go | removed | removed | given | given | kept; **a line over 64 KiB ends the loop** early |

## The file

| | Reads as it goes | Line number | Missing file | Encoding | Standard input |
|---|---|---|---|---|---|
| Batch | **no:** reads the whole file first | none | **a message; the script goes on, `errorlevel` 0** | bytes, shown in the console code page | `set /p var=` reads one line |
| bash | yes | a counter | **a message; the script goes on** (status 1) | bytes | `done` without `< file.txt` |
| PowerShell | yes in a pipeline and `switch -File`; `foreach ($l in Get-Content f)` reads all first | `$_.ReadCount` | **an error; the script goes on** unless `-ErrorAction Stop` | a BOM if there is one, else **the ANSI code page** (5.1) or UTF-8 (7) | `$input` |
| Python | yes | `enumerate(f, 1)` | stops (`FileNotFoundError`) | UTF-8 from 3.15; **the system's locale** before (cp1252 on many Windows machines). Bad bytes stop the loop (`UnicodeDecodeError`) | `sys.stdin` |
| Perl | yes | `$.` | **goes on** without `or die`; a warning under `-w` | bytes, unless opened with `<:encoding(UTF-8)` | `<STDIN>`, or `<>` |
| awk | yes | `NR`; `FNR` within each file | stops (gawk: exit status 2) | the locale's | no file named |
| Lua | yes | a counter | stops (an error) | bytes | `io.lines()` |
| Raku | yes | `.kv`, from 0 | stops | UTF-8 | `$*IN.lines` |
| Nushell | yes | `enumerate`, from 0 | stops | UTF-8; `--strict` makes bad bytes an error | piped input `\| lines` |
| YSH | yes | a counter | stops (`errexit` is on) | bytes | `io.stdin` |
| Rust | yes | `.enumerate()`, from 0 | the program must handle the error | UTF-8; bad bytes make that line an error | `std::io::stdin().lines()` |
| Go | yes | a counter | the program must handle the error | bytes | `bufio.NewScanner(os.Stdin)` |

## Notes by language

- **Batch.** `for /f` splits each line into words (`delims`, space and tab by default), keeps the first
  (`tokens=1`), and treats `;` as the start of a comment (`eol`). A line added to the file during the loop is
  not seen.
- **bash.**
  - `cat file.txt | while read …` runs the loop in a subshell, so a variable set inside is lost after it.
  - A command inside the loop that reads standard input (`ssh`, `ffmpeg`) eats the rest of the file. Reading
    from another descriptor avoids it: `while IFS= read -r -u 3 line; do …; done 3< file.txt`.
  - `mapfile -t lines < file.txt` reads every line into an array, the last one too.
  - `for line in $(cat file.txt)` loops over words, not lines, and expands file patterns.
- **PowerShell.**
  - `$lines = Get-Content f` gives a string, not an array, when the file has one line: `$lines[0]` is its first
    character. `@(Get-Content f)` is always an array.
  - `-Path` reads `[` `]` as a pattern, so `a[1].txt` is not found; `-LiteralPath` reads it as written.
  - `[System.IO.File]::ReadLines("f")` is fast, but a relative path is taken from the process's directory, not
    the one `Set-Location` set.
  - `-Raw` gives the whole file as one string; `-TotalCount N` the first lines, `-Tail N` the last; `-Wait`
    keeps reading as the file grows.
- **Python.**
  - The last line may have no `\n`, so `line[:-1]` cuts its last character; `line.rstrip("\n")` is safe.
  - With `encoding="utf-8"`, a BOM stays at the start of line 1 (`﻿`); `utf-8-sig` removes it.
  - `str.splitlines()` also splits on `\v`, `\f`, `\x1c` … `\x1e`, `\x85`, ` ` and ` `.
  - Text is decoded in blocks, so bad bytes can stop the loop before the good lines above them are given.
  - `fileinput.input()` loops over the lines of the files named on the command line, or standard input.
- **Perl.** `while (my $line = <$fh>)` tests for `defined`, so a last line `0` with no newline is not lost.
  `<>` reads the files named on the command line, or standard input; `perl -n` and `perl -p` wrap a one-line
  script in that loop.
- **awk.** No loop is written: each rule runs on every line. In gawk a missing file is fatal, and the files
  named after it are not read.
- **Lua.** `io.lines` closes the file when the loop ends, also on `break` or an error (5.4).
- **Raku.** `.lines` takes `"\n"` and `"\r\n"` as line endings and removes them (`chomp` is on by default;
  `:!chomp` keeps them).
- **Nushell.** Without `--raw`, `open` parses a file by its extension (`.json`, `.csv` …), so `lines` gets a
  table, not text.
- **Rust.** A BOM stays at the start of line 1. A line with bad bytes is an error; the lines before it are
  given. `std::fs::read_to_string(f)?.lines()` reads the whole file first.
- **Go.** `s.Buffer(buf, max)` raises the 64 KiB limit. Without the `s.Err()` check after the loop, a read cut
  short by a long line or an I/O error looks complete.

## Where they differ

- **Three shapes.**
  - A `for` loop over the file's lines: Batch, Python, Lua, Raku, Rust. Batch, Lua and Raku take the file
    name in the loop itself, the shortest form.
  - A pipeline: PowerShell, Nushell, awk. The lines flow into the next step.
  - A read call inside a `while`: bash, Perl, YSH's `read --raw-line`, Go's `s.Scan()`. bash's has the most
    traps.
- **A failure the script does not notice:**
  - Lines changed or lost: Batch (empty lines, `;`, `!`), bash (`read` without `IFS=` and `-r`, the last line,
    the `\r` left at the end).
  - A missing file: Batch, bash, PowerShell and Perl go on.
  - A loop cut short: Go without the `s.Err()` check.
  - An encoding that depends on the machine: Python before 3.15, Windows PowerShell 5.1. The same script reads
    the same file differently on another computer.
- **Defaults that need no extra code:** the line ending removed, LF and CRLF alike (PowerShell, Raku, Nushell,
  Rust, Go); reading as it goes; a missing file or bad text stops (Python, Lua, Raku, Rust); the line number
  with no counter (awk's `NR`, Perl's `$.`, PowerShell's `ReadCount`). Raku gets every column of both tables
  right without extra code; Nushell too, except bad bytes, an error only with `--strict`; Rust does, with
  more code.
