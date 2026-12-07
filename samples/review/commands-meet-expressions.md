# Where commands and expressions meet

The cases that read awkward or out of place when wsh's core is grammar and expressions and commands stay
words (2026-12-07), from [the scratchpad try](../scratchpad/expressions-and-commands.sh). Nothing here is
decided.

The wsh lines assume, for this try only:

- A line starting with `set`, `if`, `for`, `loop`, `match`, `fn` or `return` is grammar. The parts that hold a
  value are expressions, with no `$[ ]`: `set kb = $size / 1024` (turned down on 2026-12-06).
- A line starting with `$` is an expression, such as a call made for its effect.
- Any other line is a command: words. Values go in with `$name`, `$name.method()`, `$"…"`, `$[ … ]` and
  `$( … )`.
- `$( … )` runs a command; for a program it gives `.stdout`, `.stderr` and `.exit_code` (as in
  `wip/py-setup.sh`).
- The `path` command or function and named arguments (`dry_run: true`) are made up.

Each case shows wsh as tried, then the two cleanest ways to write it, marked **1st** and **2nd** by the
agent's judgment, then Nushell, Python and Rust where they are not ranked. Imports and error handling are left
out of Python and Rust.

## Two ways to call

### A program, a built-in command and the script's own function

```
wsh (try)         pip install -e .
                  echo Installing
                  $setup_venv(".venv", "3.14")

YSH (1st)         proc setup_venv (dir, version) { … }
                  pip install -e .
                  echo Installing
                  setup_venv .venv 3.14

PowerShell (2nd)  function setup_venv($dir, $version) { … }
                  pip install -e .
                  echo Installing
                  setup_venv .venv 3.14

Nushell           def setup_venv [dir: string, version: string] { … }
                  pip install -e .
                  print Installing
                  setup_venv .venv "3.14"

Python            def setup_venv(dir, version): …
                  subprocess.run(["pip", "install", "-e", "."], check=True)
                  print("Installing")
                  setup_venv(".venv", "3.14")

Rust              fn setup_venv(dir: &str, version: &str) { … }
                  Command::new("pip").args(["install", "-e", "."]).status()?;
                  println!("Installing");
                  setup_venv(".venv", "3.14");
```

1st and 2nd: the three are called the same way, and the function is declared with a parameter list like any
function.

### A built-in as a command or as a function: does `.venv` exist

```
wsh (try)         if !$(path .venv).exists() { python -m venv .venv }     # path as a command
                  if !$path(".venv").exists() { python -m venv .venv }    # path as a function

Nushell (1st)     if not (".venv" | path exists) { python -m venv .venv }

PowerShell (2nd)  if (-not (Test-Path .venv)) { python -m venv .venv }

Python            if not Path(".venv").exists():
                      subprocess.run(["python", "-m", "venv", ".venv"], check=True)

Rust              if !Path::new(".venv").exists() {
                      Command::new("python").args(["-m", "venv", ".venv"]).status()?;
                  }
```

1st and 2nd: the check is a command, written like the program it guards; only `( )` marks where it ends.

### A built-in command with a computed argument: wait twice `$retries` seconds

```
wsh (try)         sleep $[$retries * 2000]          # sleep as a command, in milliseconds
                  $sleep($retries * 2000)           # sleep as a function

Nushell (1st)     sleep ($retries * 2sec)

Python (2nd)      time.sleep(retries * 2)

Rust              thread::sleep(Duration::from_secs(retries * 2));
```

1st: `( )` makes any argument an expression, and the unit is part of the value. 2nd: a plain call.

### One function, called inside the script and typed as a command by its users

```
wsh (try)         fn backup(world: str, dry_run: bool = false) { … }
                  $backup("survival", dry_run: true)      # inside the script
                  backup survival --dry-run               # what its users type: can it be both?

PowerShell (1st)  function backup([string]$World, [switch]$DryRun) { … }
                  backup survival -DryRun                 # inside the script
                  # The script takes the same block at its top, param([string]$World, [switch]$DryRun):
                  # .\backup.ps1 survival -DryRun

Nushell (2nd)     def backup [world: string, --dry-run] { … }
                  backup survival --dry-run               # inside the script
                  def main [world: string, --dry-run] { backup $world --dry-run=$dry_run }
                  # nu backup.nu survival --dry-run

Python            def backup(world: str, dry_run: bool = False): …
                  backup("survival", dry_run=True)        # inside the script
                  typer.run(backup)                       # python backup.py survival --dry-run (Typer)

Rust              #[derive(Parser)]
                  struct Args { world: String, #[arg(long)] dry_run: bool }
                  let args = Args::parse();               // backup survival --dry-run (clap)
                  backup(&args.world, args.dry_run);
                  backup("survival", true);               // inside the program
```

1st: a function and a script declare their arguments the same way, and are called the same way inside the
script and from outside. 2nd: the same, with `main` as the script's entry.

### A menu calling the script's own functions

```
wsh (try)         match $choice {
                      "1" => { $calendar_menu() },
                      "2" => { $diff_menu() },
                      _ => { echo Unknown choice },
                  }

Nushell (1st)     match $choice {
                      "1" => { calendar_menu }
                      "2" => { diff_menu }
                      _ => { print "Unknown choice" }
                  }

Rust (2nd)        match choice.as_str() {
                      "1" => calendar_menu(),
                      "2" => diff_menu(),
                      _ => println!("Unknown choice"),
                  }

Python            match choice:
                      case "1": calendar_menu()
                      case "2": diff_menu()
                      case _: print("Unknown choice")

PowerShell        switch ($choice) {
                      1 { calendar_menu }
                      2 { diff_menu }
                      default { "Unknown choice" }
                  }
```

