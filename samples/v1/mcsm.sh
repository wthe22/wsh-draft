
fn metadata {
    set ${args.1} = {
        name: mcsm,
        version: 0.1,
        authors: none,
        licence: none,
        description: Minecraft Server Manager,
        release_date: 2025-07-25,
        dependencies: [ini_parse, input_path],
    }
}

fn config {
    call config.default
    call config.preference
}

fn config.default {
    set java.min_memory = 1024
    set java.max_memory = 2048
    set world_dir = worlds/
    set tmp_dir = $"{tmp}/{SOFTWARE.name}"
}

fn config.preference {
    ...
}

fn main --local {
    if ${args.1} == "-h" or ${args.1} == "--help" {
        call doc.help
        exit
    }
}

fn load_config {
    set server = {
        vanilla: {
            name: Vanilla,
            patterns: [server.jar],
        },
    }
    set selected_server = ${server.vanilla.patterns.1}
}

fn main_menu {
    loop {
        clear
        echo $"{SOFTWARE.description} {SOFTWARE.version}"
        echo
        echo $"Name   : {server_motd}"
        echo $"Server : {selected_server}"
        echo $"World  : {selected_world}"
        echo
        echo 1. Start server
        echo 2. Select server
        echo 3. Select world
        echo 4. Edit server name
        echo
        echo 0. Exit
        echo
        echo What do you want to do?
        set user_input = $(read)
        echo
        case ${user_input} {
            0 => return
            1 => call start_server
            2 => call select_server
            3 => call select_world
            4 => call edit_motd
            5 => call initialize_settings
        }
    }
}

fn start_server {
    clear
    echo $"Name   : {server_motd}"
    echo $"Server : {selected_server}"
    echo $"World  : {selected_world}"
    echo
    if (${selected_server} path -e) {
        java -Xmx${java.max_memory}M -Xms${java.min_memory}M -jar ${selected_server} nogui
    } else {
        1>&2 echo Server not found
    }
    echo
    pause
    return 0
}

fn select_server {
    clear
    for s in [$..{server:keys}] {
        for f in [$..(glob ${server.{s}.patterns})] {
            echo $"{f:~nx} ({server.{s}.name})"
        }
    }
    echo
    set selected_server = $(
        call input_path --file --exist --optional \
            --message "Input server filename (Enter nothing to cancel): "
    ) || return 2
    return 0
}

fn select_world {
    clear
    if (! ${world_dir} path -e) {
        mkdir ${world_dir}
    }
    for f in [$..(glob -d $"{world_dir}*")] {
        echo ${f:~nx}
    }
    echo
    set user_input = $(
        call input_path --directory --optional --base-dir ${world_dir} \
            --message "Input world name (Enter nothing to cancel): "
    ) || return 2
    set user_input = ${user_input:~nx}
    echo
    call ini_parse set user_input "server.properties" "" "level-name"
    call ini_parse get user_input "server.properties" "" "level-name"
    if （${user_input} != ${select_world}） {
        1>&2 echo Edit failed
        pause
        return 3
    }
    return 0
}

fn edit_motd {
    clear
    echo $"Old name   : {server_motd}"
    echo
    echo Enter new name (Enter nothing to cancel):
    set user_input = $(read)
    echo
    if (${user_input} == "") return 0
    call ini_parse set user_input "server.properties" "" "motd"
    call ini_parse get user_input "server.properties" "" "motd"
    if （${user_input} != ${select_world}） {
        1>&2 echo Edit failed
        pause
        return 3
    }
    return 0
}
