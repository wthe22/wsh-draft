# input

Reading input from the user: `input`, and `read` in the older drafts.

## Spec

**Source:** the owner, 2026-12-05.

- `input` is a command: it cannot be used in computations.
- `input` returns a value; it never sets a variable.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `input` returns a value, never sets a variable | accepted | 2026-12-05 | As the owner's `match` example uses it, `match $(input -m …)`; v1's `read variable` set a variable instead |

What "used in computations" means, now that a command returns a value:
[commands and expressions](../core/commands-and-expressions.md#open).

### In the earlier drafts

| Source | Written |
|---|---|
| the owner's `match` page (2026-07) | `match $(input -m "1 + 1 = ?") { … }`; that `-m` gives the message shown is inferred |
| `wsh-spec.sh` | `read` |
| v1 code (runs) | `read variable`: reads one line from the input into the variable |
| the samples | `set year = $(read)`, `read` written as a value |

In the AI-written code, `read` types the line it reads by its look
([engine](../../drafts/engine.md#where-the-ai-code-leaves-the-design)).
