# A command-line tool: the script's arguments are main's parameters, and --help is made from them.
#
#   wsh backup.sh survival creative --keep 3 --dry-run
#   wsh backup.sh survival --format tar

enum Archive { zip, tar }

# Back up worlds into archives, keeping only the newest few of each.
fn main(
    worlds: list[str],           # world folders under worlds/
    keep: int = 5,               # archives to keep for each world
    format: Archive = zip,       # archive format
    dry_run: bool = false,       # show what would be done; change nothing
) {
    for world in $worlds {
        backup $world --keep $keep --format $format --dry-run=$dry_run
    }
}

fn backup(world: str, keep: int = 5, format: Archive = zip, dry_run: bool = false) {
    set src = $(path worlds).join($world)
    if $[not $src.exists()] {
        fail $"no world named '{world}' in worlds/"
    }

    set stamp = $(datetime).format("%Y-%m-%d_%H%M")
    set file = $(path backups).join($"{world}_{stamp}.{format}")
    if $dry_run {
        echo Would create $file
    } else {
        echo Creating $file
        mkdir -p backups
        match $format {
            zip => tar -a -cf $file -C worlds $world,     # Windows tar makes a zip with -a
            tar => tar -cf $file -C worlds $world,
        }
    }

    # The names sort by date: all but the newest $keep go.
    set files = $(glob $"backups/{world}_*.{format}").sort()
    for old in $files[0:-$keep] {
        if $dry_run {
            echo Would remove $old
            skip
        }
        echo Removing $old
        rm $old
    }
}

# wsh backup.sh --help
#
#   Back up worlds into archives, keeping only the newest few of each.
#
#   Usage: backup.sh WORLDS... [--keep INT] [--format zip|tar] [--dry-run]
#
#   Arguments:
#     WORLDS...           world folders under worlds/
#
#   Options:
#     --keep INT          archives to keep for each world (default: 5)
#     --format zip|tar    archive format (default: zip)
#     --dry-run           show what would be done; change nothing
#     --help              show this help
#
# wsh backup.sh survival --keep many
#   error: --keep: 'many' is not an int
#
# wsh backup.sh survival --format rar
#   error: --format: 'rar' is not an Archive: zip, tar
#
# wsh backup.sh nether
#   error: no world named 'nether' in worlds/
