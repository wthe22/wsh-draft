# echo

Printing text.

## Spec

**Source:** the owner, 2026-12-05.

`echo` is a command: it is not allowed in pure computations ([commands](README.md#spec)).

## Discussion

### In the earlier drafts

| Source | Written |
|---|---|
| `wsh-spec.sh` | `echo [-n] [-c] [strings]` |
| v1 code (runs) | `echo [-n] [strings]`, "Display a line of text" |
| the samples | `echo -e`; `echo -c <bg><fg>`, colours by two hex digits |

Not explained: what `-c` does with its two hex digits, and what `-e` does.

`echo` needs no quotes around its text: `echo What do you want to do?` ([lines](../core/lines.md)).
