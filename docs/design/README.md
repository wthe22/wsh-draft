# Design

How wsh should be to write and read, from the product down to each subject of the language. The coding
experience comes first: the data model, lexer, parser and engine of [the prototype](../prototype/README.md)
are designed afterwards, to make it real.

The agent proposes one step at a time, in chat; the owner answers each open choice. What the owner decides
on a language step is written in the [spec](../spec/README.md) file of its subject.

Every proposal the owner accepts or rejects is recorded with what was weighed at the time, so a rejected idea
is not proposed again unless the owner reopens it: a language verdict in its spec file's Change history and
Rejected ideas, a verdict on the product or the repository in [decisions.md](decisions.md).

## Steps

From the top down. A step starts only when the owner says so.

| Step | File | Covers | State |
|---|---|---|---|
| Product | [product.md](product.md) | What wsh is for, who writes it, the jobs it must do well, its qualities in order | settled; the order of the qualities is a working order |
| Commands and expressions | [commands and expressions](../spec/core/commands-and-expressions.md) | How scripting and computation share one language: where an expression starts, how values are written in both | not started; the owner's direction is written there |
| Scripts | [`../../samples/`](../../samples/README.md) | Each job of the product as a short script, written the way it should read | not started |
| Subjects | one [spec](../spec/README.md) file per subject | Words and values, names, calling programs, functions and arguments, control flow, errors, text, data and files, modules, tools | not started |

## How a step goes

A decision is the best option known now, not a final one: when a later step or the prototype shows a
problem, the choice is reopened and the next best option taken. So a proposal does not deliberate long or
rule things out early, and asks only what needs the owner's view.

1. **Proposal.** The agent first reads what the owner already decided (the subject's
   [spec](../spec/README.md) file) and what the earlier drafts hold on it
   ([drafts by subject](../drafts/subjects.md)), then proposes in chat: each open choice with its options and a
   recommended default. Read in one sitting. A choice that is hard to picture comes with code examples; often
   a comparison with other languages comes first.
2. **Review.** The owner answers each choice, in chat or in a prototype in `samples/scratchpad/`.
3. **Settled.** What the owner decided goes into the subject's spec file, in the owner's terms; each verdict,
   accepted or rejected, into its Change history and Rejected ideas (or [decisions.md](decisions.md) for the
   product and the repository), in the same change. What is still open stays in chat, noted in
   `.agent/open-in-chat.md`.
