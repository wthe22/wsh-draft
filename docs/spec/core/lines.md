# Lines

Lines, comments, continuing a line, chaining and redirection.

## Usage

```
# a comment, to the end of the line
```

### Details

- Only `#` starts a comment, for now.

## Examples

```
# Back up the world folder
echo See https://example.com     # See https://example.com
```

## Notes

- `//` does not start a comment: `echo See https://example.com` prints the address whole.

## Not decided

- Redirection: the owner is working on its syntax. Meanwhile `echo` writes to stderr with `1>&2 echo …`, not
  final.
- Continuing a line, chaining, and what a line is: the drafts' forms ([drafts](../../drafts/subjects.md#lines)).

## Change history

- **2026-12-06:** only `#` starts a comment, for now.
- **Earlier drafts:** a line is a command; `#` comments; `\` continues a line; `&&` and `||` chain;
  redirection in front (`1>&2 echo …`); newlines LF or CRLF ([drafts](../../drafts/subjects.md#lines)).

## Rejected ideas

| Idea | Why not |
|---|---|
| `//` as a comment, as in the owner's prototype `sample-draft.sh` | For now. In an unquoted word it would cut an address: `echo See https://example.com` |
