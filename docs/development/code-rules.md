# Code rules

How code is written here: the prototype and the owner's code alike. Read it before a code task. Every rule
states its reason. An exception is allowed only with a one-line reason, in an `#[allow(…)]` attribute or the
commit message that makes it; a task's report names every exception.

## The seven rules

1. **Clear scope.** Every module and type has one job. No god type, no tangled or mixed logic.
   *Why: a reader can check one job at a time, and a change touches one place.*
2. **No big piles.** A big file is split by subject or simplified.
   *Why: a file that fits in one reading can be reviewed whole.*
3. **Do not over-generalise.** No abstraction for cases that do not exist. A value that differs per user is
   a setting; a value that never differs is a constant.
   *Why: every abstraction is code to read and test, and a case that does not exist cannot tell what the
   abstraction should be.*
4. **Do not over-engineer.** No abstraction without a user. Fixed things stay hardcoded and simple.
   *Why: the simplest code is the easiest to prove right.*
5. **Little duplication.** Extract on the third copy, not before.
   *Why: two copies are cheaper than a wrong abstraction; three show what the shared part is.*
6. **Comment what is not obvious.** Say why, or what a reader cannot see: a unit, an order that matters, a
   trap. No comment that repeats the next line. No ticket, question or review ID, no task number and no history
   in a comment; the commit holds those.
   *Why: a comment that repeats the code goes stale; history lives in git.*
7. **Proper types.** Types that give the editor hints and completion. No value that means two things
   depending on its content.
   *Why: the compiler then checks what a reader would otherwise have to remember.*

## Size

- A function is as long as its one job. It is too much when it does several separately named jobs in a row,
  nests deeper than about four levels, or needs banner comments. Split by job, not by length.
- At most **five parameters**; more means a missing type that groups them. Clippy denies more, and no
  `#[allow(clippy::too_many_arguments)]` is written.
- Cognitive complexity over 25 fails clippy: a sign of several jobs in one function.
- A file: about **800 production lines** (the lines outside `#[cfg(test)]` items); a test file: **800** lines.
  Past it, split by subject, never by length alone. A small file with two jobs is still wrong (rule 1).
  `tools/check-size` fails a file over the ceiling.

## Types

- A state, mode or kind of thing with a fixed set of values is an enum, never a string or a flag pair.
- No overloaded meaning: no string that is a name or a number depending on its text, no `Option` that also
  means "not given", no double `Option`, no empty string that means none.
- "Empty text means none" is turned into `Option` once, where the value comes in; after it, `Option`.
- One concept, one type. No alias that only renames.
- Branching on an error's message text is not allowed; branch on a typed error.

## Naming

- One word per concept. A new word for an existing concept is a rename. A part's proposal lists the words it
  brings, and code uses those.
- Booleans are `is_…` or `has_…`.
- Never two files whose names differ only by case: Windows sees one file.

## Errors and messages

- Every error a script's author can see says what was not done and what to do.
- A refused input names what is accepted, with an example.

## Comments

- `//!` and `///` say what a module or item is for, and anything surprising.
- A pointer to a doc is by file name, never by number or ID.
- No banner comments (`// ------ section`): a section that needs one is a module.

## The prototype is read by the owner

The owner reads each part of the prototype to rebuild it by hand, so it is written to be read:

- Each part is its own module, reviewable without the parts after it.
- Plain Rust over cleverness: a function where a macro would do, a concrete type until a second user needs a
  trait.
- No dependency without the owner's yes.

## Tests

A test earns its place by catching a real break in a real use, or by pinning a fixed truth. Few, fast and
solid beats many and slow.

- **What to test:** what a part promises, through its public surface, and fixed truths (an escape sequence to
  its character, a literal to its value), table-driven.
- **What not to test:** a private function, a field's pass-through, a message's wording, a code rule.
- **One scenario, one job.** A test walks a realistic path and checks the outcome. A long test is fine when it
  is one job.
- **A new case of the same shape is a row in a table test.**
- **A bug found later gets one scenario** that fails before the fix and passes after, at the highest level
  that shows it.
- **Delete a test that no longer pays:** one that repeats another's check, or tests a removed mechanism.
- **Mind the run time.** A test that takes seconds stays only if it catches what nothing faster can, and says
  why in a comment.
- Test helpers live once per crate.

## Changing code

- A replaced mechanism goes in the same change as its replacement, with everything only it reached.
- A dropped feature leaves no trace: code, tests and docs go together.
- A refactor keeps what the program does; a real behaviour change is its own commit.

## When an agent finds a mistake

It adds one short line to the guide the mistake belongs to (this file, [setup](setup.md)), saying what to do,
in the fix's commit. No story.
