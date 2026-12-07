# Running another script, bringing in its names, and layers, across languages

How shells and programming languages run another script, bring in its variables, functions and environment,
and add a layer of them that can be removed again in one step (Nushell's overlays). Activating a Python
virtual environment (venv) is the example throughout.

Marked *(tested)*: run on Windows with cmd.exe, Windows PowerShell 5.1, bash 5.3 from Git for Windows,
Nushell 0.117, Python 3.15 and Node 26. The rest is from each language's or tool's documentation.

## Running and bringing in another file

| | New process: only its output comes back | Run in the caller: what it sets stays | Module: only the names it exports |
|---|---|---|---|
| Batch (cmd.exe) | `cmd /c x.bat` | `call x.bat` *(tested)* | no modules |
| bash | `bash x.sh` *(tested)* | `source x.sh`, `. x.sh` *(tested)* | no modules |
| zsh | `zsh x.zsh` | `source x.zsh`, `. x.zsh` | no modules; `autoload name` reads a function's file from `$fpath` on its first call |
| fish | `fish x.fish` | `source x.fish` | no modules; a function's file `functions/name.fish` is read on its first call |
| PowerShell | `powershell -File x.ps1`, `pwsh x.ps1` | `. .\x.ps1` *(tested)* | `Import-Module .\x.psm1`; `Export-ModuleMember` picks the names *(tested)* |
| Nushell | `nu x.nu` | `source x.nu` *(tested)* | `use x.nu` gives `x name`; `use x.nu *` gives `name`; `use x.nu [name]` *(tested)* |
| xonsh | `xonsh x.xsh` | `source x.xsh`; `source-bash x.sh` copies a bash file's environment, aliases and functions | Python `import` |

| | Path read | A command that changes the caller's environment and folder | Environment changes from a module |
|---|---|---|---|
| Batch | when the line runs | every `call :label`, unless it uses `setlocal` | no modules |
| bash, zsh, fish | when the line runs | every function | no modules |
| PowerShell | when the line runs | every function, for `$env:` and `Set-Location`; variables only with `$global:` or `$script:` *(tested)* | stay: `$env:` belongs to the whole process *(tested)* |
| Nushell | when the script is parsed: the path is a constant, and the file exists before the script starts *(tested)* | only `def --env`; a plain `def` drops its `$env` and `cd` changes when it returns *(tested)* | only from the module's `export-env { … }` block *(tested)* |

| | Run in a new process | Run in the caller | Module: only the names it exports |
|---|---|---|---|
| Python | `subprocess.run([...])` | `exec(open('x.py').read())` *(tested)*; `runpy.run_path('x.py')` gives its names as a dict *(tested)* | `import x`, `from x import name`; `from x import *` skips names starting with `_` *(tested)* |
| Ruby | `system('ruby', 'x.rb')` | `load 'x.rb'`: methods and constants stay, local variables do not | `require 'x'`, once per program |
| Perl | `system('perl', 'x.pl')` | `do 'x.pl'` | `use X`, `require X` |
| Lua | `os.execute('lua x.lua')` | `dofile('x.lua')`: globals stay | `require 'x'` gives the table the file returns |
| JavaScript | Node: `child_process.spawnSync(...)` | no form | `import { name } from './x.mjs'` gives only `export`ed names *(tested)* |
| Rust | `std::process::Command` | `include!("x.rs")` pastes the file when compiling | `mod x;`, `use x::name;` |
| C | `system("...")` | `#include "x.h"` pastes the file when compiling | no modules |

## Activating a Python venv

| | Activate | Deactivate |
|---|---|---|
| Batch | `call .venv\Scripts\activate.bat` *(tested)* | `call deactivate` *(tested)* |
| bash, zsh | `source .venv/bin/activate` *(tested)* | `deactivate`, a function the file defines *(tested)* |
| fish | `source .venv/bin/activate.fish` | `deactivate` |
| csh | `source .venv/bin/activate.csh` | `deactivate` |
| PowerShell | `.venv\Scripts\Activate.ps1`, no `.` needed *(tested)* | `deactivate` *(tested)* |
| Nushell | `overlay use .venv/bin/activate.nu` | `deactivate`: an alias for `overlay hide activate` |
| xonsh | `vox activate name` (xontrib-vox) | `vox deactivate` |
| Python | `exec(open(path).read(), {'__file__': path})` with `path` the venv's `bin/activate_this.py` | no form |

On Windows the folder is `Scripts`, elsewhere `bin`. Python's own `python -m venv` makes the files for Batch,
bash, fish and PowerShell, and csh outside Windows; not `activate.nu` *(tested: on Windows it makes
`activate`, `activate.bat`, `activate.fish`, `Activate.ps1`, `deactivate.bat`)*. virtualenv and uv also
make `activate.nu` and `activate_this.py`.

Without activating, in any shell:

```
.venv/bin/python -m pip install -e .       # .venv\Scripts\python on Windows
```

## Layers you can add and remove

A layer is a set of definitions and environment changes put on top of the current ones and taken off again
in one step, bringing back what was there before.

Nushell's overlays, all *(tested)*:

```nu
overlay use lib.nu                    # add the module as a layer named lib
overlay use lib.nu as tools           # the same layer, named tools
overlay use lib.nu --prefix           # its commands as `lib hello`
overlay new scratch                   # an empty layer: what is defined next goes into it
overlay list                          # the layers, the top one last
overlay hide lib                      # take off the layer: its commands, aliases and env changes
overlay hide lib --keep-custom        # keep what was defined while it was on top
overlay hide lib --keep-env [NAME]    # keep these environment variables
```

| | Add a layer | Take it off | What is taken off |
|---|---|---|---|
| Nushell | `overlay use x.nu`, `overlay new name` | `overlay hide name` | its commands, aliases, constants and env changes, and what was defined while it was on top *(tested)* |
| PowerShell | `Import-Module x.psm1`; `New-Module -ScriptBlock { … }` | `Remove-Module x` | its functions, aliases and variables; env changes only by its `OnRemove` block *(tested)* |
| venv's activate | `source .venv/bin/activate` | `deactivate` | `PATH`, the prompt and `PYTHONHOME`, restored from copies the file saved; one layer only |
| Environment Modules, Lmod | `module load python/3.12` | `module unload python`; `module purge` for all; `module swap a b` | what the module file set: unloading runs it backwards; many modules at once |
| conda | `conda activate name`; `conda activate --stack name` keeps the one below | `conda deactivate` | the environment's variables and `PATH` entries; `CONDA_SHLVL` counts the layers |
| direnv | entering a folder with an `.envrc` (after `direnv allow`) | leaving the folder | what `.envrc` set; `layout python` in it makes and activates a venv |
| mise | entering a folder with a `mise.toml` (after `mise activate`) | leaving the folder | its tools on `PATH` and its environment variables |
| Python | `ChainMap(base).new_child({...})` | `.parents` | a dict layer over others, for names the program looks up itself *(tested)* |

| | Start a new shell as the layer | Leave it |
|---|---|---|
| any shell | `bash`, `nu`, `pwsh` from the current one | `exit` |
| pipenv, Hatch | `pipenv shell`, `hatch shell` | `exit` |
| Poetry | `poetry shell` (poetry-plugin-shell); `poetry env activate` prints the activate command instead | `exit` |
| Nix | `nix develop`, `nix-shell` | `exit` |
| conda | `conda spawn name` (conda-spawn) | `exit` |

| | Changes for one command | Changes for one block |
|---|---|---|
| Batch | no form | `setlocal` … `endlocal` *(tested)* |
| bash, zsh | `NAME=v cmd` | `( … )` runs in a subshell *(tested)*; `local NAME` in a function |
| fish | `NAME=v cmd` (fish 3.1 and later) | `begin; set -lx NAME v; …; end` |
| PowerShell | no form | no form for `$env:`; variables in `& { … }` |
| Nushell | `NAME=v cmd` *(tested)*; `with-env {NAME: v} { cmd }` *(tested)* | `do { … }`: env and `cd` changes stay inside *(tested)*; `do --env { … }` keeps them *(tested)* |
| Elvish | `tmp E:NAME = v`, inside a function, until it returns | `with E:NAME = v { … }` (Elvish 0.21 and later) |
| xonsh | no form | `with ${...}.swap(NAME='v'):` |
| Python | `subprocess.run(cmd, env={**os.environ, 'NAME': 'v'})` | `with mock.patch.dict(os.environ, {'NAME': 'v'}):` *(tested)* |
| Lua | no form | `local _ENV = setmetatable({}, {__index = _G})`: globals set in the block go into the new table |
| Ruby | no form | `using M` (a refinement): the methods `M` changes, for the rest of the file |
| Python tools | `uv run cmd`, `poetry run cmd`, `pipenv run cmd`, `hatch run cmd` | no form |
| Other tools | `conda run -n name cmd`, `direnv exec dir cmd`, `mise exec -- cmd`, `nix shell nixpkgs#pkg -c cmd` | no form |

## Beyond syntax and features

- **Why each shell needs its own activate file.** Activating changes the running shell: it sets
  `VIRTUAL_ENV`, puts the venv's `bin` or `Scripts` folder first in `PATH`, changes the prompt and defines
  `deactivate`. A child process cannot change its parent's environment, so `bash -c 'source activate'` and
  `( source activate )` leave nothing behind *(tested)*. The file must be run in the caller, so it must be
  in the caller's language. A shell that cannot read bash brings in a bash file by running bash and copying
  the environment back: fish's `bass` plugin, xonsh's `source-bash`. Nushell has no built-in form: run
  `bash -c 'source x.sh && env -0'`, keep the variables that differ from bash's own, and `load-env` them
  *(tested)*. Functions and aliases are lost that way.
- **Nushell reads files when it parses.** `source`, `use` and `overlay use` read their file before the
  script's first line runs.
  - The path is a constant: `const p = 'x.nu'; source $p` works, `let p = …` is the error "Value is not a
    parse-time constant" *(tested)*.
  - A file the same script makes cannot be read: the error "sourced files need to be available before your
    script is run" *(tested)*. So making a venv and `overlay use` its `activate.nu` in one script fails;
    the script sets `VIRTUAL_ENV` and `PATH` itself, or calls the venv's `python`.
  - `source` keeps the file's `let` variables too *(tested)*. A `def` without `export` in a module cannot be
    called from outside *(tested)*.
- **Nushell overlays.**
  - A hidden overlay stays in `overlay list`, marked not active; `overlay use` again turns it back on
    *(tested)*.
  - An environment variable set in two layers: taking off the top one brings back the value from the one
    below *(tested)*.
  - `deactivate` in `activate.nu` is `overlay hide activate`, so after `overlay use activate.nu as venv` it
    no longer works; `overlay hide venv` does. virtualenv's `activate.nu` needs Nushell 0.106 or later.
- **PowerShell.**
  - `& .\x.ps1` runs in a child scope of the same process: its variables and functions are dropped, its
    `$env:` changes stay *(tested)*. So `Activate.ps1` works without `.`; it defines `deactivate` with
    `function global:` so it outlives the script *(tested)*.
  - `Remove-Module` does not undo `$env:` changes; the module's `OnRemove` block must *(tested)*.
  - Without `Export-ModuleMember`, a module exports every function and no variables or aliases.
- **Batch.** Run from a batch file without `call`, `activate.bat` never returns: the rest of the file does
  not run *(tested)*.
- **venv's activate.** It first deactivates any venv already active, so a second venv replaces the first.
  conda does the same unless `--stack` is given.
- **Python.** `runpy.run_path` leaves the caller's names untouched; `exec` puts the file's names into the
  caller's *(tested)*. `os.environ` belongs to the process, so a program needs no activation: it runs the
  venv's `python`, or sets `PATH` and `VIRTUAL_ENV` before starting a command.
- **direnv in Nushell.** A hook on `$env.config.hooks.env_change.PWD` runs
  `direnv export json | from json | default {} | load-env`. `PATH` comes back as text and needs turning into
  a list.