1st: the script's functions are called like the commands around them. 2nd: every arm is one call, nothing
else.

## Crossing between commands and expressions

### A program's success in a condition

```
wsh (try)         if $(git diff --quiet).exit_code != 0 { echo You have uncommitted changes }

fish (1st)        if not git diff --quiet; echo You have uncommitted changes; end

Ruby (2nd)        puts "You have uncommitted changes" unless system("git diff --quiet")

Nushell           if (git diff --quiet | complete).exit_code != 0 { print "You have uncommitted changes" }

Python            if subprocess.run(["git", "diff", "--quiet"]).returncode != 0:
                      print("You have uncommitted changes")

Rust              if !Command::new("git").args(["diff", "--quiet"]).status()?.success() {
                      println!("You have uncommitted changes");
                  }

bash              if ! git diff --quiet; then echo You have uncommitted changes; fi
```

1st: a program is a condition as it is, and `not` reads as a word. 2nd: the same in a language, with
`system( )` around the program.

### A program's text as a value

```
wsh (try)         set subject = $(git log -1 --format=%s).stdout.trim()
                  set commits = $(git log --oneline).stdout.lines()

PowerShell (1st)  $subject = git log -1 --format=%s
                  $commits = git log --oneline              # one item per line

fish (2nd)        set subject (git log -1 --format=%s)
                  set commits (git log --oneline)           # one item per line

Nushell           let subject = git log -1 --format=%s | str trim
                  let commits = git log --oneline | lines

Python            subject = subprocess.check_output(["git", "log", "-1", "--format=%s"], text=True).strip()
                  commits = subprocess.check_output(["git", "log", "--oneline"], text=True).splitlines()

Rust              let out = Command::new("git").args(["log", "-1", "--format=%s"]).output()?;
                  let subject = String::from_utf8(out.stdout)?.trim().to_string();
```

1st and 2nd: a program on the right side gives its text, the last line ending removed, and several lines give
a list.

### What a call gives: a built-in's value against a program's output

```
wsh (try)         set choice = $(input)                     # the line typed
                  set out = $(python --version)             # .stdout, .stderr, .exit_code

Nushell (1st)     let choice = input                        # the line typed
                  let version = python --version            # the text
                  let out = python --version | complete     # stdout, stderr, exit_code

PowerShell (2nd)  $choice = Read-Host                       # the line typed
                  $version = python --version               # the text; $LASTEXITCODE holds the status

Python            choice = input()
                  out = subprocess.run(["python", "--version"], capture_output=True, text=True)

Rust              let mut choice = String::new();
                  io::stdin().read_line(&mut choice)?;
                  let out = Command::new("python").arg("--version").output()?;
```

1st and 2nd: a built-in and a program are both written as commands on the right side; each gives its value
directly, and a program gives its text.

### The same formula after `=` and in a command's argument

```
wsh (try)         set kb = $size / 1024
                  echo Moved $file, $[$size / 1024] kB

Python (1st)      kb = size / 1024
                  print(f"Moved {file}, {size / 1024} kB")

Nushell (2nd)     let kb = $size / 1024
                  print $"Moved ($file), ($size / 1024) kB"

Rust              let kb = size / 1024;
                  println!("Moved {file}, {} kB", size / 1024);

PowerShell        $kb = $size / 1024
                  echo "Moved $file, $($size / 1024) kB"

YSH               var kb = size / 1024
                  echo "Moved $file, $[size / 1024] kB"
```

1st: the formula is written the same in both places, inside `{ }` in text. 2nd: the same, inside `( )`.

### A value into a program

```
wsh (try)         echo $commits.join("\n") | grep fix      # needs echo first
                  $commits.join("\n") | grep fix           # or may an expression line go on with a pipe?

PowerShell (1st)  $commits | grep fix                      # one line per item

Nushell (2nd)     $commits | str join "\n" | grep fix

Python            subprocess.run(["grep", "fix"], input="\n".join(commits), text=True)

Rust              let mut child = Command::new("grep").arg("fix").stdin(Stdio::piped()).spawn()?;
                  child.stdin.take().unwrap().write_all(commits.join("\n").as_bytes())?;
                  child.wait()?;

fish              printf '%s\n' $commits | grep fix
```

1st: a list goes into a program one line per item, with nothing in between. 2nd: a value starts the line and
pipes on.

### At a prompt: `2 + 2`

```
wsh (try)         2 + 2              # a command: runs a program named 2
                  echo $[2 + 2]      # 4

Nushell (1st)     2 + 2              # 4

PowerShell (2nd)  2 + 2              # 4: a line starting with a number, $, a quote or ( is an expression

Python            2 + 2              # 4, in its own prompt, not a shell

Rust              no prompt

YSH               = 2 + 2            # (Int) 4
```

1st and 2nd: the shell's prompt is a calculator with no extra form. PowerShell decides by the line's first
character.

## Tally

1st or 2nd, out of 11 cases: Nushell 8, PowerShell 7, Python 2, fish 2, YSH 1, Rust 1, Ruby 1.
