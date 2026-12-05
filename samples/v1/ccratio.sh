
set colors = {
    0: [0,  0,  0],
    1: [0, 0, 128],
    2: [0, 128, 0],
    3: [0, 128, 128],
    4: [128, 0, 0],
    5: [128, 0, 128],
    6: [128, 128, 0],
    7: [192, 192, 192],
    8: [128, 128, 128],
    9: [0, 0, 255],
    A: [0, 255, 0],
    B: [0, 255, 255],
    C: [255, 0, 0],
    D: [255, 0, 255],
    E: [255, 255, 0],
    F: [255, 255, 255],
}

fn main {
    echo Input minimum contrast ratio:
    set min_value = $(read)

    set luminance = {}
    for c in [$..{colors:keys}] {
        set $"luminance.{c}" = $(call calc_luminance ${colors.{c}})
    }

    for bg in [$..{colors:keys}] {
        echo -c $"{bg}{fg}" $"[{fg}] Contrast: {contrast_ratio}"
        for fg in [$..{colors:keys}] {
            set contrast_ratio = $(call contrast ${luminance.{bg}} ${luminance.{fg}})
            if ${contrast_ratio} >= ${min_value} {
                echo -c $"{bg}{fg}" $"[{fg}] Contrast: {contrast_ratio:.3f}"
            }
        }
    }
}

fn calc_luminance {
    set r = ${args.0}
    set g = ${args.1}
    set b = ${args.2}
    for color in [r g b] {
        set ${color} /= 255
        if ${color} <= 0.03928 {
            set ${color} /= 12.92
        } else {
            set ${color} = $[(({color} + 0.055) / 1.055) ^ 2.4]
        }
    }
    echo $[0.2126*{r} + 0.7152*{g} + 0.0722*{b}]
    return 0
}

fn contrast {
    set lum1 = ${args.0}
    set lum2 = ${args.1}
    set val1 = $[({lum1} + 0.05) / ({lum2} + 0.05)]
    set val2 = $[({lum2} + 0.05) / ({lum1} + 0.05)]
    if ${val1} > ${val2} {
        echo ${val1}
    } else {
        echo ${val2}
    }
}

fn color_print {
    set bg_hex = ${args.0}
    set fg_hex = ${args.1}
    set bg_code = {
        0: 40, 1: 44, 2: 42, 3: 46,
        4: 41, 5: 45, 6: 43, 7: 47,
        8: 100, 9: 104, A: 102, B: 106,
        C: 101, D: 105, E: 103, F: 107,
    }
    set fg_code = {
        0: 30, 1: 34, 2: 32, 3: 36,
        4: 31, 5: 35, 6: 33, 7: 37,
        8: 90, 9: 94, A: 92, B: 96,
        C: 91, D: 95, E: 93, F: 97,
    }
    set bg_num = ${bg_code.{bg_hex}}
    set fg_num = ${fg_code.{fg_hex}}
    echo -e $"\e[{bg_num};{fg_num}m"
}
