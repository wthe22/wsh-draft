use std::io;
use std::io::Write;

use crate::utils::argparser::ArgParser;
use crate::utils::dtypes::Value;
use crate::utils::shell::{ShellBuiltin, ShellCommand, ShellContext};

pub const COMMAND: ShellCommand = ShellCommand {
    name: "clear",
    function: shell_clear,
    usage: "",
    description: "Clear the terminal screen",
};

enum ExitStatus {
    Success = 0,
    InvalidArgument = 2,
}

struct Args {}

pub fn get_parser() -> Result<ArgParser, String> {
    Ok(ArgParser::new())
}

fn parse_args(args: &[Value]) -> Result<Args, String> {
    let parser = get_parser().unwrap();
    let _parsed = parser.parse_args(args).map_err(|e| e)?;
    Ok(Args {})
}

pub fn shell_clear(args: &[Value], _ctx: &mut ShellContext, _builtin: &ShellBuiltin) -> i32 {
    let _args = match parse_args(args) {
        Ok(parsed_args) => parsed_args,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::InvalidArgument as i32;
        }
    };

    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().unwrap();
    ExitStatus::Success as i32
}
