# AI draft

The agent's improved version of the owner's latest draft (`../wip/`), written at the owner's request on
2026-12-08. Nothing here is decided. The rules these samples follow: [ideas](../../docs/spec/ideas/README.md).

| File | Job | From |
|---|---|---|
| `py-setup.sh` | Run programs, check versions, set up a Python venv | `wip/py-setup.sh` |
| `orders.sh` | Structs and data: items sold and totals | `wip/read-csv.sh` |
| `backup.sh` | A command-line tool: arguments and `--help` from `main` | — |
| `menu.sh` | A console menu with checked input | `v1/calendar.sh` |
| `contrast.sh` | Computation: formulas and functions that give values | `v1/ccratio.sh` |
| `ini.sh` | Text: reading and parsing a file | `v1/ini_parse.sh` |
| `prompt.sh` | One-liners at the prompt | — |

Made up for these samples, not designed: the builtins `rm`, `mkdir`, `glob`, `clear`, `csv`, `json`;
`$(datetime)` giving now; and methods beyond the spec and wip, such as `.read()`, `.size()`, `.join()` on a
path, `.format()`, `.weekday()`, `.days_in_month()`, `.sort()`, `.sum()`.
