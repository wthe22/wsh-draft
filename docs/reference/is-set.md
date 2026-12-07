# Whether a variable is set, across languages

How shells and programming languages check whether a variable is set, what reading one that is not set
gives, and how they check an environment variable or a key in a map. Putting a variable's value into a
command: [expansions](expansions.md).

Marked *(tested)*: run on Windows with cmd.exe, Windows PowerShell 5.1, bash 5.3 from Git for Windows,
Nushell 0.117, Python 3.15, Perl 5.42, Node 26 and Rust 1.98. The rest is from each language's
documentation.

## Shells

| | Is set | Is set and not empty | Reading a variable that is not set |
|---|---|---|---|
| Batch (cmd.exe) | `if defined x` *(tested)* | the same: a set variable is never empty *(tested)* | empty text in a script, `%x%` and `!x!` alike *(tested)* |
| bash | `[[ -v x ]]` (bash 4.2 and later); `[ "${x+set}" ]` in any POSIX shell *(tested)* | `[ -n "$x" ]`, `[[ $x ]]` *(tested)* | empty text; an error that stops the script under `set -u` *(tested)* |
| zsh | `[[ -v x ]]` (zsh 5.3 and later), `(( ${+x} ))` | `[[ -n $x ]]` | empty text; an error under `setopt nounset` |
| fish | `set -q x` | `test -n "$x"`; `set -q x[1]` for a list with at least one item | nothing: no argument unquoted, empty text in quotes |
| PowerShell | `Test-Path variable:x` *(tested)* | `-not [string]::IsNullOrEmpty($x)` *(tested)* | `$null`; an error under `Set-StrictMode -Version 1` or later *(tested)* |
| Nushell | no form: an unknown name is an error before the script runs *(tested)* | `$x \| is-not-empty` *(tested)* | an error before the script runs *(tested)* |
| Elvish | no form: an undeclared name is an error before the script runs | `!=s $x ''` | an error before the script runs |

| | Environment variable is set | Key in a map | Default when not set | Stop when not set |
|---|---|---|---|---|
| Batch | `if defined X`: the same as any variable *(tested)* | no maps | no form: `if not defined x set x=d` | no form |
| bash | `[[ -v X ]]`: the same as any variable | `[[ -v m[k] ]]`, `[ "${m[k]+set}" ]` *(tested)* | `${x-d}` when not set; `${x:-d}` when not set or empty; `${x:=d}` also sets `x` *(tested)* | `${x:?message}` *(tested)*; `set -u` for every variable |
| zsh | the same as any variable | `(( ${+m[k]} ))` | as bash | as bash; `setopt nounset` for every variable |
| fish | `set -qx X`: set and exported | no maps; `set -q x[2]` for an item of a list | no form: `set -q x; or set x d` | no form |
| PowerShell | `Test-Path env:X` *(tested)* | `$h.ContainsKey('k')` *(tested)*; `$o.PSObject.Properties['p']` for a property *(tested)* | PowerShell 7: `$x ?? 'd'`, `$x ??= 'd'`; no form in 5.1 | `Set-StrictMode -Version 1`, for every variable *(tested)* |
| Nushell | `'X' in $env` *(tested)* | `'k' in $r` *(tested)*; `$r.k?` gives `null` when missing *(tested)* | `$env.X? \| default 'd'` *(tested)* | `$env.X` and `$r.k` are errors when missing *(tested)* |
| Elvish | `has-env X` | `has-key $m k` | not checked | `get-env X` is an error when not set; `$E:X` gives empty text |

## Languages

