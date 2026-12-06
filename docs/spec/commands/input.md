# input

## Usage

```
input [OPTIONS]

Read one line and return it, as typed, without the line ending.

Options:
  --default TEXT   Returned when nothing is entered, or when the time runs out
  -s, --hidden     Show nothing while typing
  -t MS            Time limit in milliseconds
  --keypress       Read a single key
  --help           Show this help

Exit status:
  0   Read
  1   Failed to read
  2   Invalid argument
```

### Details

- `input` returns a value; it never sets a variable.
- It displays nothing: no prompt. A prompt is written by `echo -n` first *(inferred)*.
- It strips nothing but the line ending (LF or CRLF *(inferred)*), and parses nothing: backslash escapes are
  kept as typed.
- It always moves to the next line, hidden input too.
- Entering nothing gives the `--default` value, or an empty string without it.
- `-t`: when the time runs out, `input` returns the default; an empty string without `--default`
  *(inferred)*.
- `--keypress` gives the character of a printable key (`y`, `Y`) and a name for any other key: `enter`,
  `escape`, `up`, `f1`, `ctrl+a`, `alt+x`. The key is shown unless `-s` is given: its character, and nothing
  for a named key. For now; to be re-evaluated later.
- `--keypress --default` without `-t` is an error found before running: a key is never nothing, so the
  default could never be used *(inferred)*.
- End of input stops the program, for now.

## Examples

```
echo -n "Name: "
set name = $(input)                          # Ada

echo -n "Password: "
set password = $(input -s)                   # nothing shows while typing

echo -n "Port [8080]: "
set port = $(input --default 8080)           # Enter alone gives 8080

echo -n "Continue? [Y/n] "
set key = $(input --keypress -t 5000 --default y)   # y after 5 seconds
```

## Notes

- `input` shows no prompt: write it with `echo -n` first.
- Backslashes are kept: `C:\Users` stays `C:\Users`, where bash's `read` without `-r` gives `C:Users`.
- `input` gives text: compare it with `"2"`, not `2` *(inferred)*.
- A terminal sends characters, not keys, so `--keypress` cannot see a modifier pressed alone, nor tell Ctrl+I
  from Tab *(inferred)*.

## Not decided

- What happens to text typed before the time runs out. The agent recommends dropping it.
- The full list of key names, and how Ctrl, Alt and Shift are written with a named key (`ctrl+up`).
- The exit statuses: above is the drafts' template.

## Change history

- **2026-12-06:** no prompt; the text as typed; `--default`, `-s`, `-t`, `--keypress`; always moves to the
  next line; end of input stops the program, for now; reading data goes to another command.
- **2026-12-05:** `input` returns a value; it never sets a variable.
- **Earlier drafts:** `read`, which set a variable in v1; `input -m "1 + 1 = ?"` on the owner's `match` page
  ([drafts](../../drafts/subjects.md#input)).

## Design principles

- **`input` only reads.** It shows nothing and parses nothing: `echo -n` shows the prompt, other code parses
  the text.
- **One line, as typed.** Only the line ending is taken off.

## Future ideas

- A command for reading data, until the end of input or line by line: `input` leaves it to another command
  (the owner).

## Rejected ideas

| Idea | Why not |
|---|---|
| `read variable`, setting a variable (v1) | `input` returns a value, as `match $(input)` uses it |
| `-m MESSAGE` shown before reading: the drafts' `input -m "1 + 1 = ?"`, the owner's Batch `:input_path -m` | `input` only deals with input; `echo -n` shows the prompt |
| Trimming spaces and reading backslashes, as bash's `read` | Parsing is not a concern of `input` |
| Entering nothing keeps the variable's old value, as Batch's `set /p` | Nothing gives an empty string; `--default` gives another value |
| End of input gives an empty string | A menu loop fed by a closed pipe would spin forever, as with Batch's `set /p` |
| `-h` for hidden (the owner's prototype) | `-s`, as in bash, zsh, fish and Nushell; most tools give `-h` to help |
| A `*` for each character typed while hidden, as PowerShell's `-MaskInput` | Show nothing: the length of a password does not show either |
| Staying on the line after hidden input, as bash's `read -s` | Better if `input` always moves to the next line |
| A timeout gives an empty string, or is an error | It returns the default, as Batch's `choice /t` requires one |
| `--read-all` and `--read` in `input`: reading data until the end of input | Significantly different, so another command: the end of input is its normal finish, and `-s` and `--default` mean nothing for it |
