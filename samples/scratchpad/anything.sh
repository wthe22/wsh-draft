
set n = ${name.}
set result = $[
    for name in $items {
        if !$name.contains("ball") { skip }
        $name
    }
]

# ${}
# $"" text formatting
# $[ ] expression blocks
# $( ) command substitution


if $name == "James" {
    echo "Hello, James!"
}

# Text formatting
echo $"Hello, {name}!"

# Command substitution
echo $(date "%Y-%m-%d")

# Expression substitution
echo $[2**10]

# Expression block
set value = ${
    set a = 1
    set b = 1
    loop 10 {
        set a = $a + $b
        set b = $a
    }
    $a
}

set random_list = ${ loop 3 { $random.int(1, 100) } }


# Python:         {i: random.randint(1, 100) for i in range(3)}
set random_map = ${map(for i in 1..3 {[$i, $random.int(1, 100)]})}
