
fn specs() {
    # command is run with the same context, no fork
    # any code in that block will affect the current context
    # all output is captured
    set output = $(your command here)
    echo $output.exit_code
    echo $output.stdout
    echo $output.stderr

    set text = """
        Hello
        World
    """
    set lines = $text.lines()
    echo $lines
    $lines.skip(1) # .skip(<N>) remove <N> elements from the start of the list
    echo $lines

    # lines starting with $ will not be executed as commands
    run <external command here> [args]

    # redirect output to stdout/stderr
    somecmd >e # stdout to stderr
    somecmd >n # stdout to null
    somecmd e>o # stderr to stdout
    somecmd e>n # stderr to null
    somecmd o+e>n # stdout+stderr to null
}

fn pymanager_list_versions() -> list[str] | none {
    set output = $(pymanager list || return none)
    set entries = $output.stdout.lines().skip(1)
    set versions = []
    for line in $entries {
        set v = $line.split_first()[0]
        $versions.append(v)
    }
    return $versions
}

fn python_get_version() -> str | none {
    set text = $(python --version || return none).stdout
    set [python, version] = $text.split() || return none
    return $version
}

fn pip_get_path() -> str | none {
    set text = $(pip --version || return none).stdout
    set [pip, pip_version, from, path_and_py_version] = $text.split_first(3) || return none
    set [path, python, py_version] = $path_and_py_version.split_last(2) || return none
    return $path
}


fn setup_venv(venv_dir: str, python_version: str) {
    set python_executable = $"python{python_version}"

    set versions = $pymanager_list_versions()
    echo Available Python versions: $versions.join(", ")

    if !$versions.contains($python_version) {
        echo error: Python $python_version not found >e
        exit 1
    }

    if !$(path venv_dir).exists() {
        echo $"Creating venv: '{venv_dir}'"
        run $python_executable -m venv $venv_dir || {
            echo error: create venv failed >e
            exit 2
        }
    }

    echo $"Activating venv: '{venv_dir}'"
    run $"{venv_dir}/Scripts/activate" || {
        echo error: activate venv failed >e
        exit 3
    }

    if $VIRTUAL_ENV != $(path venv_dir).abspath() {
        echo warning: venv abspath changed from: "!VIRTUAL_ENV!" >e
        echo Removing old venv: "!venv_dir!"
        rmdir /s /q $venv_dir
        if $(path venv_dir).exists() {
            echo error: remove venv failed >e
            exit 4
        }

        echo $"Creating new venv: '{venv_dir}'"
        run $PYTHON_EXECUTABLE -m venv $venv_dir || {
            echo error: create venv failed >e
            exit 2
        }
        echo $"Activating venv: '{venv_dir}'"
        run $"{venv_dir}/Scripts/activate" || {
            echo error: activate venv failed >e
            exit 3
        }
    }

    set venv_py_version = $python_get_version()
    echo $"Venv Python version: '{venv_py_version}'"
    set ver = $venv_py_version.split(.)
    if $"{ver[0]}.{ver[1]}" != $python_version {
        echo warning: venv Python version mismatch: $venv_py_version vs $python_version
    }

    set current_pip_path = $pip_get_path()
    echo $"Current pip path: '{current_pip_path}'"

    echo Upgrading pip
    python -m pip install --upgrade pip

}

fn main {
    $setup_venv(".venv", "3.14")

    echo Installing dependencies
    pip install -e .

    echo Done
}
