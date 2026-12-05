# Formats in the drafts

wconf, the configuration format, and wdocs, the document format. wsh shares their values
([types](../spec/types/README.md)), and a wsh script can hold their data.

## wconf

`conf spec/` (2025) states each feature with its goals, syntax and behaviour; `conf sample/` holds real
files in it, the newest from 2026-04 (orders, pricing, packing, sudoku, wpa_supplicant, a Notepad++ language
file).

**Goals** (`conf-spec.ini`, the owner's words shortened):

- **Intuitive:** most of it understood without reading documentation; learned quickly; the fewest forms
  that can hold the data; few confusing forms, exceptions and special cases.
- **Easy to parse:** simple logic, with as few states, stacks, recursion and counting as possible.
- **Unambiguous:** every behaviour and resulting structure clearly defined; can write a schema; no data lost
  when written out and read back.
- **Holds any data.** The implementation wishes: a reader that cannot hold decimals or nulls still works;
  changes are all-or-nothing, consistent, safe when concurrent, and survive a crash.

**Rejected** (`str.ini`): making the syntax like a shell script's, "since it has more complex parsing rules".

### Syntax

- **`key: value`** on its own line, not indented; spaces around both trimmed; a key may hold spaces and is
  unique. The newest samples align the colons: `name    : Easy`.
- **Comments:** `#` on its own line; the newest samples also use `//`.
- **A key with no value** starts a bullet list below it, items as `- value`, indented.
- **Inline lists and mappings** as in [list](../spec/types/list.md) and [map](../spec/types/map.md); values may span lines.
- **Strings:** unquoted (typed by its look, no escapes, quotes inside kept), `"…"` (always a string, with
  escapes), `` `…` `` (always a string, no escapes), and multi-line forms whose first line sets the
  indentation to trim; a long unquoted string may be wrapped over lines.
- **Paths** in keys and section names, split by `/`, a part quoted when it holds a separator:
  `some/"01:00"`, `mpx/"Spion Scoopy Lama"`.

**Sections**, newest first:

| Source | Data section | Schema or metadata | New list item |
|---|---|---|---|
| `conf sample/` (2026-04) | `[+] orders/2026-03-31` | `[$] schema/{category}/{product}`, `[$] metadata` | `[+] sudoku/*` |
| `mapping-inline.ini`, wdocs | `[@] family` | `[@] /metadata` | |
| `section.ini`, `schema-spec.ini` | `>>> dad`, `>>> goals/{section}/content` | `>>> schema/…` | `>>> customer/*1` |
| `wsh-spec.sh` | `@ /content` | `@ /metadata` | |

A section's parent comes before it, and sections stay in order.

### Schemas

A schema guarantees each value's type, so that later checks can rely on it; checks beyond the type (ranges,
lengths, uniqueness) are not its job. Newest form (`conf sample/`):

```
[$] schema/{category}/{product}
type: map<string>
fields: {
    name: string,
    variant_rename: map<string (variant), string (new_name)>,
    options: { type: map, key: list<string (variant | price group)>, fields: { sell: int, weight: int | none } }
}
```

- **Types** take parameters (`list<str>`, `map<string (category), map<string (product)>>`), a label in
  parentheses saying what a value means, and unions (`int | none`).
- **`{name}`** in a section path stands for any key, named for the schema (`{date}`, `{entry_no}`).
- **The schema decides a value's type:** an 81-digit sudoku puzzle is declared `list<str>`, so it is read as
  text, not as a number.

The samples hold values the syntax pages do not cover yet: `sell: 28,500` (a thousands separator) and
`cost: 22,500?` (a value marked uncertain), not explained.

## wdocs

`doc spec/` (2025-01): a plain-text document format, and the format `wsh-spec.sh` is written in.

- **Use cases:** product requirements, lesson plans, notes, to-do lists, e-books, tables, bug reports,
  agendas, journals, reminders, homework.
- **Features in tiers:** first bullet lists, check lists, tags, open and save; then numbered lists and text
  styles (bold, italic, underline, strikethrough, links); then toggle sections, highlights, code, colours,
  console output; later a table of contents, linked data like Excel, formulas, equations, columns, pictures,
  forms, password fields.
- **Not functional:** secure. **Architecture:** a server that only stores; a native editor that can load
  from remote places.
- **Syntax** (two near-identical drafts): a `# wdocs 0.1` header; `[@] /metadata` with compatibility flags,
  times, revision and checksum; `[@] /content/text/1` with indented text; inline styles as tags closed by
  `<>`: `The <i>quick<> <hl A33>brown<> fox`; a line ending in ` -` continues on the next, one ending in
  ` -$` does not.
