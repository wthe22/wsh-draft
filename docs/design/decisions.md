# Decisions

Every proposal on the product and the repository the owner has accepted or rejected, with what was weighed
at the time. A verdict on the language is in its subject's [spec](../spec/README.md) file, under Change
history and Rejected ideas.
A rejected proposal is not proposed again unless the owner reopens it. Read this before proposing anything.

Every verdict has its reason, so a later reader knows what was considered. A reason is the owner's own where
the owner gave one; otherwise it is the reasoning of the proposal the owner accepted. The text of what is
accepted lives in its step's file; this log keeps the verdicts and their reasons.

## Repository

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| One repository, two crates: `crates/proto` (the agent's prototype), `crates/wsh` (the owner's code) | accepted | 2026-12-05 | One repository to manage; each crate builds and is checked alone; the owner's code reaches the prototype only through a dependency written in plain sight; the prototype is deleted as one folder |
| One crate, the two partitioned as modules | rejected | 2026-12-05 | Unfinished code in one half would stop the other compiling and fail its checks; the owner's code could use the prototype's unseen |
| `docs/spec/` written by the agent, holding only what the owner decided; anything inferred, guessed or interpreted written as a labelled note | accepted | 2026-12-05 | The owner's instruction |
| The owner's sample scripts copied into `samples/` | accepted | 2026-12-05 | The owner wants them in this repository |
| The Excel functions page as a sample, not spec | accepted | 2026-12-05 | It does not belong in the spec (the owner) |
| One spec file per subject, holding what the owner decided, its parsing rules, notes and the discussion; folders `core/`, `commands/`, `statements/`, `expression/`, `types/` | accepted | 2026-12-05 | Everything about one subject in one place (the owner) |
| `if` and `match` in a `control/` folder | rejected | 2026-12-05 | They give a value ([if](../spec/expression/if.md)) |
| `fn` in a cross-cutting `core/` file | rejected | 2026-12-05 | The owner places it with the commands for now, then among the statements with `set`; a prototype, adjusted along the way (the owner) |
| Language verdicts in their spec file's Discussion; this log keeps the product and the repository | accepted | 2026-12-05 | The agent's proposal, with the layout; the owner changed other parts of the layout, not this |
| The drafts' write-up split into the spec files' Discussions; `drafts/` keeps what belongs to no subject | accepted | 2026-12-05 | The agent's proposal, with the layout; the owner changed other parts of the layout, not this |
| A docs folder for scratch: `docs/scratchpad/` | rejected | 2026-12-05 | Not a doc: a scratchpad for samples, in `samples/scratchpad/` (the owner) |
| Docs of about 150 lines at most | rejected | 2026-12-05 | The owner never set it; a long doc is fine when it is as simple and plain as it can be, without losing core information or becoming ambiguous (the owner) |
| A spec file as a guide, in sections: Usage (with Details, and exit statuses for a command), Examples, Notes, Not decided, Change history, Design principles, Rejected ideas | accepted | 2026-12-06 | The spec files were ugly and hard to read, a meeting dump; a guide with examples instead (the owner). Replaces the Spec, Parsing, Notes and Discussion sections, and with them language verdicts in the Discussion |
| A guide per subject, with a separate design record of verdicts, other languages and drafts | rejected | 2026-12-06 | Too long, and still ugly (the owner) |
| What the earlier drafts hold, by subject, in [`drafts/subjects.md`](../drafts/subjects.md) | accepted | 2026-12-06 | The agent's choice, to keep the guides short, with the layout the owner approved; replaces the drafts' write-up in each spec file's Discussion |
| A Future ideas section in a spec file, above Rejected ideas | accepted | 2026-12-06 | The owner, for ideas kept for later, such as `break` leaving N loops or a named loop |
| Comparisons of how other shells and languages do a thing kept in `docs/reference/`, with nothing about wsh's spec, samples or design | accepted | 2026-12-07 | The owner's instruction: the spec and samples are still highly experimental |

## Product

[product.md](product.md)

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| Scripts first: where prompt and script pull apart, a script's clarity wins; the prompt gets history and completion | accepted | 2026-12-05 | Code is read later far more often than it is typed once; the qualities are about code read later |
| Prompt first: the shortest typing wins, as in fish and Nushell | rejected | 2026-12-05 | Short typing costs clarity in a script read later |
| Scripts only, no prompt | rejected | 2026-12-05 | One-liners and quick calculations at a prompt are among the jobs |
| The order of the qualities | working order | 2026-12-05 | Too early to rank (the owner); settled as conflicts come up, each decided by the owner |
| Check everything that can be checked before running | accepted | 2026-12-05 | Minimise debugging and unsafe things (the owner); a typo in a branch that rarely runs is found at once |
| Find a mistake only when its line runs, as bash and Python do | rejected | 2026-12-05 | A mistake in a rarely run branch would wait months to be found |
| Windows first, then Linux (tested by the agent in WSL) and macOS, as far as possible | accepted | 2026-12-05 | Every platform if possible, starting with the easy one: the owner works on Windows and has no Linux machine to use (the owner) |
| Windows and Linux both first-class from the start | rejected | 2026-12-05 | The owner cannot test on Linux day to day; Linux follows Windows |
| Windows only | rejected | 2026-12-05 | The owner wants every platform where possible |
| The learner: someone who has never programmed | accepted | 2026-12-05 | The owner has a vision for wsh that reaches beyond programmers (the owner) |
| The learner: someone who knows one mainstream language | rejected | 2026-12-05 | Too narrow for the owner's vision |
| The learner: the owner only | rejected | 2026-12-05 | Too narrow for the owner's vision |
| A widely known form, chosen case by case for what fits the language best | accepted | 2026-12-05 | Consistency with the rest of the language matters more than whom a form is known to; reworked if it causes problems (the owner) |
| Always the newcomer's form (`and`, `or`, `not`) | rejected | 2026-12-05 | A blanket rule; each case is decided by fit instead (the owner) |
| Always the programmers' form (`&&`, `\|\|`, `!`) | rejected | 2026-12-05 | A blanket rule; each case is decided by fit instead (the owner) |
| Main jobs: scripting (like bash and Batch) and computation (like Excel, and custom languages built on wsh's syntax) | accepted | 2026-12-05 | The owner's purpose for wsh; the two read code differently (statements first against expressions first), so how they share one language must be designed (the owner) |
| Long-running services, servers, GUIs as not its job | rejected | 2026-12-05 | They are possibilities (the owner); listed as possible later, not designed for now |
| Not its job: large applications with many authors, speed-critical number crunching, running existing bash or Batch scripts | accepted | 2026-12-05 | The owner kept them in the list; each would pull the design away from scripting and computation |