| | Is set | Reading a name never set | Environment variable is set |
|---|---|---|---|
| Python | `'x' in globals()`, `'x' in locals()` *(tested)*; mostly a name is set to `None` and tested with `x is None` | `NameError` when the line runs *(tested)* | `'X' in os.environ` *(tested)* |
| Ruby | `defined?(x)` gives `nil` | `NameError` | `ENV.key?('X')` |
| Perl | `defined $x`: false also for a variable holding `undef` *(tested)* | under `use strict`, an error before the script runs *(tested)*; without it, `undef` *(tested)* | `exists $ENV{X}` *(tested)* |
| PHP | `isset($x)`: false also for `null` | a warning, and `null` | `getenv('X') !== false` |
| JavaScript | `typeof x !== 'undefined'`, also for a name never declared *(tested)*; `x === undefined` | `ReferenceError` *(tested)* | Node: `'X' in process.env` *(tested)* |
| Lua | `x ~= nil`: not set and set to `nil` are the same | `nil` | `os.getenv('X') ~= nil` |
| Go | no form: every variable holds a value, its type's zero value by default | compile error | `_, ok := os.LookupEnv("X")` |
| Rust | no form; a value that may be missing is an `Option`: `x.is_some()`, `if let Some(v) = x` *(tested)* | compile error, also for a local that may not be assigned yet *(tested)* | `std::env::var_os("X").is_some()` *(tested)* |
| C | no form; a macro: `#ifdef X` | compile error | `getenv("X") != NULL` |
| C# | no form; `x is null`, `x.HasValue` for a nullable | compile error, also for a local not assigned yet | `Environment.GetEnvironmentVariable("X") != null` |
| Java | no form; `x == null` | compile error, also for a local not assigned yet | `System.getenv("X") != null` |
| Kotlin | `this::x.isInitialized` for a `lateinit var`; `x != null` | compile error, also for a local not assigned yet | `System.getenv("X") != null` |
| Swift | `x != nil`, `if let x { }` for an optional | compile error, also for a local not assigned yet | `ProcessInfo.processInfo.environment["X"] != nil` |

| | Key in a map | Default when not set |
|---|---|---|
| Python | `'k' in d` *(tested)*; `hasattr(o, 'a')` for an attribute *(tested)* | `d.get('k', 'd')`, `os.environ.get('X', 'd')`, `getattr(o, 'a', 'd')` *(tested)*; no operator: `x if x is not None else 'd'` |
| Ruby | `h.key?(:k)` | `x \|\| 'd'`, `x \|\|= 'd'`; `h.fetch(:k, 'd')`, `ENV.fetch('X', 'd')` |
| Perl | `exists $h{k}` *(tested)* | `$x // 'd'`, `$x //= 'd'` (Perl 5.10 and later) *(tested)* |
| PHP | `array_key_exists('k', $a)`; `isset($a['k'])`, false for a `null` value | `$x ?? 'd'`, `$x ??= 'd'` |
| JavaScript | `'k' in o`, `Object.hasOwn(o, 'k')`; `m.has('k')` for a `Map` *(tested)* | `x ?? 'd'`, `x ??= 'd'` *(tested)* |
| Lua | `t.k ~= nil` | `x or 'd'` |
| Go | `_, ok := m["k"]` | no form |
| Rust | `m.contains_key("k")`; `m.get("k")` gives an `Option` *(tested)* | `x.unwrap_or(d)` *(tested)* |
| C | no maps | no form; GNU C `x ?: d` |
| C# | `d.ContainsKey("k")`, `d.TryGetValue("k", out var v)` | `x ?? d`, `x ??= d`; `d.GetValueOrDefault("k", v)` |
| Java | `m.containsKey("k")` | `m.getOrDefault("k", d)`, `Objects.requireNonNullElse(x, d)` |
| Kotlin | `"k" in m` | `x ?: d`; `m.getOrElse("k") { d }` |
| Swift | `d["k"] != nil` | `x ?? d`; `d["k", default: v]` |

Build files: Make `ifdef X`, false also when `X` is empty; `$(origin X)` gives `undefined`; `X ?= d` sets `X`
only when it is not set. CMake `if(DEFINED x)`, `if(DEFINED ENV{X})`.

