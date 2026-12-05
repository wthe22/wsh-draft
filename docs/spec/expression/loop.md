# Loop

`loop`, `break` and `continue`.

## Spec

Nothing decided yet.

## Discussion

### In the earlier drafts

`loop { … }` with `break` and `continue` (`blocks.sh`, `calendar.sh`, `mcsm.sh`, `wsh-spec.sh`):

```
loop {
    if (${num} > ${max}) {
        break
    }
    echo $"{loops}: {num}"
    set loops += 1
    set num += num
}
```

The owner's [match](match.md) example also writes `continue` inside an arm.
