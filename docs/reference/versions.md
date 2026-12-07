# Versions, across languages

How shells and programming languages read a version such as `1.2.3` into its parts, compare and sort
versions, check one against a range such as `^1.2`, make the next version, and give their own version. The
running example is checking whether two versions have the same major and minor numbers.

Marked *(tested)*: run on Windows with cmd.exe, Windows PowerShell 5.1, bash 5.3 and GNU sort 8.32 from Git
for Windows, Nushell 0.117, Python 3.15 with packaging 26.3, Perl 5.42 with version.pm 0.9933, Node 26 with
the semver package 7.8 (the copy that comes with npm), and Rust 1.98 with the semver crate 1.0.28. The rest
is from each language's or library's documentation.

## Shells

| | Version type | Parse and parts | Compare | Own version |
|---|---|---|---|---|
| Batch (cmd.exe) | no type | `for /f "tokens=1-3 delims=." %%a in ("1.2.3") do …` gives `%%a`, `%%b`, `%%c` *(tested)* | no form: `if a GTR b` compares numbers, or text when either is not a number *(tested)* | `ver` prints Windows's version; `%CMDEXTVERSION%` *(tested)* |
| bash | no type | `IFS=. read -r major minor patch <<< "$v"` *(tested)*; `${v%%.*}` for the major *(tested)* | no form; GNU sort: `printf '%s\n' "$a" "$b" \| sort -V -C` is true when `a` ≤ `b` *(tested)* | `$BASH_VERSION`; `${BASH_VERSINFO[0]}`, `${BASH_VERSINFO[1]}` for major and minor *(tested)* |
| zsh | no type | `parts=(${(s:.:)v})` | `autoload -Uz is-at-least; is-at-least 5.8 $v` is true when `v` ≥ 5.8 | `$ZSH_VERSION`; `is-at-least 5.8` alone checks it |
| fish | no type | `string split . $v` | no form | `$version`, `$FISH_VERSION` |
| PowerShell | `[version]`: 2 to 4 numbers *(tested)*; `[semver]` in PowerShell 6 and later (5.1 has none *(tested)*) | `$v = [version]'1.2.3'`; `$v.Major`, `.Minor`, `.Build`, `.Revision` *(tested)* | `[version]$a -lt [version]$b` *(tested)* | `$PSVersionTable.PSVersion` *(tested)*; `#Requires -Version 7.2` at the top of a script |
| Nushell | `semver` *(tested)* | `let v = '1.2.3' \| into semver`; `$v.major`, `.minor`, `.patch`, `.pre`, `.build` *(tested)*; `into semver --loose` takes a leading `v` *(tested)* | `$a < $b` *(tested)*; a semver and text compare as versions: `$v > '1.9.0'` *(tested)* | `(version).version` as text; `(version).major`, `.minor`, `.patch` as numbers *(tested)* |

| | Range check | Sort | Next version | Same major and minor |
|---|---|---|---|---|
| Batch | no form | no form | no form | `for /f "tokens=1-2 delims=." %%i in ("%a%") do set amm=%%i.%%j`, the same for `b`, then `if "%amm%"=="%bmm%"` *(tested)* |
| bash | no form | `sort -V` *(tested)* | no form | `[[ $(cut -d. -f1-2 <<< "$a") == $(cut -d. -f1-2 <<< "$b") ]]` *(tested)* |
| zsh | no form | `${(on)list}`: digits compare as numbers | no form | `[[ ${a%.*} == ${b%.*} ]]` for three parts |
| fish | no form | no form: `sort -V` | no form | `test (string split -f1,2 . $a \| string join .) = (string split -f1,2 . $b \| string join .)` |
| PowerShell | no form | `Sort-Object { [version]$_ }` *(tested)* | no form: `[version]::new($v.Major, $v.Minor + 1, 0)` *(tested)* | `$a.ToString(2) -eq $b.ToString(2)`; `$a.Major -eq $b.Major -and $a.Minor -eq $b.Minor` *(tested)* |
| Nushell | `$v in ('^1.2' \| into semver-range)` *(tested)*; the range syntax: Range syntax, Cargo's column | `sort` on semvers *(tested)*; `sort --natural` on text *(tested)* | `semver bump minor`; levels `major`, `minor`, `patch`, `alpha`, `beta`, `rc`, `release` *(tested)* | `[$a.major $a.minor] == [$b.major $b.minor]` *(tested)* |

