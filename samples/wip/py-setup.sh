
fn specs() {
    # Command substitution
    # - command is run with the same context, no fork, no subshell
    # - any code in that block will affect the current context
    # - return type depends on the command

    # for result of external commands, the return value is the stdout
    echo $(your command here)

    set text = """
        Hello
        World
    """
    set lines = $text.lines()
    echo $lines
    $lines.skip(1) # .skip(<N>) returns a list with N elements removed from the front
    echo $lines

    # lines starting with $ will not be executed as commands
    # to dynamically run an external command, use `run`
    run <external command here> [args]

    # redirect output to stdout/stderr
    somecmd >e # stdout to stderr
    somecmd >n # stdout to null
    somecmd e>o # stderr to stdout
    somecmd e>n # stderr to null
    somecmd o+e>n # stdout+stderr to null

    # if error happens, code will stop and return to the caller until
    # the error is handled by || or the script exits
    set output = $(pymanager list) || return none

    # do nothing / noop
    ignore

    # possible idea for list/map/struct syntax?
    set person = { name: "John Wick", age: 30 }
    echo $person[name, age] # [John Wick, 30]
    echo $person.name[0, -1] # "Jk"
    echo $person.name[0:+4] # "John"
    echo $person.name[2:-2] # "hn Wi"
}

fn pymanager_list_versions() -> list[ver] {
    set output = $(pymanager list)
    set entries = $output.lines().skip(1)
    set versions = []
    for line in $entries {
        set v = $(ver $line.split_first().first())
        $versions.append($v)
    }
    return $versions
}

fn python_get_version() -> ver {
    set text = $(python --version)
    set [python, version] = $text.split()
    return $(ver $version)
}

fn pip_get_path() -> path {
    set text = $(pip --version)
    set [pip, pip_version, from, path_and_py_version] = $text.split_first(3)
    set [path, python, py_version] = $path_and_py_version.split_last(2)
    return $(path $path)
}


fn setup_venv(venv_dir: path, py_version: ver) {
    set python_cmd = $"python{py_version}"

    set versions = $(pymanager_list_versions)
    echo Available Python versions: $versions.join(", ")

    if not $versions.contains($py_version) {
        echo error: Python $py_version not found >e
        exit 1
    }

    if not $venv_dir.exists() {
        echo $"Creating venv: '{venv_dir}'"
        run $python_cmd -m venv $venv_dir || {
            echo error: create venv failed >e
            exit 2
        }
    }

    echo $"Activating venv: '{venv_dir}'"
    # assume script can get venv activated
    run $"{venv_dir}/Scripts/activate" || {
        echo error: activate venv failed >e
        exit 3
    }

    if $VIRTUAL_ENV != $venv_dir.abspath() {
        echo $"warning: venv abspath changed from: '{VIRTUAL_ENV}'" >e
        echo $"Removing old venv: '{venv_dir}'"
        rmdir /s /q $venv_dir
        if $venv_dir.exists() {
            echo error: remove venv failed >e
            exit 4
        }

        echo $"Creating new venv: '{venv_dir}'"
        run $python_cmd -m venv $venv_dir || {
            echo error: create venv failed >e
            exit 2
        }
        echo $"Activating venv: '{venv_dir}'"
        run $"{venv_dir}/Scripts/activate" || {
            echo error: activate venv failed >e
            exit 3
        }
    }

    set venv_py_version = $(python_get_version)
    echo $"Venv Python version: '{venv_py_version}'"
    if $venv_py_version[major, minor] != $py_version[major, minor] {
        echo $"warning: venv Python version mismatch: '{venv_py_version}' vs '{py_version}'"
    }

    set current_pip_path = $(pip_get_path)
    echo $"Current pip path: '{current_pip_path}'"

    echo Upgrading pip
    python -m pip install --upgrade pip
}

fn main {
    setup_venv .venv "3.14"

    echo Installing dependencies
    pip install -e .

    echo Done
}
