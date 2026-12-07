# Trying the owner's lean of 2026-12-07: the core is grammar and expressions, commands stay words.
# Nothing here is decided. Rules assumed for this try only:
#   - A line starting with set, if, for, loop, match, fn or return is grammar. The parts that hold a value
#     are expressions, with no $[ ]: set n = $n * 2.
#   - A line starting with $ is an expression, such as a call made for its effect.
#   - Any other line is a command: words. Values go in with $name, $name.method(), $"…", $[ … ] and $( … ).
#   - $( … ) runs a command; for a program it gives .stdout, .stderr and .exit_code (as in wip/py-setup.sh).
#   - Names of functions and methods (path, glob, read_csv, size, to_int) and named arguments are made up.
# "seam:" marks a place that reads awkward or out of place.


# ---- 1. Run programs and glue them (from wip/py-setup.sh) ------------------------------------------

fn python_version() -> str | none {             # seam: | is "or" in a type, a pipe on a command line
    set out = $(python --version)
    if $out.exit_code != 0 { return none }
    set [name, version] = $out.stdout.split()
    return $version
}

set version = $python_version()
if $version == none {
    echo error: Python not found
    exit 1
}

if !$(path .venv).exists() {                    # seam: a command run only to get a value. Or is path a
    python -m venv .venv                        #       function, $path(".venv").exists()? Which built-ins
}                                               #       are commands and which are functions is learnt by heart

if $(git diff --quiet).exit_code != 0 {         # seam: "did the program succeed" needs $( ) and .exit_code;
    echo You have uncommitted changes           #       bash writes: if ! git diff --quiet
}

pip install -e . || {                           # seam: || after a command means "if it failed" ...
    echo error: install failed
    exit 2
}
set either = $a || $b                           #       ... and "or" between two values


# ---- 2. Files and folders --------------------------------------------------------------------------

set big = 10 * 1024 * 1024
for file in $(glob logs/*.log) {                # * is a pattern in a command ...
    if $file.size() > $big {                    # ... > compares in an expression ...
        mv $file archive/                       # ... / is part of a path in a command
        echo Moved $file, $[$file.size() / 1024] kB     # seam: the same division needs no $[ ] after set,
    }                                                   #       and needs it in a command
}
echo $count >e                                  # seam: > sends output in a command (the drafts' >e) ...
if $count > 0 { echo some }                     #       ... and compares in a condition
rm *.tmp                                        # seam: * is a pattern here ...
set area = $w * $h                              #       ... and multiplies here


# ---- 3. Data: lists, maps, records (from wip/read-csv.sh) ------------------------------------------

set fruits = [apple banana coconut]             # seam: decided: bare words in a list are text. In an
                                                #       expression, apple reads like a name
set offsets = [1 -2]                            # seam: decided: two items. As an expression: [-1]
set date = 2026-06-29                           # seam: as an expression, 2026 - 6 - 29 = 1991

set units = {kg: 1000 g: 1}                     # seam: kg is text before :, and a value after it reads
set weight = {value: 5 unit: kg}                #       like a name

struct OrderItem {
    field id: str
    field qty: int
}

set items = [
    OrderItem{id: "A1", qty: 2}                 # as in read-csv.sh; the spec makes one with $OrderItem( )
    OrderItem{id: "B7", qty: 1}
]
set items = [$OrderItem("A1", 2), $OrderItem("B7", 1)]    # the spec's form
set around = [$n - 1 $n $n + 1]                 # seam: spaces separate items: three items, or seven?

set rows = $read_csv("orders.csv")              # a wsh function: $f( ), with quoted text
set count = 0
for item in $items {
    if $item.qty == 0 { skip }
    set count += $item.qty                      # reads well: a formula after set
}
set ids = for item in $items { $item.id }       # reads well: for gives a value, no $[ ]


# ---- 4. Text ---------------------------------------------------------------------------------------

set words = "Hello World".split()               # a method, not | str split
echo $words.len() words                         # 2 words
echo Hello, $name!                              # a command: words and values mixed, no quotes
set greeting = Hello, $name!                    # seam: the same text after set: an error, or text?
set greeting = $"Hello, {name}!"                #       written as an expression

set subject = $(git log -1 --format=%s).stdout.trim()    # seam: a program's text into a value is long
set commits = $(git log --oneline).stdout.lines()
git log --oneline | grep fix                    # programs piped: words, as in a shell
echo $commits.join("\n") | sort                 # seam: a value into a program needs echo first;
$commits.join("\n") | sort                      #       or may a line starting with $ go on with a pipe?


# ---- 5. A console menu ----------------------------------------------------------------------------

fn main() {
    loop {
        clear
        echo 1. Show the monthly calendar
        echo 2. Calculate a date difference
        echo 0. Exit
        echo -n "Choice: "
        set choice = $(input)                   # seam: $(input) gives the line, $(python --version) gives
        match $choice {                         #       .stdout: what $( ) gives depends on the command
            "0" => { return },
            "1" => { $calendar_menu() },        # seam: the script's own function: $f(), never written
            "2" => { $diff_menu() },            #       calendar_menu like a command
            _ => { echo Unknown choice },
        }
    }
}

fn input_year() -> int {
    loop {
        echo -n "Year: "
        set year = $(input).to_int()            # seam: does a failed to_int() stop the script, or give
        if $year < 1970 || $year > 2099 {       #       none, as py-setup.sh's `|| return none`?
            echo Invalid year
            skip
        }
        return $year
    }
}


# ---- 6. A command-line tool -----------------------------------------------------------------------

fn backup(world: str, dry_run: bool = false) {
    echo Backing up $world
}

$backup("survival", dry_run: true)              # seam: inside the script, a function is an expression ...
backup survival --dry-run                       #       ... while its users type it as a command. Can one
                                                #       function be both?
sleep $[$seconds * 1000]                        # seam: a built-in command with a computed argument;
$sleep($seconds * 1000)                         #       as a function it reads better. Which one is it?


# ---- 7. One-liners at a prompt ---------------------------------------------------------------------

ls -l
for f in $(glob *.txt) { echo $f }
$items.len()                                    # an expression at the prompt shows its value?
2 + 2                                           # seam: a command line: runs a program named 2.
echo $[2 + 2]                                   #       Using the prompt as a calculator needs a form
run $editor notes.txt                           # a program named by a variable needs run (anything.sh)


# ---- 8. Computation: formulas (from excel.md) ------------------------------------------------------

set price = 12.50
set qty = 3
set total = $price * $qty * (1 + $tax)          # reads well
set label = if $total > 100 { "big" } else { "small" }    # reads well
set grade = match $score {
    90..100 => "A",
    80..90 => "B",
    _ => "C",
}