Other tools: GNU `sort -V` sorts versions in any shell *(tested)*. Debian `dpkg --compare-versions 1.2 lt 1.10`
answers with its exit status; RPM `rpmdev-vercmp 1.2 1.10`. CMake `if(v VERSION_GREATER_EQUAL 3.20)`, also
`VERSION_LESS`, `VERSION_EQUAL` and the rest; `CMAKE_VERSION`; `project(x VERSION 1.2.3)` sets
`PROJECT_VERSION_MAJOR` and `PROJECT_VERSION_MINOR`; `find_package(Foo 1.2...<2.0)` takes a range (CMake 3.19
and later).

## Languages

| | Library | Parse | Parts | Compare |
|---|---|---|---|---|
| Python | `packaging` (installed with pip; not in the standard library) | `Version('1.2.3')`; `InvalidVersion` when it fails *(tested)* | `v.major`, `.minor`, `.micro`, `.release` as a tuple, `.pre`, `.is_prerelease` *(tested)* | `Version(a) < Version(b)` *(tested)*; without the library: `tuple(map(int, v.split('.')))` *(tested)* |
| Ruby | `Gem::Version`, from RubyGems, loaded by default | `Gem::Version.new('1.2.3')`; `Gem::Version.correct?(s)` checks | `v.segments` gives `[1, 2, 3]`; `v.prerelease?` | `<`, `<=>` |
| Perl | `version`, a core module | `version->parse('1.2.3')`; dies on `1.2.3-rc1` *(tested)* | no methods: `split /\./, $s` *(tested)* | `<=>`, `<`, `==` *(tested)* |
| PHP | built in, on text | no form | no form: `explode('.', $v)` | `version_compare($a, $b)` gives -1, 0 or 1; `version_compare($a, $b, '>=')` gives a bool |
| JavaScript | `semver` from npm, the one npm itself uses | `semver.parse('1.2.3')`, `null` when it fails *(tested)*; `semver.valid(s)`; `semver.coerce('v1.2')` gives `1.2.0` *(tested)* | `v.major`, `.minor`, `.patch`, `.prerelease`, `.build` *(tested)*; `semver.major(s)` on text *(tested)* | `semver.lt(a, b)`, `semver.compare(a, b)` *(tested)*; without the library: `a.localeCompare(b, undefined, { numeric: true })` *(tested)* |
| Go | `golang.org/x/mod/semver`, on text; `go/version` for Go's own versions (Go 1.22 and later); `github.com/Masterminds/semver/v3` for ranges | `semver.IsValid("v1.2.3")` | `semver.Major(v)` gives `"v1"`, `semver.MajorMinor(v)` gives `"v1.2"`; `semver.Prerelease(v)` | `semver.Compare(a, b)` gives -1, 0 or 1 |
| Rust | the `semver` crate, Cargo's | `Version::parse("1.2.3")?` *(tested)* | fields `v.major`, `.minor`, `.patch`, `.pre`, `.build` *(tested)* | `<`, `==` *(tested)*; `a.cmp_precedence(&b)` *(tested)* |
| C# | `System.Version`; `NuGet.Versioning` for pre-releases and ranges | `Version.Parse("1.2.3")`, `Version.TryParse` | `.Major`, `.Minor`, `.Build`, `.Revision` *(tested in PowerShell)* | `<`, `CompareTo` |
| Java | `Runtime.Version` (Java 9 and later) for Java's own versions; Maven's `ComparableVersion` for any | `Runtime.Version.parse("17.0.2+8")` | `.feature()`, `.interim()`, `.update()`, `.patch()`, `.pre()`, `.build()` | `compareTo`; `compareToIgnoreOptional` leaves out the build |
| Kotlin | `KotlinVersion` | no parse from text: `KotlinVersion(1, 9, 0)` | `.major`, `.minor`, `.patch` | `<`; `v.isAtLeast(1, 9)` |
| Swift | no general type; `OperatingSystemVersion` for the OS | no form | `.majorVersion`, `.minorVersion`, `.patchVersion` | `ProcessInfo.processInfo.isOperatingSystemAtLeast(v)` |
| Lua | none | `string.match(v, '(%d+)%.(%d+)%.(%d+)')` | the three captures, as text | no form |
| C | none | `sscanf(v, "%d.%d.%d", &major, &minor, &patch)` | the three ints | GNU `strverscmp(a, b)` |

