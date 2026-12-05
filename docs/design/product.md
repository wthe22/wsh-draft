# Product

**State:** settled. The order of the qualities is a working order, settled as conflicts come up.

What wsh is, who writes it, what it must do well, and which qualities win when they conflict. Every later
step (how a script looks, each area of the language, then the interpreter) is judged against this page.

## In one paragraph

wsh is a language for scripting and for computation. For scripting, it automates work on a computer:
running programs, handling files and processing data, from a one-line command at a prompt to a tool of a few
hundred lines, with calling a program as short as typing its name. For computation, it is formulas, as in a
spreadsheet, also usable inside other programs. Both get what shells and spreadsheets lack: real data types,
mistakes found before anything runs, and failures that stop the script instead of passing silently. A script
means one thing, and reads the same to its author a year later.

## Who writes it

- **The owner first**, who today writes Batch, bash and Python for automation, the shop's data, and small
  console tools.
- **Then anyone, including someone who has never programmed.** wsh is designed for that learner: a
  newcomer reads a short script correctly after a first introduction and writes one soon after, and a
  programmer reads it without surprise.
- **Widely known forms.** Where a construct exists elsewhere, wsh takes a widely known form, chosen case by
  case for what fits the rest of the language best.

## Scripts first, checked first

- **Scripts first.** wsh is typed at a prompt and saved in files. Where the two pull apart, a script's
  clarity wins; the prompt gets conveniences that leave the language alone, such as history and completion.
- **Checked before running.** Everything that can be checked before a script runs is checked before any of
  it runs: misspelt names, a wrong number of arguments, mismatched types, unsafe constructs. The language is
  designed so that as little as possible is left to find by debugging.
- **Platforms.** Windows first, where the owner works; then Linux (tested by the agent in WSL) and macOS, as
  far as possible. A script's meaning never depends on the platform unless the script says so.

## The jobs it must do well

The next step writes each job as a short script, the way it should read.

| Job | Seen in the drafts |
|---|---|
| **Scripting** | |
| Run programs and glue them together: arguments, exit codes, output | `dd`, `ping`, `pacman` in the argparse samples |
| Work with files and folders, with paths that work on every platform | the INI parser |
| Read, change and write data: CSV, JSON, TOML, INI; lists and maps | the packing data with its schema |
| Handle text: methods, formatting, multi-line text | the string page |
| Build interactive console tools: menus, prompts, checked input | the calendar menu |
| Build command-line tools: declared arguments, help text for free | the argparse samples |
| One-liners at a prompt | — |
| **Computation** | |
| Compute with numbers and dates; spreadsheet-style functions | the contrast ratios, the Excel sample |
| Formulas inside other programs: a spreadsheet cell, an app's rule, a custom language built on wsh's syntax | the Excel sample's `= $self.price * $self.qty` |

**Possible later, not designed for now:** long-running services, servers, GUIs.

**Not its job:** large applications with many modules and many authors; number crunching where speed
matters; running existing bash or Batch scripts (wsh is a new language, not a compatible one).

## Scripting and computation

Both jobs share one language, but read code differently: scripting statements first, computation
expressions first. How the two meet is its own step, [commands and expressions](../spec/core/commands-and-expressions.md).

## Why another language

| Today | Does well | Hurts |
|---|---|---|
| Batch | Runs on every Windows | Everything is text; `%var%` is pasted into the line before it is read, so a value holding `&` or `)` breaks the line; a failure is easy to miss |
| bash | Calling programs, pipes | An unquoted variable is split into words and expanded as a file pattern; failures pass silently unless `set -e`, which has gaps; data is text and arrays |
| PowerShell | Objects in pipelines, Windows and Linux | Long command names; a function returns everything it outputs, not only its `return`; comparisons and arrays that surprise |
| Python | Clear code, rich data, libraries | Running a program is ceremony (`subprocess.run([...], check=True)`); not made for a prompt |
| Excel formulas | Computation anyone can start: a cell, `=`, a function | A long formula is one unreadable line; logic is scattered across cells; no files or programs |
| Nushell, YSH | Structured data in a shell; YSH removes bash's word splitting | Young and still changing |

wsh's place: Python's clarity and data, a shell's ease of calling programs, a spreadsheet's formulas, and
none of the silent failures.

## The qualities

A working order, not yet settled. When a later step meets a conflict between two qualities, it names the
conflict and the owner decides; the order is settled from those decisions. Each quality says what it rules
out.

1. **Safe.** A script does only what its text plainly says. A value given to a program arrives as one
   argument: never split, never expanded as a file pattern, never run as code.
   *Rules out:* word splitting, a value pasted into code, a path with a space breaking a command.
2. **Unambiguous.** Every piece of a script has one reading, for the reader and for the interpreter, without
   knowing what else is defined.
   *Rules out:* a word whose meaning depends on its content, silent conversion between text and numbers, one
   syntax meaning two things in two places.
3. **Robust.** Mistakes are found before running and failures are loud: a failed program or a wrong value
   stops the script, saying where and why, unless the script handles it.
   *Rules out:* failures ignored by default, an unknown name read as empty text, behaviour that depends on
   the platform without saying so.
4. **Easy to learn and read.** Few concepts, each working the same everywhere. Error messages teach: what was
   not done and what to do.
   *Rules out:* special cases, two syntaxes for one thing, cryptic sigils (`$?`, `%~dp0`).
5. **Powerful.** Real types (numbers, text, dates, lists, maps), functions, modules, and a standard library
   for files, data formats and text; calling a program as short as in a shell.
   *Rules out:* everything-is-text, a program as the only way to get a thing done.
6. **Pleasant to write.** Little ceremony for common work: no quotes around a plain word, no boilerplate,
   good defaults, one-liners at a prompt; never at the cost of a quality above.
   *Rules out:* boilerplate, punctuation that carries no meaning.
7. **Standardized.** One written spec, one formatter style, one obvious way to do a thing, and versions that
   say what changed and keep old scripts running.
   *Rules out:* dialects, style debates, a release that silently changes what a script does.

## Beyond the syntax

The coding experience is also what surrounds the language. Each is designed in
[tooling](../tooling/README.md): error messages that point at the place in the source, say what was not done
and suggest the fix; a formatter with one style and no options; editor support (highlighting, completion, go to definition, mistakes shown while
typing); a prompt with history and completion, running the same language as a script; built-in help for
every command, function and method.
