use std::process;

use crate::utils::argparser::ArgParser;
use crate::utils::dtypes::Value;
use crate::utils::shell::{ShellBuiltin, ShellCommand, ShellContext};

pub const COMMAND: ShellCommand = ShellCommand {
    name: "exit",
    function: shell_exit,
    usage: "[exit_status]",
    description: "Exit the shell",
};

enum ExitStatus {
    InvalidArgument = 2,
}

struct Args {
    exit_status: Option<i32>,
}

fn get_parser() -> Result<ArgParser, String> {
    Ok(ArgParser::new().arg("exit_status")?)
}

fn parse_args(args: &[Value]) -> Result<Args, String> {
    let parser = get_parser().unwrap();
    let parsed = parser.parse_args(args)?;
    Ok(Args {
        exit_status: parsed.get("exit_status").map_err(|e| e.to_string())?,
    })
}

pub fn shell_exit(args: &[Value], _ctx: &mut ShellContext, _builtin: &ShellBuiltin) -> i32 {
    let args = match parse_args(args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::InvalidArgument as i32;
        }
    };
    let exit_status = args.exit_status.unwrap_or(0);

    process::exit(exit_status);
}
