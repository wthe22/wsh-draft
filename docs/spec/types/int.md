# Integers

Integer literals: bases, separators, leading zeros.

## Spec

**Source:** the owner's integer page (2026-07-05).

### TLDR
- Whole numbers, hexadecimal (`0x`), octal (`0o`), binary (`0b`)
- Positive, negative, zero
- Supports underscore separator (e.g. `1_000_000`, `11_22_000`)
- Leading zeros are ignored (e.g. `010` is treated as `10`)

## Discussion

### In the earlier drafts

**Written** (`dtypes.ini`, `testing.ini`): `90`, `999_999_999`, `0x1F`, `0o17`, `0b1010`, `-5`.

**The owner's lexer** reads a number as a digit followed by digits, one `.`, and `_` (not at its end). When it
fails, the same characters are read again as a word: `2026-06-29` is the number `2026` and the word
`-06-29`.

**The v2 code** holds an integer in 64 bits ([engine](../../drafts/engine.md#data-types-v2)).

A thousands separator with a comma, `sell: 28,500`, appears in a wconf sample
([formats](../../drafts/formats.md#schemas)).
