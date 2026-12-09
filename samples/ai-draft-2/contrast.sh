# Computation: which pairs of the 16 console colours are readable together (WCAG contrast ratio).
# The owner's v1/ccratio.sh, written for draft 2: every formula is in $[ ].
#
#   wsh contrast.sh --min-ratio 7

# The 16 console colours by their echo digit. The keys are quoted: 0 alone is a number, not text.
set palette: map[str, str] = {
    "0": "000000",  "1": "000080",  "2": "008000",  "3": "008080",
    "4": "800000",  "5": "800080",  "6": "808000",  "7": "C0C0C0",
    "8": "808080",  "9": "0000FF",  "A": "00FF00",  "B": "00FFFF",
    "C": "FF0000",  "D": "FF00FF",  "E": "FFFF00",  "F": "FFFFFF",
}

struct Color {
    field r: int
    field g: int
    field b: int

    # A type function, another way to make a Color: $Color.hex("FF8800")
    fn hex(text: str) -> Color {
        set [r, g, b] = $[for i in [0, 2, 4] {
            set digits = $text[$i:+2]
            $(int $"0x{digits}")                 # "0xFF" reads as an int: 255
        }]
        return {r: $r, g: $g, b: $b}
    }

    # Relative luminance: 0 for black to 1 for white.
    fn luminance(self) -> float {
        set [r, g, b] = $[for c in [$self.r, $self.g, $self.b] { $(linear $c) }]
        $[0.2126 * $r + 0.7152 * $g + 0.0722 * $b]       # the last line is the function's value
    }
}

# One channel, 0 to 255, as linear light: 0 to 1.
fn linear(c: int) -> float {
    set x = $[$c / 255]                          # / always gives a float
    if $[$x <= 0.03928] {
        return $[$x / 12.92]
    }
    return $[(($x + 0.055) / 1.055) ** 2.4]
}

# Contrast ratio of two luminances: 1 (none) to 21 (black on white).
fn contrast(a: float, b: float) -> float {
    set [hi, lo] = $[if $a > $b { [$a, $b] } else { [$b, $a] }]
    $[($hi + 0.05) / ($lo + 0.05)]
}

# Show each colour pair whose contrast ratio is at least min_ratio.
fn main(min_ratio: float = 4.5) {
    set lum: map[str, float] = {}
    for [digit, code] in $palette {
        set lum[$digit] = $Color.hex($code).luminance()
    }

    for [bg, _] in $palette {
        for [fg, _] in $palette {
            set ratio = $(contrast $lum[$bg] $lum[$fg])
            if $[$ratio < $min_ratio] {
                echo -n "      "
                skip
            }
            echo -n --bg $bg --fg $fg $" {ratio:4.1f} "
        }
        echo
    }
}
