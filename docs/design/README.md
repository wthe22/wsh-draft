# Design

How wsh should be to write and read, from the product down to each area of the language. The coding
experience comes first: the data model, lexer, parser and engine of [the prototype](../prototype/README.md)
are designed afterwards, to make it real.

The agent proposes one step at a time; the owner answers each open choice in the step's file. What the owner
settles as part of the language is written into [`../spec/`](../spec/README.md) by the agent, as the owner
decided it.

Every proposal the owner accepts or rejects is recorded in [decisions.md](decisions.md) with what was weighed
at the time, so a rejected idea is not proposed again unless the owner reopens it.

## Steps

From the top down. A step starts only when the owner says so.

| Step | File | Covers | State |
|---|---|---|---|
| Product | [product.md](product.md) | What wsh is for, who writes it, the jobs it must do well, its qualities in order | settled; the order of the qualities is a working order |
| Commands and formulas | `commands-and-formulas.md` | How scripting and computation share one language: where a formula starts, how values are written in both | not started |
| Scripts | `scripts.md` | Each job of the product as a short script, written the way it should read | not started |
| Areas | one file per area | Words and values, names, calling programs, functions and arguments, control flow, errors, text, data and files, modules, tools | not started |

## How a step goes

A decision is the best option known now, not a final one: when a later step or the prototype shows a
problem, the choice is reopened and the next best option taken. So a proposal does not deliberate long or
rule things out early, and asks only what needs the owner's view.

1. **Proposal.** The agent first reads what the owner already designed on the subject
   ([spec](../spec/README.md), [drafts](../drafts/README.md)), then writes the step's file: the proposed
   text, then each open choice with its options
   and a recommended default, and an empty **Answer** line. About 150 lines, read in one sitting. A choice
   that is hard to picture comes with code examples.
2. **Review.** The owner writes an answer under each choice, and marks anything in the proposed text to change.
3. **Settled.** The agent rewrites the file as the owner decided: the choices become plain statements, and
   the file's state here becomes *settled*. Each verdict, accepted or rejected, goes into
   [decisions.md](decisions.md) with its reason, in the same change.
