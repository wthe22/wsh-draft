# Count the errors in a log by kind, most common first.
#
#   wsh logstats.sh app.log
#   wsh logstats.sh app.log --top 5 --copy
#
# The log's lines look like:
#   2026-12-09 10:41:07 ERROR db: connection refused
#   2026-12-09 10:41:09 INFO http: GET /health 200

# Count a log's errors by kind.
fn main(
    file: path,                          # the log to read
    top: int = 10,                       # how many kinds to show
    copy: bool = false,                  # also copy the table to the clipboard
) {
    set counts: map[str, int] = {}
    set total = 0
    for line in $file.read().lines() {
        set parts = $line.split_first(3)                     # date, time, level, the rest
        if $[$parts.len() < 4 or $parts[2] != ERROR] {       # ERROR has no $: it is text
            skip
        }
        set kind = $parts[3].split_first(1, ":")[0]          # db, from "db: connection refused"
        set counts[$kind] = $[$counts.get($kind, 0) + 1]     # get: 0 when the key is not there yet
        set total += 1
    }
    if $[$total == 0] {
        echo No errors in $file
        return
    }

    set ranked = $counts.sort_by_value().reverse()[0:+$top]  # a map keeps the order it is given
    set table = $[for [kind, n] in $ranked {
        set share = $[$n / $total * 100]
        $"{kind:<10} {n:>5} {share:>5.1f}%"
    }]
    echo $"{total} errors of {counts.len()} kinds"
    echo $table.join("\n")
    if $copy {
        $table | clip                    # a value sent into a program: a list goes one line per item
    }
}

# wsh logstats.sh app.log
#   42 errors of 3 kinds
#   db            30  71.4%
#   auth           9  21.4%
#   http           3   7.1%
