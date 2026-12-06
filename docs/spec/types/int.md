# Integers

Integer literals: bases, separators, leading zeros.

## Usage

The owner's TLDR:

- Whole numbers, hexadecimal (`0x`), octal (`0o`), binary (`0b`)
- Positive, negative, zero
- Supports underscore separator (e.g. `1_000_000`, `11_22_000`)
- Leading zeros are ignored (e.g. `010` is treated as `10`)

## Examples

```
set n = 1_000_000       # 1000000
set mask = 0b1010       # 10
set color = 0xFF        # 255
set mode = 0o17         # 15
set code = 010          # 10
set debt = -5           # -5
```

## Notes

- `010` is 10, not 8 as in C and bash: octal needs `0o`.

## Not decided

- The size of an integer: the v2 code holds 64 bits.
- A thousands separator with a comma, `sell: 28,500`, appears in a wconf sample.

## Change history

- **2026-07-05:** the owner's integer page.
- **Earlier drafts:** `90`, `999_999_999`, `0x1F`, `0o17`, `0b1010`, `-5`; the owner's lexer reads
  `2026-06-29` as the number `2026` and the word `-06-29` ([drafts](../../drafts/subjects.md#integers)).
