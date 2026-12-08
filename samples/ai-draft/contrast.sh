# Computation: which pairs of the 16 console colours are readable together (WCAG contrast ratio).
# The owner's v1/ccratio.sh, rewritten with the ideas in docs/spec/ideas/.
#
#   wsh contrast.sh --min-ratio 7

# The 16 console colours by their echo digit. The map's type reads the keys 0 to F as text.
set colors: map[str, list[int]] = {
    0: [0, 0, 0],        1: [0, 0, 128],      2: [0, 128, 0],      3: [0, 128, 128],
    4: [128, 0, 0],      5: [128, 0, 128],    6: [128, 128, 0],    7: [192, 192, 192],
    8: [128, 128, 128],  9: [0, 0, 255],      A: [0, 255, 0],      B: [0, 255, 255],
    C: [255, 0, 0],      D: [255, 0, 255],    E: [255, 255, 0],    F: [255, 255, 255],
}

# Relative luminance of a colour: 0 for black to 1 for white.
fn luminance(rgb: list[int]) -> float {
    set [r, g, b] = for c in $rgb {
        set c = $c / 255                         # / always gives a float
        if $c <= 0.03928 { $c / 12.92 } else { (($c + 0.055) / 1.055) ** 2.4 }
    }
    0.2126 * $r + 0.7152 * $g + 0.0722 * $b      # the last line is the function's value
}

# Contrast ratio of two luminances: 1 (none) to 21 (black on white).
fn contrast(a: float, b: float) -> float {
    set [hi, lo] = if $a > $b { [$a, $b] } else { [$b, $a] }
    ($hi + 0.05) / ($lo + 0.05)
}

# Show each colour pair whose contrast ratio is at least min_ratio.
fn main(min_ratio: float = 4.5) {
    set lum: map[str, float] = {}
    for [digit, rgb] in $colors {
        set lum[$digit] = $(luminance $rgb)
    }

    for [bg, _] in $colors {
        for [fg, _] in $colors {
            set ratio = $(contrast $lum[$bg] $lum[$fg])
            if $ratio < $min_ratio {
                echo -n "      "
                skip
            }
            echo -n --bg $bg --fg $fg $" {ratio:4.1f} "
        }
        echo
    }
}
