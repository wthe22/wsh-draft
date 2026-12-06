# Words

Plain (unquoted) words, and who decides a word's type. Unquoted strings: [string](../types/string.md).

## Usage

Nothing decided yet.

## Not decided

- Who decides a word's type. The owner's account of the original design: the command it goes to decides
  (2026-12-05, "if I'm not mistaken"). In wconf the look decides.
- How a word holding `.` or `:` stays one argument: the owner's lexer splits `orders.csv` into `orders`, `.`,
  `csv`.

## Change history

- **Earlier drafts:** a plain word is passed on as written and the command converts it; wconf and `set` type
  a value by its look; the lexer ends a word at `#`, a space, a bracket, `$`, `.`, `,`, `:`, `;` or `"`
  ([drafts](../../drafts/subjects.md#words)).
