
fn reddit-post {
    set --const argspec = $(argparse --name "reddit"
        --flags {
            "help": "help [h|help]",
            "version": "flag [|version]",
            "verbose": "count [v|verbose]",
            "age_male": "store [mM|] AGE",
            "age_female": "store [fF|] AGE",
        }
        --mutually-exclusive {
            "gender": ["age_male" "age_female"]
        }
        --positionals ["title" "username"]
        --remainder "text"
    )
    set args = $(echo $argspec | argparse parse -- ${args})
}
reddit-post "Question" anon -M 26 "Am I wrong?"

fn dd {
    set --const argspec = $!(argparse --name dd
        --kv {
            "input_file": "store [|if] FILE",
            "output_file": "store [|of] FILE",
            "block_size": "store [|bs] BYTES",
            "count": "store [|count] N",
            "skip": "store [|skip iseek] N",
            "seek": "store [|seek oseek] N",
            "status": "store [|status] STATUS",
        }
    )
    set args = $(echo $argspec | argparse parse -- ${args})

    match $args.status {
        "none" => echo "suppress everything but error messages",
        "noxfer" => echo "suppress the final transfer statistics",
        "progress" => echo "show periodic transfer statistics",
        _ => echo "invalid status"
    }
}
dd if=/dev/sda of=/dev/sdb bs=4M status=progress

fn ping {
    set args = $!(argparse --kv-sep " ="
        --flags {
            "audible_ping": "toggle opt [a|]",
            "count": "store opt [c|] count",
            "interval": "store opt [i|] wait",
            "interface": "store opt [I|] interface_address",
            "timeout": "store opt [W|] timeout",
        }
    )
    set args = $(echo $argspec | argparse parse -- ${args})
}

fn pacman {
    set argspec = $!(argparse spec --name pacman
        --flags {
            "help": "help opt [h|help]",
            "version": "flag [V|version]",

            # Operations
            "database": "subcommand [D|database]",
            "query": "subcommand [Q|query]",
            "remove": "subcommand [R|remove]",
            "sync": "subcommand [S|sync]",
            "deptest": "subcommand [T|deptest]",
            "upgrade": "subcommand [U|upgrade]",
            "files": "subcommand [F|files]",

            "must_confirm": "flag [|confirm]",
            "no_confirm": "flag [|noconfirm]",
        }
        --mutually-exclusive {
            "confirm": ["must_confirm" "no_confirm"]
        }
        --group-subcommands-as "operation"
    )
    set args = $(echo $argspec | argparse parse -- ${args})
}

fn ping {
    set argspec = $!(argparse spec --name ping
        --flags {
            "audible_ping": "flag [a|]",
            "count": "store [c|] count",
            "interval": "store [i|] interval",
            "interface": "store [I|] interface_address",
            "timeout": "store [W|] timeout",
        }
        --positionals ["destination"]
    )
    set args = $(echo $argspec | argparse parse -- ${args})
}
