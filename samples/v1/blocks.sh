fn factorial {
    set n = ${args.1}
    if (n == 0) {
        return 1
    } else {
        return $[{n} * $(factorial $[{n} - 1])]
    }
}

fn double_it_until {
    set num = ${args.1}
    set max = ${args.2}
    set loops = 0
    loop {
        if (${num} > ${max}) {
            break
        }
        echo $"{loops}: {num}"
        set loops += 1
        set num += num
    }
}

double_it_until 1 100

# Command substitution in fstring is unsupported
set f5 = $(factorial 5)
echo $"Factorial of 5 is {f5}"
