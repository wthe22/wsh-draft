
const PROGRAM = {
    NAME: "Label Reader",
    VERSION: "0.1.0",
}


fn cli_commands() {
    clear_screen()
    clear_line()
    input()
}


fn menu_data_dir() -> str | none {
    clear_screen()
    print("{PROGRAM.NAME} {PROGRAM.VERSION}")
    print()
    print("0. Exit")
    print()
    loop {
        let user_input = input("Enter a folder: ")
        if user_input.exists() {
            return user_input
        } else if user_input == "0" {
            return none
        } else {
            print("Invalid folder")
        }
    }
}


fn menu_date(data_dir: str) -> str | none {
    clear_screen()
    print("{PROGRAM.NAME} {PROGRAM.VERSION}")
    print()
    print("Data folder: {data_dir}")
    print()
    print("0. Back")
    print()
    loop {
        let user_input = input("Select a date: ")
        let date_dir = data_dir.join_path(user_input)
        if date_dir.exists() {
            return date_dir
        } else if user_input == "0" {
            return none
        } else {
            print("That date does not exist")
        }
    }
}

fn menu_day(date_dir: str) -> str | none {
    clear_screen()
    print("{PROGRAM.NAME} {PROGRAM.VERSION}")
    print()
    print("Data folder: {date_dir}")
    print()
    print("1. View PDF infos")
    print("2. Search orders")
    print()
    print("0. Back")
    print()
    loop {
        let user_input = input("Select a day: ")
        if user_input == "0" {
            return none
        } else {

        }
    }
}


fn main() {
    let data_dir = none
    let date_dir = none
    loop {
        if data_dir == none {
            data_dir = menu_data_dir()
            if data_dir == none {
                break
            }
        }
        if date_dir == none {
            date_dir = menu_date(data_dir)
            if date_dir == none {
                data_dir = none
                skip
            }
        }
        menu_day(date_dir)
        date_dir = none
    }
    exit 0
}
