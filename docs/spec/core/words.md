# Words

Plain (unquoted) words, and who decides a word's type. Unquoted strings: [string](../types/string.md).

## Spec

Nothing decided yet.

## Discussion

### In the earlier drafts

**Who decides a word's type:**

- **In wsh, the command decides.** The owner's account of the original design, given on 2026-12-05 ("if I'm
  not mistaken"); no draft writes it down: the parser keeps a plain word as written and passes it on; the
  command it goes to knows what it needs and converts it.
- **In wconf, the look decides:** an unquoted value is typed by how it looks; a quoted value is always a
  string ([formats](../../drafts/formats.md#wconf)). A configuration has no command, so its reader decides by
  the look.
- **`set` decides by the look** (inferred from the examples of the owner's `set` page), since it receives a
  value with no declared type. `set` also takes the type as an option ([set](../statements/set.md)).
- **The AI-written code** types every word by its look in the tokenizer instead:
  [engine](../../drafts/engine.md#where-the-ai-code-leaves-the-design).

**Where a word ends** (the owner's lexer): at `#`, a space or tab, a newline, any bracket, `$`, `.`, `,`,
`:`, `;` or `"`. So `orders.csv` is three tokens: `orders`, `.`, `csv`. Neither parser joins tokens into
words: the owner's gives `orders.csv` as three arguments, the AI's as `orders` and `csv`. How a word holding
`.` or `:` stays one argument is not designed yet.
