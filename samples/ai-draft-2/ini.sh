# Text: read an INI file into a map of sections, then print one key.
# The job of the owner's v1/ini_parse.sh.
#
#   wsh ini.sh server.ini java max_memory

# Print one key of an INI file.
fn main(file: path, section: str, key: str) {
    set ini = $(read_ini $file)
    set value = $ini[$section][$key] || fail $"{file}: no key '{key}' in [{section}]"
    echo $value
}

# Sections by name; keys before the first [section] go under "".
fn read_ini(file: path) -> map[str, map[str, str]] {
    set ini = {"": {}}
    set section = ""
    set n = 0
    for line in $file.read().lines() {
        set n += 1
        set line = $line.trim()
        if $[$line == "" or $line.starts_with(";") or $line.starts_with("#")] {
            skip
        }
        if $[$line.starts_with("[") and $line.ends_with("]")] {
            set section = $line[1:-1].trim()
            set ini[$section] = {}
            skip
        }
        # No "=" leaves one part, which does not fit two names: that failure gets a better message.
        set [key, value] = $line.split_first(1, "=") || fail $"{file}:{n}: expected key = value"
        set ini[$section][$key.trim()] = $value.trim()
    }
    return $ini
}

# server.ini:
#   [java]
#   min_memory = 1024
#   max_memory = 2048
#
# wsh ini.sh server.ini java max_memory     ->  2048
# wsh ini.sh server.ini java path           ->  error: server.ini: no key 'path' in [java]
