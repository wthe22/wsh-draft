# Samples

The owner's samples, unchanged: the scripts from `wsh3/samples/` (outside this repository, under
`D:\workspace\software\`), and the Excel functions page from the owner's spec pages. They are written in the
syntax of the earlier drafts, not of the spec; what they show is written up by subject in
[drafts by subject](../docs/drafts/subjects.md).

| File | Date | Holds |
|---|---|---|
| `excel.md` | 2026-07 | Formula functions and formula examples |
| `argparse-v1.sh` | 2026-03 | How a script declares its arguments |
| `wip/*.sh` | | The owner's latest samples, work in progress: setting up a Python venv (`py-setup.sh`), structs for orders read from CSV (`read-csv.sh`) |
| `v1/*.sh` | 2026-01 | An old design, outdated. wsh programs: a calendar menu (`calendar.sh`), colour contrast ratios (`ccratio.sh`), a Minecraft server manager (`mcsm.sh`), an INI parser (`ini_parse.sh`), packing records (`packing.sh`), variables (`basic.sh`), loops and functions (`blocks.sh`), and an overview of the whole language (`wsh-spec.sh`) |
| `v1/*.bat`, `v1/ccratio.py` | | The same programs in Batch and Python, to compare |
| `v1/sample.py`, `v1/dummy.py` | | Short Python programs |

[`scratchpad/`](scratchpad/README.md): sample code tried while designing; nothing in it is decided.

`ai-draft-N/`: the agent's drafts improving on `wip/`, one folder per draft, written at the owner's
request; nothing in them is decided. [Draft 1](ai-draft-1/README.md) follows the
[ideas](../docs/spec/ideas/README.md); [draft 2](ai-draft-2/README.md) has its rules in its README;
[draft 3](ai-draft-3/README.md) adds use cases in draft 2's syntax.

How a draft is made (the owner, 2026-12-10), unless the owner says otherwise for that draft:

- The agent may change the owner's decisions, even rejected ideas, where it finds something better, and
  settles the draft's open choices itself, each with a short reason.
- The draft's README says what changed: from the owner's decisions, and from the draft before.
- New syntax and features are explained as [Writing rules](../docs/README.md#writing-rules) says: what they
  are for and which languages have them.
- When the owner asks for a draft that follows all the rules, such as "follow all rules and draft this
  syntax", the draft keeps every decision of the owner and changes none.
- A new draft the owner asks for gets a new folder, `ai-draft-N/`; a fix to a draft goes in its own folder.
- Every commit that changes a draft is pushed right away, so the owner can read it anywhere.

`review/`: cases set aside for the owner to review, such as where commands and expressions meet
(`commands-meet-expressions.md`); nothing in it is decided.

Not copied: the `.tok` and `.ast` files in `wsh3/samples/v1/`, token and syntax-tree dumps made by the `wtok`
experiments.
