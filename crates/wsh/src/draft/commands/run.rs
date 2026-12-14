use std::fs::File;
use std::io::{BufRead, BufReader};

use crate::execute_line;
use crate::utils::argparser::ArgParser;
use crate::utils::dtypes::Value;
use crate::utils::shell::{ShellBuiltin, ShellCommand, ShellContext};

pub const COMMAND: ShellCommand = ShellCommand {
    name: "run",
    function: shell_run,
    usage: "script_path",
    description: "Run a script file",
};

enum ExitStatus {
    Success = 0,
    // Failure = 1,
    InvalidArgument = 2,
    OpenFailed = 3,
}

struct Args {
    script_path: String,
}

fn get_parser() -> Result<ArgParser, String> {
    Ok(ArgParser::new().arg("script_path")?)
}

fn parse_args(args: &[Value]) -> Result<Args, String> {
    let parser = get_parser().unwrap();
    let parsed = parser.parse_args(args)?;
    Ok(Args {
        script_path: parsed
            .get("script_path")
            .map_err(|e| e.to_string())?
            .unwrap(),
    })
}

pub fn shell_run(args: &[Value], ctx: &mut ShellContext, builtin: &ShellBuiltin) -> i32 {
    let args = match parse_args(args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::InvalidArgument as i32;
        }
    };

    let file = match File::open(args.script_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Failed to open script: {}", e);
            return ExitStatus::OpenFailed as i32;
        }
    };

    let reader = BufReader::new(file);
    for line in reader.lines() {
        match line {
            Ok(l) => {
                let trimmed = l.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                execute_line(trimmed, ctx, builtin);
            }
            Err(e) => eprintln!("Error reading script line: {}", e),
        }
    }
    ExitStatus::Success as i32
}
