use std::process::{Command, Stdio};

use crate::utils::shell::{ShellBuiltin, ShellContext};
use crate::utils::tokens::tokenize_with_variables;

pub fn execute_line(input: &str, ctx: &mut ShellContext, builtin: &ShellBuiltin) {
    let tokens = tokenize_with_variables(input, &ctx.variables);
    if tokens.is_empty() {
        return;
    }

    let command = tokens[0].to_string();
    let args = &tokens[1..];

    if let Some(shell_cmd) = builtin.commands.get(command.as_str()) {
        (shell_cmd.function)(args, ctx, builtin);
    } else {
        let args_str: Vec<String> = args.iter().map(|v| v.to_string()).collect();
        let args_str_refs: Vec<&str> = args_str.iter().map(|s| s.as_str()).collect();
        run_external(&command, &args_str_refs);
    }
}

pub fn run_external(command: &str, args: &[&str]) -> i32 {
    let result = Command::new(command)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();

    if let Ok(status) = result {
        status.code().unwrap_or(1)
    } else {
        eprintln!("Command error: {}", result.unwrap_err());
        1
    }
}
