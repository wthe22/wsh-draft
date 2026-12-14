use wsh2::argparse::{ArgMap, Flag, Group, Pos, Spec, Subcommand};

struct Profile {
    gender: String,
    age: u8,
    name: Option<String>,
    upvotes: u64,
    text: String,
    help: bool,
}

fn get_reddit_spec() -> Spec {
    Spec {
        program_name: "reddit".into(),
        flags: vec![
            Flag::help("help", &['h'], &["help"]).desc("Display this help message"),
            Flag::flag("version", &[], &["version"]).desc("Display the version"),
            Flag::count("verbose", &['v'], &["verbose"]).desc("Enable verbose mode"),
            Flag::flag("male", &['m', 'M'], &["male"]).desc("Specify male gender"),
            Flag::flag("female", &['f', 'F'], &["female"]).desc("Specify female gender"),
            Flag::store("age", &['a'], &["age"], "N").desc("Specify age"),
        ],
        groups: vec![Group::mutually_exclusive("gender", &["male", "female"])],
        positionals: vec![
            Pos::new("title").desc("Title of the post"),
            Pos::new("username").desc("Author"),
        ],
        remainder: Some(Pos::new("text").desc("Text of the post")),
        ..Default::default()
    }
}

fn get_apt_spec() -> Spec {
    Spec {
        program_name: "apt-get".into(),
        flags: vec![
            Flag::help("help", &['h'], &["help"]).desc("Display this help message"),
            Flag::flag("simulate", &['s'], &["simulate", "dry-run"])
                .desc("No action; perform a simulation of events"),
        ],
        positionals: vec![
            Pos::new("title").desc("Title of the post"),
            Pos::new("username").desc("Author"),
        ],
        remainder: Some(Pos::new("text").desc("Text of the post")),
        ..Default::default()
    }
}

fn get_pacman_spec() -> Spec {
    // https://man.archlinux.org/man/pacman.8

    // Transaction Options (-S -R -U)
    let transaction_options = vec![
        Flag::flag("no_deps", &['d'], &["nodeps"]),
        Flag::flag("no_progress_bar", &[], &["noprogressbar"]),
        Flag::flag("print_only", &['p'], &["print"]),
    ];
    // Upgrade Options (-S -U)
    let upgrade_options = vec![
        Flag::flag("download_only", &['w'], &["downloadonly"]),
        Flag::flag("ignore", &[], &["ignore"]),
    ];

    Spec {
        program_name: "pacman".into(),
        flags: vec![
            Flag::flag("verbose", &['v'], &["verbose"]),
            Flag::flag("arch", &[], &["arch"]),
            Flag::flag("color", &[], &["color"]),
            Flag::flag("config", &[], &["config"]),
            Flag::flag("debug", &[], &["debug"]),
            Flag::flag("log_file", &[], &["logfile"]),
            Flag::flag("no_confirm", &[], &["noconfirm"]),
            Flag::flag("cancel_no_confirm", &[], &["confirm"]),
            Flag::subcommand("database", &['D'], &["database"]),
            Flag::subcommand("query", &['Q'], &["query"]),
            Flag::subcommand("remove", &['R'], &["remove"]),
            Flag::subcommand("sync", &['S'], &["sync"]),
            Flag::subcommand("deptest", &['T'], &["deptest"]),
            Flag::subcommand("upgrade", &['U'], &["upgrade"]),
            Flag::subcommand("files", &['F'], &["files"]),
            Flag::flag("version", &['V'], &["version"]),
            Flag::help("help", &['h'], &["help"]),
        ],
        groups: vec![Group::subcommands("operation")],
        subcommands: vec![
            Subcommand {
                trigger_on: "database".into(),
                flags: vec![
                    Flag::flag("check", &['k'], &["check"]),
                    Flag::flag("quiet", &['q'], &["quiet"]),
                ],
                ..Default::default()
            },
            Subcommand {
                trigger_on: "query".into(),
                flags: vec![
                    Flag::flag("changelog", &['c'], &["changelog"]),
                    Flag::flag("deps_only", &['d'], &["deps"]),
                    Flag::flag("explicit_only", &['e'], &["explicit"]),
                    Flag::flag("list_files", &['l'], &["list"]),
                    Flag::flag("is_file", &['p'], &["file"]),
                    Flag::flag("quiet", &['q'], &["quiet"]),
                    Flag::flag("search_local", &['s'], &["search"]),
                    Flag::flag("upgrades", &['u'], &["upgrades"]),
                ],
                ..Default::default()
            },
            Subcommand {
                trigger_on: "remove".into(),
                flags: [
                    vec![
                        Flag::flag("cascade", &['c'], &["cascade"]),
                        Flag::flag("recursive", &['s'], &["recursive"]),
                        Flag::flag("unneeded", &['u'], &["unneeded"]),
                    ],
                    transaction_options.clone(),
                ]
                .concat(),
                ..Default::default()
            },
            Subcommand {
                trigger_on: "sync".into(),
                flags: [
                    vec![
                        Flag::flag("clean", &['c'], &["clean"]),
                        Flag::flag("info", &['i'], &["info"]),
                        Flag::flag("list", &['l'], &["list"]),
                        Flag::flag("search", &['s'], &["search"]),
                        Flag::flag("sysupgrade", &['u'], &["sysupgrade"]),
                        Flag::flag("refresh", &['y'], &["refresh"]),
                    ],
                    transaction_options.clone(),
                    upgrade_options.clone(),
                ]
                .concat(),
                ..Default::default()
            },
            Subcommand {
                trigger_on: "upgrade".into(),
                flags: [transaction_options.clone(), upgrade_options.clone()].concat(),
                ..Default::default()
            },
            Subcommand {
                trigger_on: "files".into(),
                flags: [
                    vec![
                        Flag::flag("refresh", &['y'], &["refresh"]),
                        Flag::flag("list", &['l'], &["list"]),
                        Flag::flag("regex_query", &['x'], &["regex"]),
                        Flag::flag("quiet", &['q'], &["quiet"]),
                    ],
                    transaction_options.clone(),
                    upgrade_options.clone(),
                ]
                .concat(),
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

#[test]
fn test_generate_spec() {
    let spec = get_reddit_spec();
    let arg_map = ArgMap::from_spec(&spec);
    print!("{arg_map:?}");
    let spec = get_pacman_spec();
    print!("{spec:?}");
    let spec = get_apt_spec();
    print!("{spec:?}");
}
