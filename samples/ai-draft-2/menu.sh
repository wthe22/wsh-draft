# A console menu: days between two dates, and a month's calendar.
# Checked input: ask again until the answer fits.

fn main() {
    loop {
        clear
        echo 1. Days between two dates
        echo 2. A month's calendar
        echo 0. Exit (or Ctrl+C)             # ( ) has no $: it is text
        echo -n "Choice: "
        match $(input) {
            "1" => days_between,
            "2" => show_month,
            "0" => return,
            _ => echo Unknown choice,
        }
        echo -n "Press Enter..."
        input                                # a command line: its value is dropped
    }
}

# Ask until the answer is a whole number from min to max.
fn ask_int(prompt: str, min: int = 0, max: int = 9999) -> int {
    loop {
        echo -n $"{prompt} ({min}-{max}): "
        set n = $(int $(input)) || {
            echo "  Not a whole number."
            skip
        }
        if $[$n < $min or $n > $max] {
            echo $"  Must be from {min} to {max}."
            skip
        }
        return $n
    }
}

# Ask until the answer is a date.
fn ask_date(prompt: str) -> date {
    loop {
        echo -n $"{prompt} (YYYY-MM-DD): "
        set day = $(date $(input)) || {
            echo $"  {err.message}"          # 2026-02-30 is not a date: February 2026 has 28 days
            skip
        }
        return $day
    }
}

fn days_between() {
    set from = $(ask_date From)
    set to = $(ask_date To)
    set gap = $[$to - $from]                 # date - date: a duration
    echo $"{gap.days} days"
}

fn show_month() {
    set year = $(ask_int Year --min 1970 --max 2099)
    set month = $(ask_int Month --min 1 --max 12)
    set first = $(date $"{year}-{month:02}-01")

    echo $first.format("%B %Y")
    echo "Mo Tu We Th Fr Sa Su"
    set line = $["   " * ($first.weekday() - 1)]       # weekday(): 1 is Monday
    for day in $[1..$first.days_in_month()] {
        set line += $"{day:>2} "
        if $[$line.len() == 21] {
            echo $line.trim_end()
            set line = ""
        }
    }
    if $[$line != ""] {
        echo $line.trim_end()
    }
}

# December 2026
# Mo Tu We Th Fr Sa Su
#     1  2  3  4  5  6
#  7  8  9 10 11 12 13
# ...
