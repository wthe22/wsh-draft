# Enum (idea)

```
enum Status { pending, paid, shipped, cancelled }

struct Order {
    field id: str
    field status: Status = pending
}

set o: Order = {id: O1, status: paid}
if $o.status == paid {
    echo Paid                                # Paid
}
set note = match $o.status {
    pending => "waiting for payment",
    paid => "to ship",
    shipped => "done",
    cancelled => "cancelled",
}
set s = $Status.shipped                      # no type known here: the type's name first
echo $s                                      # shipped
echo $Status.values()                        # [pending, paid, shipped, cancelled]
```

- An enum is a fixed set of names. Commas separate them, as in a list.
- Where the type is known, a value is written by its bare name: a field's default, a map read into a struct,
  a parameter, the other side of `==` and `!=`, a `match` pattern, data read from a file. Elsewhere it is
  `$Status.paid`.
- A name not in the set is an error, before running when written in the script:
  *payed is not a Status: pending, paid, shipped, cancelled*.
- A `match` on an enum covers every value or has `_`; leaving one out is an error before running, as in Rust
  and Swift.
- As a parameter, its values show in `--help` and nothing else is taken: `--format zip|tar`.
- In text it is its name: `$"{status}"` is `paid`. `$Status.values()` gives every value, in order.
- An enum can have methods and type functions, as a [struct](struct.md): `fn is_open(self) -> bool`.

## Why

- "One of a set" is the most common rule beyond a type, and a command-line tool gets its choices and their
  check for free.
- A bare name where the type is known, as Swift's `.paid` without the dot: no `Status.` repeated on every
  line.

## Open

- Values that hold data, as Rust's and Swift's enums: `enum Payment { cash, card(last4: str) }`.
- A fixed value for each name, as Python's `Enum`: `enum Exit { ok = 0, not_found = 1 }`.
- Whether values compare with `<` by their order.
