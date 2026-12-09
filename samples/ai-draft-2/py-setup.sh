# Set up a Python venv for this project, then install the project into it.
# The owner's wip/py-setup.sh, written for draft 2: `$` is the only switch (README.md).
#
#   wsh py-setup.sh                  # Python 3.14 in .venv
#   wsh py-setup.sh --py 3.13

# Set up a venv and install this project into it.
fn main(
    py: ver = "3.14",        # Python version for the venv: quoted, as 3.14 alone is a float
    dir: path = .venv,       # where the venv goes
) {
    setup_venv $dir $py      # the script's own function, called like any command
    echo Installing dependencies
    pip install -e .
    echo Done
}

fn setup_venv(dir: path, py: ver) {
    set found = $(installed_pythons)
    echo Available Python versions: $found.join(", ")
    if $[not $found.contains($py)] {
        fail $"Python {py} not found"
    }

    if $[not $dir.exists()] {
        make_venv $dir $py
    }
    activate_venv $dir

    # A venv moved here from another folder still points there: make it again.
    if $[$env.VIRTUAL_ENV != $dir.abspath()] {
        echo $"warning: the venv was made in '{env.VIRTUAL_ENV}'" >e
        echo $"Removing old venv: '{dir}'"
        rm -r $dir                   # a failed remove stops here: no check needed after it
        make_venv $dir $py
        activate_venv $dir
    }

    set venv_py = $(python_version)
    echo $"Venv Python version: '{venv_py}'"
    if $[$venv_py[major, minor] != $py[major, minor]] {     # major, minor: no $, so the keys' names
        echo $"warning: the venv has Python {venv_py}, wanted {py}" >e
    }

    set pip_dir = $(pip_path)
    echo $"Current pip path: '{pip_dir}'"

    echo Upgrading pip
    python -m pip install --upgrade pip
}

fn make_venv(dir: path, py: ver) {
    echo $"Creating venv: '{dir}'"
    run $"python{py}" -m venv $dir || fail --code 2 "create venv failed"
}

fn activate_venv(dir: path) {
    echo $"Activating venv: '{dir}'"
    # Assumed, as in wip: activating changes this script's environment.
    run $dir.join("Scripts", "activate") || fail --code 3 "activate venv failed"
}

# The Python versions pymanager has installed.
fn installed_pythons() -> list[ver] {
    set lines = $(pymanager list).lines().skip(1)     # the first line is a header
    return $[for line in $lines {
        $(ver $line.split_first().first())
    }]
}

# The version of the python first on PATH, from "Python 3.14.0".
fn python_version() -> ver {
    set [_, version] = $(python --version).split()
    return $(ver $version)
}

# Where pip runs from, from "pip 25.3 from C:\...\site-packages\pip (python 3.14)".
fn pip_path() -> path {
    set [_, _, _, rest] = $(pip --version).split_first(3)
    set [where, _, _] = $rest.split_last(2)
    return $(path $where)
}
