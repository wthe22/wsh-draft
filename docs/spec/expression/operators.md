# Operators

Math, comparison, logic and bitwise operators, and path tests. String operators:
[string](../types/string.md#string-operations).

## Spec

Nothing decided yet.

## Discussion

### In the earlier drafts

**Conditions** (`wsh-spec.sh`): `== != < > <= >=`, grouping `( )`, `! && ||`, and path tests. Dates and
numbers compare: `if (${date1} < date2)`, `if (${num} < 0)`.

**Calculations:** `$[{a} + 1 - 2 * 3 / (4 - 3)]`: numbers, `( )`, variables, and operators. Math:
`+ - * / % **`; bitwise: `<< >> & ^ | ~`. The owner's lexer allows `+ - * / % ^` inside `$[ ]`.

**The drafts disagree:**

- **Powers and xor:** `wsh-spec.sh` lists `**` as the power and `^` as bitwise xor, then writes
  `$[2 ^ 10]`; `ccratio.sh` uses `^` as the power (`^ 2.4`); `set` lists `^=`. The Excel sample writes
  `pow(b, x)`.
- **Logic words:** `! && ||` (`wsh-spec.sh`), and `or` (`mcsm.sh`:
  `if ${args.1} == "-h" or ${args.1} == "--help"`).

**Path tests** follow bash's letters: `if (${file} path -e)`, `if (! ${world_dir} path -e)`. The list: `-a -e`
exists, `-f` regular file, `-d` directory, `-h -L` symbolic link, `-r -w -x` readable, writable, executable,
`-s` non-empty, `-b -c -p -S` device, pipe, socket, `-g -u -k -G -O -N -t` modes and owners, and between two
files `-nt` newer, `-of` older (bash: `-ot`; probably a slip), `-ef` the same file.
