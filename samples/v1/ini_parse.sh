

fn ini_parse {
    set action = ${args.1}
    set target_file = ${args.2}
    set target_section = ${args.3}
    set target_key = ${args.4}
    cd ${TMP}

    # not? boolean logic
    if (! ${target_file} path exist) {
        1>&2 echo $"{FN}: "
    }
}



fn main {
    set
}
