# wsh — Documentation

Documentation for wsh, a new scripting language, and for its two implementations in this repository: the
agent's prototype and the owner's own code ([setup](development/setup.md#the-repository)). Samples, and the
scratchpad for trying code: [`../samples/`](../samples/README.md).

| Folder | Contains | Written by |
|---|---|---|
| [`design/`](design/README.md) | What wsh is for (the product), how a design step is proposed and decided, and the verdicts on the product and the repository | the agent; the owner decides |
| [`spec/`](spec/README.md) | The language, one file per subject, as a guide: usage, examples, notes, what is not decided, change history, design principles, rejected ideas | the agent, only from the owner's decisions |
| [`tooling/`](tooling/README.md) | The tools around the language, one file per tool: the LSP, and later the formatter, error messages, the prompt, built-in help | the agent; the decided parts only from the owner's decisions |
| [`prototype/`](prototype/README.md) | The prototype's parts in order, each part's proposal, its open choices and its review state | the agent; the owner reviews |
| [`development/`](development/README.md) | How the code is set up, built and checked, and the rules every line of code follows | both |
| [`reference/`](reference/) | Outside documents kept for reference, not ours to change: [TOML 1.0](reference/toml.md). How other shells and languages do a thing: [redirection](reference/redirection.md), [pipes](reference/pipes.md), [reading a file line by line](reference/read-lines.md), [structs and schemas](reference/structs.md), [reading a script and finding mistakes](reference/parsing.md), [expansions](reference/expansions.md), [doing nothing](reference/noop.md), [whether a variable is set](reference/is-set.md), [running another script and layers](reference/sourcing.md), [versions](reference/versions.md). Nothing about wsh's spec, samples or design | outside authors; the comparisons by the agent |
| [`drafts/`](drafts/README.md) | What the earlier drafts hold outside any subject: their sources, who wrote which code, the code as built, wconf and wdocs | the agent, from the owner's drafts; the owner checks |

Where is a statement written? What wsh is for: `design/product.md`. Anything the owner decided about one
subject of the language, what is still open on it and what was turned down: that subject's file in `spec/`;
what the earlier drafts had on it: `drafts/subjects.md`. A proposal: in chat. A tool around the language (the LSP, the formatter): its file in
`tooling/`. How the interpreter is built, or a choice about it: `prototype/`, in its
part. How the code is set up or checked: `development/`. The earlier drafts: `drafts/`. How other
shells and languages do a thing: `reference/`.

## Writing rules

- **Say "the owner".** Never refer to the owner as he, she, they or it.
- **No history.** A doc states how things are or should be, never "was / now / fixed in / renamed from". Git
  keeps the past; the earlier drafts are described in `drafts/`. A spec file's Change history is the one
  place for what changed.
- **Plain.** As simple and plain as it can be without losing core information or becoming ambiguous; no
  explanation that is not needed. A long file is fine when it is plain.
- **Explain what is new.** New syntax or a feature no spec covers gets a short explanation when it is not
  commonly known: what it is for, in plain words, and which languages have it. Long enough to give the main
  idea and its purpose, never so long that it feels heavy.
- **Decisions first.** A doc that holds decisions states them first and plainly, so they read alone; reasons
  and discussion come after. A reader never has to go through a discussion to learn what was decided.
- **One home per fact.** Link instead of repeating.
- **Comparisons: syntax and features.** A comparison in `reference/` holds the syntax and the features, side
  by side. Anything beyond that (behaviour, traps, notes) goes in one section after them, apart.
- **Names over numbers.** Refer to a file or a section by its name.
