# Environment

What a script reads of the world it runs in: `$env`, `$args`, `$sh`. Dates and times:
[datetime](../commands/datetime.md).

## Usage

```
$env.NAME         An environment variable, as the OS has it; can be changed
$args             The arguments of the script, or of the function it is read in
$args.0           The first argument
$sh.OS_NAME       The name of the OS the script runs on
$sh.OS_VERSION    The version of the OS
```

### Details

- `$env` holds the environment variables exactly as the OS has them.
- `$env` can be read and changed. A change reaches the programs the script runs after it.
- `$args` holds only the arguments: the script's or the function's name is not in it.
- A name is under `$env` only where the OS has it *(inferred)*. Windows has `USERPROFILE`, `USERNAME` and
  `COMPUTERNAME` where Linux has `HOME` and `USER`; Linux passes `HOSTNAME` to programs only when it is
  exported, and names its temp folder `TMPDIR`, often not set.

## Examples

```
# run as: wsh greet.sh Ada Lin
echo $args.0          # Ada
echo $args.1          # Lin

echo $env.PATH        # /usr/local/bin:/usr/bin:/bin
```

## Notes

- `$args.0` is the first argument, not the script's name as bash's `$0` or C's `argv[0]`.
- `$env` is not the same on every OS: `$env.HOME` is not set on Windows *(inferred)*.

## Not decided

- Whether `$env.PATH` finds Windows's `Path`: Windows ignores case in environment names.
- The values of `$sh.OS_NAME` and `$sh.OS_VERSION`. The agent recommends `windows`, `linux` and `macos`, as
  Rust's `std::env::consts::OS`, with WSL as `linux`; and the version as the OS reports it (`10.0.26100`).
- Portable values for the home and temp folders, the user and the computer name.
- The rest of `$sh` in the owner's prototype: `SCRIPT_PATH`, `LAST_EXIT_CODE`, `PID`, `CONSOLE_WIDTH`,
  `CONSOLE_HEIGHT`, `CONSOLE_BUFFER_LINES`; and whether all of `$sh` is read-only.

## Change history

- **2026-12-06:** `$env` as the OS has it, read and write; `$args`, from `$args.0`; `$sh.OS_NAME` and
  `$sh.OS_VERSION`.
- **Earlier drafts:** special variables in `wsh-spec.sh` and the samples
  ([drafts](../../drafts/subjects.md#variables)).

## Design principles

- **`$env` is the OS's.** wsh adds nothing to it and renames nothing.
- **`$args` holds only the arguments**, so going through `$args` never meets the name.

## Future ideas

- `$sh.FN_NAME`, the name of the function it is read in (the owner).

## Rejected ideas

| Idea | Why not |
|---|---|
| `$env` read-only (the owner's prototype asked) | A script must be able to give the programs it runs a variable, such as `JAVA_HOME` |
| `$sh.OS`, the OS's name only, as Rust's `std::env::consts::OS` and Go's `GOOS` | The name and the version: `$sh.OS_NAME`, `$sh.OS_VERSION` (the owner) |
| `$args.0` the name and `$args.1` the first argument (the owner's prototype), as in C, bash, Python and Rust | Going through `$args` would start with the name, Python's `sys.argv[1:]` trap; and `$sh.SCRIPT_PATH` has it |
