# input

Reading input from the user: `input`, and `read` in the older drafts.

## Spec

**Source:** the owner, 2026-12-05; what it reads and gives, 2026-12-06: the scratchpad prototype
(`sample-draft.sh`).

- `input` is a command: it is not allowed in computations ([commands](README.md#spec)).
- `input` returns a value; it never sets a variable.
- `input` only deals with input: it displays nothing.
- It never strips characters, except the line ending.
- The input is recorded as is: parsing is not a concern of `input`, so backslash escapes are never parsed.
- `input` always moves to the next line.
- `--default X`: entering nothing gives `X`. Without it, nothing gives an empty string.
- `-s | --hidden`: hidden, for passwords. Nothing is shown while typing.
- `-t N`: a time limit in milliseconds. When it runs out, `input` returns the default.
- `--keypress`: a single key. It gives the character of a printable key (`y`, `Y`), and a name for any other
  key: `enter`, `escape`, `up`, `f1`, `ctrl+a`, `alt+x`. The key is shown unless `-s` is given: the
  character, and nothing for a named key. For now; to be re-evaluated later.
- Reading data until the end of input is not `input`'s: it goes to another command.
- End of input stops the program, for now.

## Notes

> **Inferred:** `input` gives text. The owner's earlier `match` example's `2 =>` meets it with a number,
> which needs a conversion or `"2"` ([match](../expression/match.md#the-owners-earlier-example)).

> **Inferred:** a prompt is written by `echo -n`, which is always flushed ([echo](echo.md#spec)):
>
> ```
> echo -n "Name: "
> set name = $(input)
> ```

> **Inferred:** the line ending is LF or CRLF, as a script's newlines are ([lines](../core/lines.md)).

> **Inferred:** without `--default`, a timeout returns an empty string, as entering nothing does.

> **Not decided:** what happens to text typed before the time runs out. The agent recommended dropping it.

> **Inferred:** `--keypress --default` without `-t` is an error found before running: a key is never
> nothing, so the default could never be used. The agent proposed it in the message the owner answered
> "sure, for now".

> **Not decided:** the full list of key names, and how Ctrl, Alt and Shift are written with a named key
> (`ctrl+up`).

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `input` returns a value, never sets a variable | accepted | 2026-12-05 | As the owner's `match` example uses it, `match $(input -m …)`; v1's `read variable` set a variable instead |
| `-m MESSAGE`, shown before reading, as the drafts' `input -m "1 + 1 = ?"` and the owner's Batch `:input_path -m` | rejected | 2026-12-06 | `input` only deals with input, no display (the owner); `echo -n` shows the prompt |
| The text as typed: no trimming, no backslash escapes | accepted | 2026-12-06 | Parsing is not a concern of `input` (the owner). Weighed: bash trims spaces, and without `-r` eats backslashes, so `C:\Users` becomes `C:Users` |
| End of input is an error that stops the script, not an empty string | accepted, for now | 2026-12-06 | The owner. Weighed: an empty string at end of input would make a menu loop fed by a closed pipe spin forever, as Batch's `set /p` does |
| Entering nothing gives an empty string, not the variable's old value as Batch's `set /p` | accepted | 2026-12-06 | Nothing means an empty string by default; `--default` gives another value (the owner) |
| `-h` for hidden, as the owner's prototype wrote it | rejected | 2026-12-06 | Use `-s` (the owner), as bash, zsh, fish and Nushell do. Weighed: the argparse drafts and most tools give `-h` to help |
| A `*` for each character typed while hidden, as PowerShell's `-MaskInput` | rejected | 2026-12-06 | Show nothing (the owner); the length of a password does not show either |
| Moving to the next line after hidden input, as Python's `getpass` (bash's `read -s` does not) | accepted | 2026-12-06 | Better if `input` always moves to the next line (the owner) |
| A timeout returns the default, not an empty string or an error | accepted | 2026-12-06 | The owner. Weighed: Batch's `choice /t` requires a default too |
| `--read-all` (and `--read`) in `input`: reading data until the end of input | rejected | 2026-12-06 | Significantly different, so another command (the owner). Weighed: end of input is its normal finish, where `input` stops the program; nothing on screen moves to the next line, and `-s` and `--default` mean nothing for it |
| With `--keypress`, the key shown unless `-s` is given | accepted | 2026-12-06 | The owner |
| `--keypress` gives the character of a printable key and a name for any other; shows the character, nothing for a named key | accepted, for now | 2026-12-06 | To be re-evaluated later (the owner). Weighed: what a terminal sends (below) |

### Open

- **Reading data** (until end of input, or line by line) goes to another command, not designed yet.

### Keys in a terminal

What a program can see of a key, weighed for `--keypress` (2026-12-06):

- **Terminals** (Linux, macOS, Windows Terminal) send characters, not keys. Shift changes the character
  (`a` becomes `A`) and alone sends nothing. Ctrl with a letter sends a control character (Ctrl+A is `\x01`);
  Ctrl+I is Tab, Ctrl+M is Enter and Ctrl+[ is Escape. Alt sends Escape before the key. Arrow and function
  keys send sequences: Up is `\e[A`, Ctrl+Up is `\e[1;5A`.
- **The Windows console API** gives key events: the key, its character, and flags for Shift, Ctrl and Alt;
  it sees a modifier pressed alone.
- **Libraries** give the key and its modifiers on every platform: Rust's crossterm, .NET's
  `Console.ReadKey()`.
- **So what works everywhere** is a character, a named key, and Ctrl or Alt with a key; not a modifier alone,
  nor Ctrl+I told apart from Tab.

What a command may not do in computations: [commands](README.md#verdicts).

Why `input` is kept out of computations: it needs user input, and that is the only reason (the owner,
2026-12-06). So `$random` can be used in them: [random](../library/random.md).

### In the earlier drafts

| Source | Written |
|---|---|
| the owner's `match` page (2026-07) | `match $(input -m "1 + 1 = ?") { … }`; that `-m` gives the message shown is inferred |
| `wsh-spec.sh` | `read` |
| v1 code (runs) | `read variable`: reads one line from the input into the variable |
| the samples | `set year = $(read)`, `read` written as a value |

In the AI-written code, `read` types the line it reads by its look
([engine](../../drafts/engine.md#where-the-ai-code-leaves-the-design)).
