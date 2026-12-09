# A to-do list kept in a JSON file, with subcommands.
#
#   wsh todo.sh add "Buy milk" --due 2026-12-12
#   wsh todo.sh list
#   wsh todo.sh done 1

struct Task {
    field text: str
    field due: date | none = none        # none: no due date
    field done: bool = false
}

set file: path = todo.json               # top-level lines run first; every function can read $file

# Add a task.
fn main add(
    text: str,                           # what to do
    due: date | none = none,             # the day it is due
) {
    set tasks = $(load)
    $tasks.append({text: $text, due: $due})          # the map is made into a Task: the list's type is known
    save $tasks
    echo $"Added {tasks.len()}. {text}"
}

# Show the tasks, numbered from 1.
fn main list() {
    set tasks = $(load)
    if $[$tasks.len() == 0] {
        echo Nothing to do
        return
    }
    set today = $(date)
    for [n, task] in $tasks.enumerate(1) {
        set mark = $[if $task.done { "x" } else { " " }]
        set line = $"{n}. [{mark}] {task.text}"
        if $[$task.due != none] {
            set line += $" (due {task.due})"
        }
        if $[not $task.done and $task.due != none and $task.due < $today] {
            set line += " LATE"          # and stops at the first false: due is never none here
        }
        echo $line
    }
}

# Mark a task as done.
fn main done(
    n: int,                              # the task's number, as list shows it
) {
    set tasks = $(load)
    if $[$n < 1 or $n > $tasks.len()] {
        fail $"no task {n}: the list has {tasks.len()}"
    }
    set i = $[$n - 1]
    set tasks[$i].done = true
    save $tasks
    set task = $tasks[$i]
    echo $"Done: {task.text}"
}

# The saved tasks; none yet when the file does not exist.
fn load() -> list[Task] {
    if $[not $file.exists()] {
        return []
    }
    return $(json read $file)            # each item is checked against Task as it is read
}

fn save(tasks: list[Task]) {
    json write $file $tasks
}

# wsh todo.sh list
#   1. [x] Buy milk (due 2026-12-08)
#   2. [ ] Pay rent (due 2026-12-09) LATE
#   3. [ ] Call Ada
#
# wsh todo.sh --help
#   Usage: todo.sh COMMAND [ARGS]
#
#   Commands:
#     add     Add a task.
#     list    Show the tasks, numbered from 1.
#     done    Mark a task as done.
#
# wsh todo.sh add --help
#   Add a task.
#
#   Usage: todo.sh add TEXT [--due DATE]
#
#   Arguments:
#     TEXT          what to do
#
#   Options:
#     --due DATE    the day it is due
#
# wsh todo.sh done 7
#   error: no task 7: the list has 3
