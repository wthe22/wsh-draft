# A command-line tool: the script's arguments are main's parameters, and --help is made from them.
#
#   wsh backup.sh survival creative --keep 3 --dry-run

# Back up worlds into zips, keeping only the newest few of each.
fn main(
    worlds: list[str],           # world folders under worlds/
    keep: int = 5,               # zips to keep for each world
    dry_run: bool = false,       # show what would be done; change nothing
) {
    for world in $worlds {
        backup $world --keep $keep --dry-run=$dry_run
    }
}

fn backup(world: str, keep: int = 5, dry_run: bool = false) {
    set src = $(path worlds).join($world)
    if not $src.exists() {
        fail $"no world named '{world}' in worlds/"
    }

    set stamp = $(datetime).format("%Y-%m-%d_%H%M")
    set zip = $(path backups).join($"{world}_{stamp}.zip")
    if $dry_run {
        echo Would create $zip
    } else {
        echo Creating $zip
        mkdir -p backups
        tar -a -cf $zip -C worlds $world          # Windows tar makes a zip with -a
    }

    # The names sort by date: all but the newest $keep go.
    set zips = $(glob $"backups/{world}_*.zip").sort()
    for old in $zips[0:-$keep] {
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
#   Back up worlds into zips, keeping only the newest few of each.
#
#   Usage: backup.sh WORLDS... [--keep INT] [--dry-run]
#
#   Arguments:
#     WORLDS...     world folders under worlds/
#
#   Options:
#     --keep INT    zips to keep for each world (default: 5)
#     --dry-run     show what would be done; change nothing
#     --help        show this help
#
# wsh backup.sh survival --keep many
#   error: --keep: 'many' is not an int
#
# wsh backup.sh nether
#   error: no world named 'nether' in worlds/
