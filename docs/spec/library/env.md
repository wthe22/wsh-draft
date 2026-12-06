# Environment

What a script reads of the world it runs in: `$env`, `$sh`, `$args`. Dates and times:
[datetime](../commands/datetime.md).

## Spec

**Source:** the owner, 2026-12-06: the scratchpad prototype (`sample-draft.sh`) and the owner's answers on it.

- `$env` holds the environment variables, as the OS has them: `$env.PATH`.
- `$env` can be read and changed. A change reaches the programs the script runs after it.
- `$args` holds the arguments, of the script or of the function it is read in. `$args.0` is the first
  argument; the script's or function's name is not in `$args`.
- `$sh.OS_NAME` and `$sh.OS_VERSION`: the name and the version of the OS the script runs on.

## Notes

> **Inferred:** a name is under `$env` only where the OS has it. Windows has `USERPROFILE`, `USERNAME` and
> `COMPUTERNAME` where Linux has `HOME` and `USER`; Linux passes `HOSTNAME` to programs only when it is
> exported, and names its temp folder `TMPDIR`, often not set.

> **Not decided:** Windows ignores case in environment names, and its path variable is named `Path`: whether
> `$env.PATH` finds it there.

> **Not decided:** the values of `$sh.OS_NAME` and `$sh.OS_VERSION`. The agent recommended `windows`,
> `linux` and `macos`, as Rust's `std::env::consts::OS`, with WSL as `linux`; and the version as the OS
> reports it (`10.0.26100`).

> **Not decided:** portable values for the home and temp folders, the user and the computer name, which
> `$env` does not give on every platform.

## Discussion

### Verdicts

| Proposal | Verdict | Day | Reason |
|---|---|---|---|
| `$env` read-only (the owner's prototype asked) | rejected | 2026-12-06 | A script must be able to give the programs it runs a variable, such as `JAVA_HOME`: read and write (the owner) |
| `$env` holds exactly what the OS has | accepted | 2026-12-06 | The owner prefers it. Weighed: the names differ per platform (Windows `USERPROFILE`, Linux `HOME`) |
| `$sh.OS`, the OS's name only, as Rust's `std::env::consts::OS` and Go's `GOOS` | rejected | 2026-12-06 | `$sh.OS_NAME` and `$sh.OS_VERSION` (the owner). Weighed: scripts branch on the name nearly always; the family, the architecture and the distribution were also offered |
| `$args.0` the script's or function's name, `$args.1` the first argument (the owner's prototype), as in C, bash, Python and Rust | rejected | 2026-12-06 | `for a in $args` would start with the name, Python's `sys.argv[1:]` trap, and repeat `$sh.SCRIPT_PATH`. `$args.0` is the first argument, as PowerShell's `$args` and Ruby's `ARGV` (the agent's proposal; it makes sense, the owner) |

### Open

- **`$sh.FN_NAME`**, the name of the function it is read in (the owner's idea, 2026-12-06).

### The owner's prototype

`sample-draft.sh` (2026-12-06) also lists, under `$sh` ("shell specific?", "everything under this key is also
read only?"): `SCRIPT_PATH`, `LAST_EXIT_CODE`, `PID`, `CONSOLE_WIDTH`, `CONSOLE_HEIGHT`,
`CONSOLE_BUFFER_LINES`. Raised in chat: the console's size changes when its window is resized, as the time
does; `CONSOLE_BUFFER_LINES` exists only in the Windows console; `LAST_EXIT_CODE` belongs with running
programs.

### In the earlier drafts

The special variables of `wsh-spec.sh` and the samples: [variables](../core/variables.md#in-the-earlier-drafts).
