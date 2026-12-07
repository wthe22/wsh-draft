# Where commands and expressions meet: the cases that read awkward or out of place (2026-12-07).
# From samples/scratchpad/expressions-and-commands.sh. Nothing here is decided. Rules assumed:
#   - A line starting with set, if, for, loop, match, fn or return is grammar. The parts that hold a value
#     are expressions, with no $[ ]: set kb = $size / 1024 (turned down on 2026-12-06, assumed for the try).
#   - A line starting with $ is an expression, such as a call made for its effect.
#   - Any other line is a command: words. Values go in with $name, $name.method(), $"…", $[ … ] and $( … ).
#   - $( … ) runs a command; for a program it gives .stdout, .stderr and .exit_code (as in wip/py-setup.sh).
#   - Names of functions and methods (path, size, to_int) and named arguments are made up.


# ---- Two ways to call -------------------------------------------------------------------------------

# Programs and built-in commands take words; the script's own functions take $f( ).
pip install -e .                                # a program
clear                                           # a built-in command
$setup_venv(".venv", "3.14")                    # the script's own function (wip/py-setup.sh)

# Which built-ins are commands and which are functions is learnt by heart.
if !$(path .venv).exists() {                    # path as a command, run inside $( ) to get a value
    python -m venv .venv
}
if !$path(".venv").exists() {                   # path as a function
    python -m venv .venv
}

sleep $[$seconds * 1000]                        # sleep as a command, with a computed argument
$sleep($seconds * 1000)                         # sleep as a function reads better

# Inside the script a function is an expression; the script's users type it as a command.
fn backup(world: str, dry_run: bool = false) {
    echo Backing up $world
}
$backup("survival", dry_run: true)              # inside the script
backup survival --dry-run                       # what a user of the script types: can one function be both?

# A menu calls the script's own functions, never written like the commands around them.
match $choice {
    "1" => { $calendar_menu() },
    "2" => { $diff_menu() },
    _ => { echo Unknown choice },
}


# ---- Crossing between commands and expressions ------------------------------------------------------

# A program's success in a condition needs $( ) and .exit_code.
if $(git diff --quiet).exit_code != 0 {
    echo You have uncommitted changes
}
# bash: if ! git diff --quiet; then echo You have uncommitted changes; fi

# A program's text as a value is long.
set subject = $(git log -1 --format=%s).stdout.trim()
set commits = $(git log --oneline).stdout.lines()

# What $( ) gives depends on the command.
set choice = $(input)                           # the line typed
set out = $(python --version)                   # .stdout, .stderr, .exit_code

# The same formula is written two ways, depending on where it is.
set kb = $size / 1024                           # after set: an expression
echo Moved $file, $[$size / 1024] kB            # in a command: needs $[ ]

# A value into a program.
echo $commits.join("\n") | sort                 # needs echo first
$commits.join("\n") | sort                      # or may a line starting with $ go on with a pipe?

# At a prompt.
2 + 2                                           # a command: runs a program named 2
echo $[2 + 2]                                   # using the prompt as a calculator needs a form
