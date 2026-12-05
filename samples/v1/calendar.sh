

fn main {
    loop {
        clear
        echo 1. Show monthly calendar
        echo 2. Calculate date and time difference
        echo
        echo 0. Exit
        echo
        echo What do you want to do?
        set user_input = $(read)
        if ${user_input} == 0 return 0
        if ${user_input} == 1 call calendar_menu
        if ${user_input} == 2 call calc_diff_menu
    }
}


fn calendar_menu {
    loop {
        call input_year
        call input_month

    }
}

fn input_year {
    loop {
        clear
        echo Today is ${date +%Y-%m-%d}
        echo Enter year:
        set year = $(read)
        if ${year} == "" echo Invalid year && continue
        if ${year} < 1970 echo Invalid year && continue
        if ${year} > 2099 echo Invalid year && continue
        return ${year}
    }
}

fn input_month {
    echo Enter month:
    set month = $(read)
    if ${month} == "" echo Invalid month && continue
    if ${month} < 1 echo Invalid month && continue
    if ${month} > 12 echo Invalid month && continue
    return ${month}
}