| | Range check | Sort | Own version |
|---|---|---|---|
| Python | `Version(v) in SpecifierSet('>=1.2,<2')` *(tested)* | `sorted(vs, key=Version)` *(tested)* | `sys.version_info >= (3, 12)`, `platform.python_version()` *(tested)*; a package's: `importlib.metadata.version('name')` *(tested)* |
| Ruby | `Gem::Requirement.new('~> 1.2').satisfied_by?(v)` | `vs.sort_by { Gem::Version.new(_1) }` | `RUBY_VERSION`; a gem's: `Gem.loaded_specs['name'].version` |
| Perl | no form | `sort { version->parse($a) <=> version->parse($b) } @vs` *(tested)* | `$^V`, `$]` *(tested)*; `use v5.36;` stops before running on an older perl *(tested)*; a module's: `$Module::VERSION`; `Module->VERSION(1.2)` dies when older *(tested)* |
| PHP | Composer: `Semver::satisfies($v, '^1.2')` | `usort($vs, 'version_compare')`; Composer: `Semver::sort($vs)` | `PHP_VERSION`, `PHP_MAJOR_VERSION`, `PHP_MINOR_VERSION`, `PHP_VERSION_ID` (`80300`); a package's: `Composer\InstalledVersions::getVersion('vendor/name')` |
| JavaScript | `semver.satisfies(v, '^1.2.3')`, `semver.maxSatisfying(vs, range)` *(tested)* | `semver.sort(vs)` *(tested)* | Node: `process.version` (`v26.12.1`), `process.versions.node` *(tested)* |
| Go | Masterminds: `c, _ := semver.NewConstraint(">= 1.2, < 2")`, `c.Check(v)` | `semver.Sort(vs)` | `runtime.Version()` (`go1.22.0`); a module's: `debug.ReadBuildInfo()` |
| Rust | `VersionReq::parse("^1.2")?.matches(&v)` *(tested)* | `vs.sort()` *(tested)* | the package's: `env!("CARGO_PKG_VERSION")`, `env!("CARGO_PKG_VERSION_MAJOR")` *(tested)*; the compiler's: no form, the `rustc_version` crate in `build.rs` |
| C# | NuGet: `VersionRange.Parse("[1.0,2.0)").Satisfies(v)` | `vs.Order()`, `vs.OrderBy(v => v)` | `Environment.Version`, `RuntimeInformation.FrameworkDescription`; an assembly's: `typeof(T).Assembly.GetName().Version` |
| Java | Maven: `VersionRange.createFromVersionSpec("[1.0,2.0)").containsVersion(v)` | `Collections.sort(vs)` | `Runtime.version()`, `Runtime.version().feature()` |
| Kotlin | no form | `vs.sorted()` | `KotlinVersion.CURRENT` |
| Swift | `if #available(macOS 14, iOS 17, *)` for the OS | no form | `#if swift(>=5.9)`, `#if compiler(>=6.0)` when compiling |
| Lua | no form | no form | `_VERSION` (`"Lua 5.4"`) |
| C | no form | `qsort` with a wrapper around `strverscmp` | `__STDC_VERSION__`; the compiler's: `__GNUC__`, `__GNUC_MINOR__`, `__clang_major__`, `_MSC_VER` |

| | Same major and minor | Next version |
|---|---|---|
| Python | `Version(a).release[:2] == Version(b).release[:2]` *(tested)* | no form |
| Ruby | `Gem::Version.new(a).segments[0, 2] == Gem::Version.new(b).segments[0, 2]` | `v.bump`: drops the last part and adds one to the new last, `1.2.3` gives `1.3` |
| Perl | `my ($a1, $a2) = split /\./, $a;`, the same for `b`, then `$a1 == $b1 && $a2 == $b2` *(tested)* | no form |
| PHP | `array_slice(explode('.', $a), 0, 2) == array_slice(explode('.', $b), 0, 2)` | no form |
| JavaScript | `semver.major(a) === semver.major(b) && semver.minor(a) === semver.minor(b)` *(tested)* | `semver.inc(v, 'minor')` *(tested)*; `semver.diff(a, b)` names the part that differs *(tested)* |
| Go | `semver.MajorMinor(a) == semver.MajorMinor(b)` | Masterminds: `v.IncMinor()` |
| Rust | `(a.major, a.minor) == (b.major, b.minor)` *(tested)* | no form: set the fields *(tested)* |
| C# | `a.ToString(2) == b.ToString(2)`; `a.Major == b.Major && a.Minor == b.Minor` | no form |
| Java | `a.feature() == b.feature() && a.interim() == b.interim()` | no form |
| Kotlin | `a.major == b.major && a.minor == b.minor` | no form |

## Version formats

