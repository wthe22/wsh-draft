# Decisions

Every proposal the owner has accepted or rejected, with what was weighed at the time. A rejected proposal is
not proposed again unless the owner reopens it. Read this before proposing anything.

Every verdict has its reason, so a later reader knows what was considered. A reason is the owner's own where
the owner gave one; otherwise it is the reasoning of the proposal the owner accepted. The text of what is
accepted lives in its step's file; this log keeps the verdicts and their reasons.

## Repository

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| One repository, two crates: `crates/proto` (the agent's prototype), `crates/wsh` (the owner's code) | accepted | 2026-12-05 | One repository to manage; each crate builds and is checked alone; the owner's code reaches the prototype only through a dependency written in plain sight; the prototype is deleted as one folder |
| One crate, the two partitioned as modules | rejected | 2026-12-05 | Unfinished code in one half would stop the other compiling and fail its checks; the owner's code could use the prototype's unseen |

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
