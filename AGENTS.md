# AGENTS.md

Start here. Read only the guide your task needs.

## What this is

wsh, a new scripting language, at the design stage. The design starts from the coding experience, from the
product down to each area of the language; the interpreter is designed afterwards to make it real. The owner
decides the design and writes the final interpreter; an agent proposes the design one step at a time and
builds a prototype beside it, one part at a time, for the owner to review and learn from.

Rust workspace, one repository, two crates: `crates/proto` (package `wsh-proto`, the agent's prototype) and
`crates/wsh` (package `wsh`, the owner's code). No dependencies yet.

## Read before a task

| Task | Read |
|---|---|
| Any task: which design step is next, how a step is reviewed | `docs/design/README.md` |
| What wsh is for and which qualities win (every design and code task) | `docs/design/product.md` |
| Before proposing anything: what was accepted and rejected, and why | the subject's file in `docs/spec/` (Change history, Rejected ideas); `docs/design/decisions.md` for the product and the repository |
| Before discussing or proposing on a subject: what the owner decided and what the earlier drafts hold on it | the subject's file in `docs/spec/`; its part of `docs/drafts/subjects.md` |
| The tools around the language: LSP, formatter, error messages | `docs/tooling/README.md` |
| Prototype work: which part is next, how a part is reviewed | `docs/prototype/README.md` |
| The language as the owner decided it; how a spec file is written | `docs/spec/README.md` |
| The owner's samples, and the scratchpad for trying code | `samples/README.md` |
| What the earlier drafts hold: by subject, sources, the code as built, wconf, wdocs | `docs/drafts/README.md` |
| Writing code | `docs/development/code-rules.md` |
| Setting up, building, running checks | `docs/development/setup.md` |
| Where a doc belongs, how docs are written | `docs/README.md` |
| Resuming a design subject: questions raised in chat and not settled yet | `.agent/open-in-chat.md` |

Only when needed: the TOML 1.0 text (`docs/reference/toml.md`); how other shells and languages redirect output
(`docs/reference/redirection.md`) and pipe it (`docs/reference/pipes.md`); how they read a file line by line
(`docs/reference/read-lines.md`); how languages and databases define structs and schemas
(`docs/reference/structs.md`); how they read a script and which mistakes they find before running
(`docs/reference/parsing.md`); how they put values into a command's words and into a string
(`docs/reference/expansions.md`); how they write a step that does nothing (`docs/reference/noop.md`); how
they check whether a variable is set (`docs/reference/is-set.md`); how they run another script, bring in its
names and add a layer that can be removed, such as activating a Python venv (`docs/reference/sourcing.md`);
how they read, compare and sort versions and check them against a range (`docs/reference/versions.md`).

## Hard rules

- **`crates/wsh/` is the owner's code.** Never edit, format or "fix" it, unless the owner asks for that
  change in words. Read it and review it when asked; propose a change as text.
- **A spec file holds only what the owner decided.** The agent writes it from the owner's decisions, in the
  owner's terms, as a guide (`docs/spec/README.md`). What the agent concluded and the owner has not said is
  tagged *(inferred)* where it stands. A proposal or an open choice on the language is discussed in chat and
  noted in `.agent/open-in-chat.md`; once open for good, it goes under its subject's Not decided, and an idea
  the owner keeps for later under its Future ideas. A choice about the interpreter goes into its prototype
  part (`docs/prototype/`).
- **One step at a time, at the owner's pace.** Work only on the design step or prototype part the owner has
  started, and only on its current stage (proposal, then code once the proposal is approved). Never build
  ahead, never start the next one, and keep each small enough for the owner to review in one sitting.
- **Do not decide design.** An open choice is written in the proposal with its options and a recommended
  default, and the owner decides it in review. Code follows the approved proposal only.
- **Record every verdict.** Each proposal the owner accepts or rejects is recorded with what was weighed at
  the time, in the same change: a language verdict in its subject's spec file (Change history, Rejected
  ideas), a verdict on the product or the repository in `docs/design/decisions.md`. Never propose a rejected
  option again unless the owner reopens it.
- **Read the owner's designs first.** Before proposing on a subject, read its file in `docs/spec/`, and what
  the earlier drafts hold on it in `docs/drafts/subjects.md`. Something the drafts leave out or
  contradict is asked, not assumed.
- **Write docs once settled.** Warnings and questions about the owner's prototypes (`samples/scratchpad/`)
  and ideas are raised in chat. What is settled goes into the docs once at least 3 items are settled, when
  the owner says so, and always before moving on to another subject, without waiting for the rest; what is
  still open stays in chat, noted in `.agent/open-in-chat.md`.
- **Ask the owner's view first.** When an argument of the owner's seems wrong or makes no sense, ask what
  the owner has in mind before arguing against it: either side may be missing something.
- **The best option known now.** A decision is reworked when the prototype shows a problem, so a proposal
  does not deliberate long or rule things out early. A choice that is hard to picture comes with code
  examples.
- **Build for what is decided now.** No option or abstraction for a change that might come.
- **No new dependency** without the owner's yes: the owner will rebuild the prototype by hand.
- **Docs say "the owner"**, never he, she or they.
- **Never read, print or commit secrets** or credential files. `tmp/`, `target/` and `.agent/` stay
  gitignored; `tmp/` is scratch and is deleted without warning; `.agent/` holds the agent's own notes, kept.

## Checks before every commit

```bash
tools/check              # every crate
tools/check wsh-proto    # only the crate the change touches
```

`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` and `tools/check-size`. Work is not done until
they pass. Prototype work checks `wsh-proto` alone, so the owner's unfinished code never blocks it.

## Committing

- Commit each finished step with a message that names the part and the step.
- Another session may be working in the same tree. Check `git status` and `git log` before editing, and never
  touch a file another task owns.
- Commit by path, so you take only your own files: `git commit -m "…" -- <your files>`. Name a renamed file by
  its new name; `git rm` a deleted one.
- A new script: `git add` it, `git update-index --chmod=+x` it, and commit with `git commit -i -m "…" -- <files>`;
  a plain path list commits it as not executable.
- Do not push or rewrite history unless asked. A commit that changes an AI draft is always pushed
  (`samples/README.md`).

## When you find a mistake

Add one short line to the guide it belongs to (code rules, setup), saying what to do, in the fix's commit. No
story.

## Environment

Windows. The shell for scripts is bash (git-bash); `tools/*` are bash scripts.
