use std::io::Write;

use crate::utils::argparser::ArgParser;
use crate::utils::dtypes::Value;
use crate::utils::shell::{ShellBuiltin, ShellCommand, ShellContext};

pub const COMMAND: ShellCommand = ShellCommand {
    name: "echo",
    function: shell_echo,
    usage: "[-n] [strings]",
    description: "Display a line of text",
};

enum ExitStatus {
    Success = 0,
    InvalidArgument = 2,
}

struct Args {
    no_newline: bool,
    strings: Vec<String>,
}

pub fn get_parser() -> Result<ArgParser, String> {
    Ok(ArgParser::new()
        .flag("no_newline", &["-n"], None)?
        .remainder_args("strings")?)
}

fn parse_args(args: &[Value]) -> Result<Args, String> {
    let parser = get_parser().unwrap();
    let parsed = parser.parse_args(args)?;
    Ok(Args {
        no_newline: parsed.is_flag_set("no_newline"),
        strings: parsed.get_remainder().map_err(|e| e.to_string())?,
    })
}

pub fn shell_echo(args: &[Value], _ctx: &mut ShellContext, _builtin: &ShellBuiltin) -> i32 {
    let args = match parse_args(args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::InvalidArgument as i32;
        }
    };

    let text = args.strings.join(" ");
    if args.no_newline {
        print!("{}", text);
        std::io::stdout().flush().unwrap();
    } else {
        println!("{}", text);
    }
    ExitStatus::Success as i32
}
