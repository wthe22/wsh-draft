use crate::utils::argparser::ArgParser;
use crate::utils::dtypes::Value;
use crate::utils::shell::{ShellBuiltin, ShellCommand, ShellContext};

pub const COMMAND: ShellCommand = ShellCommand {
    name: "help",
    function: shell_help,
    usage: "[command_name]",
    description: "Display help information",
};

enum ExitStatus {
    Success = 0,
    InvalidArgument = 2,
    CommandNotFound = 3,
}

pub struct Args {
    command_name: Option<String>,
}

pub fn get_parser() -> Result<ArgParser, String> {
    Ok(ArgParser::new().arg("command_name")?)
}

fn parse_args(args: &[Value]) -> Result<Args, String> {
    let parser = get_parser().unwrap();
    let parsed = parser.parse_args(args)?;
    Ok(Args {
        command_name: parsed.get("command_name").map_err(|e| e.to_string())?,
    })
}

pub fn shell_help(args: &[Value], _ctx: &mut ShellContext, builtin: &ShellBuiltin) -> i32 {
    let args = match parse_args(args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::InvalidArgument as i32;
        }
    };

    if let Some(name) = args.command_name {
        if let Some(command) = builtin.commands.get(name.as_str()) {
            println!("{} {}", name, command.usage);
            println!("  {}", command.description);
            return ExitStatus::Success as i32;
        } else {
            eprintln!("{}: Command '{}' not found", COMMAND.name, name);
            return ExitStatus::CommandNotFound as i32;
        }
    } else {
        println!("Built-in commands:");
        for (name, command) in builtin.commands.iter() {
            println!("  {}   {}", name, command.usage);
        }
    }

    ExitStatus::Success as i32
}