| Format | Used by | Numbers | Pre-release, build |
|---|---|---|---|
| SemVer 2.0.0 | npm, Cargo, Nushell; Go modules with a leading `v` | exactly three, no leading zeros *(tested)* | `1.0.0-rc.1` sorts before `1.0.0`; `+build.5` *(tested)* |
| PEP 440 | Python | any count | `1.0a1`, `1.0b1`, `1.0rc1`, `1.0.dev1`, `1.0.post1`; local `1.0+abc` *(tested)* |
| RubyGems | Ruby | any count | any letter makes a pre-release: `1.0.0.rc1`; `-` reads as `.pre.` |
| Perl | Perl | decimal `1.002003`, or dotted `v1.2.3` | `_` marks an alpha: `1.2.3_1` *(tested)* |
| .NET `System.Version` | C#, PowerShell | 2 to 4 *(tested)* | none *(tested)* |
| PHP `version_compare` | PHP | any count | words in order `dev`, `alpha`, `beta`, `RC`, `pl` |
| Java | Java | any count | `21-ea`; build `17.0.2+8` |
| Debian | dpkg, apt | any, with letters | `1.0~rc1` sorts before `1.0`; an epoch `1:0.9` sorts after `2.0` |

## Range syntax

| Written | npm | Cargo, Nushell | Composer | Python (PEP 440) | RubyGems |
|---|---|---|---|---|---|
| `1.2.3` | exactly `1.2.3` *(tested)* | `^1.2.3` *(tested)* | exactly `1.2.3` | not valid: `==1.2.3` | exactly: `= 1.2.3` |
| `^1.2.3` | `>=1.2.3 <2.0.0` *(tested)* | the same *(tested)* | the same | no form | no form |
| `^0.2.3` | `>=0.2.3 <0.3.0` *(tested)* | the same *(tested)* | the same | no form | no form |
| `~1.2.3` | `>=1.2.3 <1.3.0` *(tested)* | the same *(tested)* | the same | `~=1.2.3`: `>=1.2.3, ==1.2.*` *(tested)* | `~> 1.2.3`: `>= 1.2.3, < 1.3` |
| `~1.2` | `>=1.2.0 <1.3.0` *(tested)* | the same *(tested)* | `>=1.2 <2.0` | `~=1.2`: `>=1.2, ==1.*` *(tested)* | `~> 1.2`: `>= 1.2, < 2.0` |
| `1.2.*` | `>=1.2.0 <1.3.0`; also `1.2.x` and `1.2` *(tested)* | the same; also `1.2.x` *(tested in Nushell)* | the same | `==1.2.*` *(tested)* | no form: `~> 1.2.0` |
| Both bounds | a space: `>=1.2.0 <2.0.0` *(tested)* | a comma: `>=1.2, <2` *(tested)* | a space or a comma | a comma: `>=1.2,<2` *(tested)* | one argument each: `'>= 1.2', '< 2'` |
| Either | `^1.0.0 \|\| ^3.0.0` *(tested)* | no form *(tested)* | `\|\|` | no form | no form |
| From and to | `1.2.3 - 2.3.4`, both included *(tested)* | no form *(tested)* | the same as npm | no form | no form |

NuGet and Maven write intervals: `[1.0,2.0)` is `>=1.0 <2.0`, `[1.0]` is exactly `1.0`. In NuGet, `1.0` alone
means `>=1.0`, and `1.*` takes the highest `1.x`. In Maven, `1.0` alone is a preference another dependency
can override. Go modules have no ranges: `require example.com/x v1.2.3` is a minimum, and the build takes the
highest minimum any module asks for.

## Beyond syntax and features

- **Text order is not version order.** As text, `1.10` sorts before `1.9`: bash `[[ 1.10 < 1.9 ]]` is true;
  PowerShell `'1.10' -gt '1.9'`, Python `'1.10' > '1.9'`, JavaScript `'1.10' > '1.9'` and Batch
  `if 1.10 GTR 1.9` are false; Nushell `'1.10' < '1.9'` is true *(tested)*.
- **Missing parts.** `1.2` and `1.2.0`:
  - Equal in Python *(tested)*, RubyGems and CMake. Go's `x/mod/semver` takes `v1.2` as short for `v1.2.0`.
  - `1.2` is less in .NET's `Version`, where a missing part is -1 *(tested)*, and in PHP's
    `version_compare`. `sort -V` puts `1.2` first *(tested)*.
  - Not a version for npm's `semver.valid`, Rust's `Version::parse` and Nushell's `into semver` *(tested)*.
    npm's `semver.coerce` fills in the zeros *(tested)*.
- **Leading zeros.** SemVer forbids them: npm, Rust and Nushell reject `1.02.3` *(tested)*. Python reads
  `1.02` as `1.2`, and PowerShell `[version]'1.02.3'` as `1.2.3` *(tested)*. In bash arithmetic a leading `0`
  means octal: `(( 08 == 8 ))` is an error, `(( 10#08 == 8 ))` works *(tested)*. Batch `if 08 GTR 7`
  compares text, since `08` is not a valid octal number *(tested)*.
