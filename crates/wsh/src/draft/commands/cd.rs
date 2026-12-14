use std::env;
use std::path::PathBuf;

use crate::utils::argparser::ArgParser;
use crate::utils::dtypes::Value;
use crate::utils::shell::{ShellBuiltin, ShellCommand, ShellContext};

pub const COMMAND: ShellCommand = ShellCommand {
    name: "cd",
    function: shell_cd,
    usage: "[path]",
    description: "Change the current working directory",
};

enum ExitStatus {
    Success = 0,
    Failure = 1,
    InvalidArgument = 2,
}

pub struct Args {
    path: PathBuf,
}

pub fn get_parser() -> Result<ArgParser, String> {
    Ok(ArgParser::new().arg("path")?)
}

fn parse_args(args: &[Value]) -> Result<Args, String> {
    let parser = get_parser().unwrap();
    let parsed = parser.parse_args(args)?;
    Ok(Args {
        path: PathBuf::from(
            parsed
                .get("path")
                .map_err(|e| e.to_string())?
                .unwrap_or(env::var("HOME").unwrap_or(".".to_string())),
        ),
    })
}

pub fn shell_cd(args: &[Value], ctx: &mut ShellContext, _builtin: &ShellBuiltin) -> i32 {
    let args = match parse_args(args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::InvalidArgument as i32;
        }
    };
    if let Err(e) = env::set_current_dir(args.path) {
        eprintln!("{}: {}", COMMAND.name, e);
        return ExitStatus::Failure as i32;
    }
    let abspath = match env::current_dir() {
        Ok(abspath) => abspath,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::Failure as i32;
        }
    };
    ctx.variables.insert(
        "PWD".to_string(),
        Value::from_string(&abspath.display().to_string()),
    );
    ExitStatus::Success as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser() {
        let result = get_parser();
        assert!(result.is_ok());
    }
}
