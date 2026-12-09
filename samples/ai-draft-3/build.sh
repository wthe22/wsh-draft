# Build the web front end and the server, then pack both into one zip.
#
#   wsh build.sh
#   wsh build.sh --release

# Build the app and pack it.
fn main(
    release: bool = false,               # an optimised build
) {
    set start = $(datetime)
    set profile = $[if $release { "release" } else { "debug" }]

    set tmp = $(mktemp -d)               # a new empty folder
    defer rm -r $tmp                     # runs when main ends, even when a step below fails

    echo Building the web front end
    cd web {                             # the block runs in web/, then the script is back where it was
        npm ci >n
        npm run build
    }

    echo $"Building the server ({profile})"
    set env.RUSTFLAGS = "-D warnings"    # every program run after this sees it
    set flags = $[if $release { ["--release"] } else { [] }]
    cargo build $flags                   # a list gives one argument per item; an empty list gives none

    copy -r web/dist $tmp.join("static")
    copy $"target/{profile}/server.exe" $tmp
    git rev-parse --short HEAD > $tmp.join("VERSION")

    mkdir -p dist
    set zip = $"dist/app-{profile}.zip"
    tar -a -cf $zip -C $tmp .            # Windows tar makes a zip with -a
    set took = $[$(datetime) - $start]
    echo $"Built {zip} in {took.seconds}s"
}

# wsh build.sh --release
#   Building the web front end
#   ...
#   Building the server (release)
#   ...
#   Built dist/app-release.zip in 48s