- **A leading `v`.** Go's `x/mod/semver` needs it (`v1.2.3`); `go/version` needs `go` (`go1.21`). Python and
  npm's `semver.valid` drop it *(tested)*. Rust and PowerShell reject it *(tested)*. Nushell takes it with
  `--loose` and keeps it as the `prefix` field *(tested)*.
- **Pre-releases.**
  - In SemVer, `1.0.0-alpha < 1.0.0-rc.1 < 1.0.0` *(tested in npm, Rust and Nushell)*. Python orders
    `1.0.dev1 < 1.0a1 < 1.0rc1 < 1.0 < 1.0.post1` *(tested)*.
  - `sort -V` puts `1.0.0` before `1.0.0-rc1`, and `1.0.0rc1` before `1.0.0-alpha` *(tested)*. Nushell's
    `sort --natural` on text also puts `1.0.0` first *(tested)*.
  - .NET's `Version` cannot hold one *(tested)*. Perl rejects `1.2.3-rc1` and marks an alpha with `_`
    *(tested)*.
- **Pre-releases in ranges.**
  - npm, Cargo and Nushell: `>=1.0.0` does not match `2.0.0-rc.1`. A pre-release matches only a range that
    names a pre-release of the same `major.minor.patch`: `>=1.2.4-rc.0` matches `1.2.4-rc.1` *(tested)*.
    npm takes `{ includePrerelease: true }` to match them all *(tested)*.
  - Python's packaging 26.3: `contains` accepts a pre-release unless given `prereleases=False`; `filter`
    drops pre-releases when a final release also matches *(tested)*. `<2` never matches `2.0rc1`
    *(tested)*.
- **Build metadata.** SemVer leaves it out of the order: npm `semver.eq('1.0.0+a', '1.0.0+b')` is true
  *(tested)*. Rust's `==` and `<` use it, `cmp_precedence` does not; Nushell's `==` uses it *(tested)*.
  Python: `1.0.0+a` is not equal to `1.0.0`, but `==1.0.0` matches it *(tested)*.
- **Perl decimal versions.** `1.10` is the decimal 1.100, less than `1.9` (1.900); `v1.10` is dotted and
  greater *(tested)*. `1.2` is `v1.200.0`, so it is greater than `1.2.0` *(tested)*. Three parts or a leading
  `v` make a version dotted.
- **The caret below 1.0.** `^0.2.3` stops before `0.3.0`, and npm's `^0.0.3` before `0.0.4`: the first part
  that is not zero must stay the same *(tested)*.
- **`~1.2` means two things.** npm, Cargo and Nushell: below `1.3.0` *(tested)*. Composer `~1.2`, RubyGems
  `~> 1.2` and Python `~=1.2`: below `2.0` *(tested in Python)*.
- **Next pre-release.** Nushell `'1.2.3' | semver bump rc` gives `1.2.3-rc.1`, which sorts before `1.2.3`
  *(tested)*. npm `semver.inc('1.2.3', 'prerelease', 'rc')` gives `1.2.4-rc.0` *(tested)*.
- **Nushell.**
  - `(version).version` is text: `into semver` before comparing it with a semver, or the comparison is an
    error *(tested)*.
  - `in` needs a semver on its left: text there is an error before the script runs *(tested)*.
  - The range syntax is Cargo's: a bare `1.2.3` means `^1.2.3`; a space between bounds, `||` and
    `1.2.3 - 2.3.4` are errors *(tested)*.
  - A semver value cannot be written as NUON; `to text` and `into string` work *(tested)*.
  - Without a semver: `parse '{major}.{minor}.{patch}'` gives the parts as text; lists cannot be compared with
    `<` *(tested)*.
- **Python.** The standard library has no version type: `distutils` is gone since Python 3.12 *(tested)*.
  packaging 22 and later reject text that is not PEP 440; earlier versions made a `LegacyVersion` from it.
- **PHP `version_compare`.** `1.0` is less than `1.0.0`. Words order as `dev < alpha = a < beta = b < RC =
  rc < # < pl = p`; any other word sorts before `dev`.
- **Go.** `x/mod/semver.Compare` puts invalid versions below valid ones and equal to each other. `go/version`
  orders `go1.21` (the language version) before `go1.21rc1` and `go1.21.0`.
- **Swift.** `#available` checks the OS the program runs on; it does not compare values.
