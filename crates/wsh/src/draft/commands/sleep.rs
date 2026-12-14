use std::thread;
use std::time::Duration;

use crate::utils::argparser::ArgParser;
use crate::utils::dtypes::Value;
use crate::utils::shell::{ShellBuiltin, ShellCommand, ShellContext};

pub const COMMAND: ShellCommand = ShellCommand {
    name: "sleep",
    function: shell_sleep,
    usage: "milliseconds",
    description: "Sleep for a specified number of milliseconds",
};

enum ExitStatus {
    Success = 0,
    InvalidArgument = 2,
}

struct Args {
    milliseconds: u64,
}

fn get_parser() -> Result<ArgParser, String> {
    Ok(ArgParser::new().arg("milliseconds")?.min_args(1)?)
}

fn parse_args(args: &[Value]) -> Result<Args, String> {
    let parser = get_parser().unwrap();
    let parsed = parser.parse_args(args)?;
    Ok(Args {
        milliseconds: parsed
            .get("milliseconds")
            .map_err(|e| e.to_string())?
            .unwrap(),
    })
}

pub fn shell_sleep(args: &[Value], _ctx: &mut ShellContext, _builtin: &ShellBuiltin) -> i32 {
    let args = match parse_args(args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::InvalidArgument as i32;
        }
    };

    thread::sleep(Duration::from_millis(args.milliseconds));
    ExitStatus::Success as i32
}
