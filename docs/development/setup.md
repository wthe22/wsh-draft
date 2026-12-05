# Setup

How to set the project up and keep it building. Commands run in git-bash from the repository root.

## Prerequisites

| Tool | Version used | Check |
|---|---|---|
| Rust (rustup, stable, `x86_64-pc-windows-msvc`) | rustc 1.98.0 | `rustc --version` |
| Cargo, with clippy and rustfmt | 1.98.0 | `cargo --version` |
| Git for Windows (git-bash) | — | runs `tools/*` |

No `rust-toolchain.toml`: a pinned toolchain file makes rustup download a separate toolchain.
`rust-version = "1.98"` in `Cargo.toml` only declares the minimum.

## The repository

```
.agent/             the agent's own notes; not in git
Cargo.toml          workspace: members crates/*, shared package fields, lint levels
clippy.toml         lint thresholds of the code rules
crates/proto/       package wsh-proto: the agent's prototype
crates/wsh/         package wsh: the owner's code
docs/               spec/, tooling/, design/, prototype/, development/, reference/, drafts/ (docs/README.md)
samples/            the owner's samples; scratchpad/ for trying code
tools/              check, check-size
```

**One repository, two crates.** The prototype and the owner's code live side by side, so a part can be
read in one and retyped in the other, and both share one history. They are separate crates, not two
modules of one, because:

- each builds and is checked alone: unfinished code in one never stops the other compiling, and
  `tools/check wsh-proto` checks the prototype only;
- the owner's code cannot reach into the prototype by accident: it uses a piece of it only by adding
  `wsh-proto` to its own `[dependencies]`, in plain sight;
- when the prototype has served, deleting `crates/proto/` removes it whole.

Crates are created by hand (no `cargo new`, so no nested git repository). Each member takes `version`,
`edition`, `rust-version` and `publish` from `[workspace.package]` and its lints from `[workspace.lints]`
(`[lints] workspace = true`). `Cargo.lock` is committed. `target/` and `tmp/` are gitignored; `tmp/` is
scratch.

## Commands

| Command | Does |
|---|---|
| `cargo build` | Builds both crates |
| `cargo check -p wsh-proto` | Compiles one crate quickly, while working |
| `cargo test -p wsh-proto` | Runs one crate's tests |
| `tools/check [package…]` | The checks below, for every crate or the named packages |

## Checks

Before every commit, `tools/check` with the package the change touches (or none, for every crate):

1. `cargo fmt --check`: rustfmt's default layout, no configuration.
2. `cargo clippy --all-targets -- -D warnings`: every warning fails, including the two limits of the code
   rules set in `Cargo.toml` and `clippy.toml` (more than five parameters, cognitive complexity over 25).
3. `cargo test`.
4. `tools/check-size`: no Rust file over 800 lines (production lines in `src/`, all lines in `tests/`).

Work is not done until they pass.
