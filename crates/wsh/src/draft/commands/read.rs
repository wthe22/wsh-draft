use std::io;

use crate::utils::argparser::ArgParser;
use crate::utils::dtypes::Value;
use crate::utils::shell::{ShellBuiltin, ShellCommand, ShellContext};

pub const COMMAND: ShellCommand = ShellCommand {
    name: "read",
    function: shell_read,
    usage: "variable",
    description: "Read a line from stdin and store it in a variable",
};

enum ExitStatus {
    Success = 0,
    Failure = 1,
    InvalidArgument = 2,
}

struct Args {
    variable_name: String,
}

fn get_parser() -> Result<ArgParser, String> {
    Ok(ArgParser::new().arg("variable")?)
}

fn parse_args(args: &[Value]) -> Result<Args, String> {
    let parser = get_parser().unwrap();
    let parsed = parser.parse_args(args)?;
    Ok(Args {
        variable_name: parsed.get("variable").map_err(|e| e.to_string())?.unwrap(),
    })
}

pub fn shell_read(args: &[Value], ctx: &mut ShellContext, _builtin: &ShellBuiltin) -> i32 {
    let args = match parse_args(args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::InvalidArgument as i32;
        }
    };

    let mut input = String::new();
    if let Err(e) = io::stdin().read_line(&mut input) {
        eprintln!("Error reading input: {}", e);
        return ExitStatus::Failure as i32;
    }

    let value = Value::from_string(input.trim());
    ctx.variables.insert(args.variable_name, value);
    ExitStatus::Success as i32
}