## Beyond syntax and features

- **Set and empty.** bash, zsh, fish and PowerShell tell a variable set to empty text from one not set.
  Batch cannot: `set x=` removes `x` *(tested)*. PowerShell 5.1 removes an environment variable set to `''`
  *(tested)*.
- **bash.**
  - `${x:-d}` with the colon treats empty as not set; `${x-d}` without it only replaces a variable not set
    *(tested)*. The same holds for `:=`, `:?` and `:+`.
  - `declare y` and `local y` with no value leave `y` not set: `[[ -v y ]]` is false, while `declare -p y`
    finds it *(tested)*.
  - For an array, `[[ -v arr ]]` tests `arr[0]`, so it is false after `arr=()` *(tested)*. A key holding
    empty text is set *(tested)*.
  - Under `set -u`, `${x-}` reads a variable not set without the error, and `"$@"` with no arguments is not
    an error *(tested)*.
- **Batch.** `if defined` takes the name without `%`. At the prompt, outside a script, `%x%` for a variable
  not set stays the text `%x%`. `set x` lists the variables whose names start with `x` and sets errorlevel
  1 when there is none *(tested)*.
- **PowerShell.**
  - `$x` reads `$null` both when `x` is not set and after `$x = $null`; `Test-Path variable:x` tells them
    apart *(tested)*.
  - `if ($x)` is also false for `0`, `''`, `$false` and an empty array *(tested for `0`)*.
  - `Set-StrictMode -Version 1` lets a variable not set pass inside a string; `-Version 2` and later stop
    there too *(tested)*.
- **Nushell.** Names are checked before the script runs, also in a branch that never runs *(tested)*. A `?`
  in a cell path gives `null` instead of an error, for records, lists and `$env` *(tested)*. `'k' in $r` is
  true for a key holding `null` *(tested)*.
- **Which values count as missing.** JavaScript `??` replaces `undefined` and `null`; `||` also replaces
  `0`, `''` and `false` *(tested)*. Perl `//` replaces `undef` only; `||` also replaces `0` and `''`
  *(tested)*. Ruby `||` and Lua `or` replace `nil` and `false`.
- **A key that holds nothing.** A key holding `undef`, `None` or `undefined` exists: Perl `exists` is true
  and `defined` false, Python `'k' in d` and JavaScript `'k' in o` are true *(tested)*. PHP
  `array_key_exists` is true for a `null` value and `isset` false.
- **JavaScript.** `typeof x` does not throw for a name never declared, but throws for a `let` read before
  its line runs *(tested)*.
- **Python.** A name assigned anywhere in a function is a local for the whole function: reading it before
  the assignment raises `UnboundLocalError` *(tested)*.
- **Ruby.** A local exists once the parser has seen an assignment to it, run or not: after
  `if false then x = 1 end`, `defined?(x)` gives `"local-variable"` and `x` is `nil`.
- **PHP.** `isset($x)` and `$x ?? 'd'` read a variable not set without the warning. `empty($x)` is true for
  a variable not set, `null`, `''`, `'0'`, `0`, `false` and `[]`.
- **Lua.** A table cannot hold `nil`: setting a key to `nil` removes it.
- **Compiled languages check before running.** Go, Rust, C, C#, Java, Kotlin and Swift reject a name never
  declared. Rust, C#, Java, Kotlin and Swift also reject reading a local that may not be assigned yet
  *(tested in Rust)*. Go gives every variable its zero value; in C a local with no value holds garbage, and
  GCC warns with `-Wuninitialized`. Kotlin throws `UninitializedPropertyAccessException` when a
  `lateinit var` is read before it is set.
- **Go.** `os.Getenv("X")` gives `""` both when `X` is not set and when it is empty; `os.LookupEnv` tells
  them apart. A missing map key reads the zero value.
- **Rust.** `std::env::var` is an error also when the value is not valid Unicode; `var_os` is not.
