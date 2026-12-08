# Errors (idea)

```
cmd || HANDLER                Handle cmd's failure
set x = VALUE || FALLBACK     Use another value when VALUE fails
fail [--code N] MESSAGE       Fail on purpose; the code is 1 by default
ignore                        Do nothing (wip)
```

- A failure stops the function and passes to its caller, up to the script, which prints `error: MESSAGE` to
  stderr and exits with the code (wip).
- What fails: a program's exit status other than 0, a builtin's failure, a conversion (`$(int abc)`), a
  missing key or index, names that do not fit the parts (`set [a, b] = [1]`), and `fail`.
- `||` after a command or an expression handles its failure. The handler is read as a line: a statement
  (`return none`, `skip`), a command (`exit 2`, `fail …`, `ignore`), a block, or in `set`, a value.
- In the handler, `$err` is the failure: `$err.message`, `$err.code`.
- `||` only handles failures. Logic is `not`, `and`, `or`, as wip's `if not …`.

## Examples

```
run $"python{py}" -m venv $dir || fail --code 2 "create venv failed"

set n = $(int $text) || {
    echo $"  {err.message}"
    skip
}

set port = $(int $env.PORT) || 8080
rm old.log || ignore
```

## Why

- Failures are loud by default and handled where the script says (product: robust).
- `fail` replaces wip's `echo error: … >e` then `exit N`, which ends the whole script from inside a function
  and cannot be handled by the caller.
- `||` meaning only "on failure" removes the clash with `||` as "or" found in the scratchpad.

## Open

- The name: `fail`, `error` or `throw`; whether a failure carries an exit code or only `exit` does.
- Whether `$(f) || return none` needs the function to say `-> T | none`.
