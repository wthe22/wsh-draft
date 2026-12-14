use crate::utils::dtypes::{Value, Variables};
use std::collections::HashMap;

pub struct ShellCommand {
    pub name: &'static str,
    pub function: fn(&[Value], &mut ShellContext, &ShellBuiltin) -> i32,
    pub usage: &'static str,
    pub description: &'static str,
}

pub struct ShellContext {
    pub variables: Variables,
}

impl ShellContext {
    pub fn new() -> Self {
        ShellContext {
            variables: Variables::new(),
        }
    }
}

pub struct ShellBuiltin {
    pub commands: HashMap<&'static str, &'static ShellCommand>,
}

impl ShellBuiltin {
    pub fn new() -> Self {
        ShellBuiltin {
            commands: HashMap::new(),
        }
    }
}
