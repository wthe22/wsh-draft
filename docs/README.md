# wsh — Documentation

Documentation for wsh, a new scripting language, and for its two implementations in this repository: the
agent's prototype and the owner's own code ([setup](development/setup.md#the-repository)).

| Folder | Contains | Written by |
|---|---|---|
| [`design/`](design/README.md) | The coding experience, from the product down to each area of the language: proposals, open choices, the owner's answers | the agent; the owner decides |
| [`spec/`](spec/README.md) | The language as the owner decided it: the syntax of each type, statement and function, with notes where needed | the agent, from the owner's decisions |
| [`scratchpad/`](scratchpad/README.md) | Designing the spec: ideas, alternatives, examples, pages in progress; nothing decided | the owner and the agent |
| [`prototype/`](prototype/README.md) | The prototype's parts in order, each part's proposal, its open choices and its review state | the agent; the owner reviews |
| [`development/`](development/README.md) | How the code is set up, built and checked, and the rules every line of code follows | both |
| [`reference/`](reference/) | Outside documents kept for reference, not ours to change: [TOML 1.0](reference/toml.md) | — |
| [`drafts/`](drafts/README.md) | What the owner designed in the earlier drafts, who wrote which code, and where the drafts conflict. Read before discussing a subject | the agent, from the owner's drafts; the owner checks |

Where is a statement written? What a wsh script means, as the owner decided it: `spec/`. An idea for the
spec, not decided: `scratchpad/`. How writing wsh
should feel, or a language choice still open: `design/`, in its step. How the interpreter is built, or a
choice about it: `prototype/`, in its part. How the code is set up or checked: `development/`. Something only
an earlier draft had: `drafts/`.

A choice the owner settles in a review is written into `spec/` by the agent when it is part of the language,
and stays in its design step or prototype part otherwise.

## Writing rules

- **Say "the owner".** Never refer to the owner as he, she, they or it.
- **No history.** A doc states how things are or should be, never "was / now / fixed in / renamed from". Git
  keeps the past; `drafts/` describes the earlier drafts.
- **Small files.** About 150 lines at most. Split by subject, in a folder with a `README.md` that indexes it.
- **One home per fact.** Link instead of repeating.
- **Names over numbers.** Refer to a file or a section by its name.
