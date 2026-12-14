use crate::utils::dtypes::{ConversionError, Value};
use std::collections::HashMap;

#[derive(Debug)]
pub struct ArgParser {
    flags: HashMap<String, String>,
    flag_metavar: HashMap<String, String>,
    positional: Vec<String>,
    remainder: Option<String>,
    min_args: usize,
    // stop_nonopt: bool,
    // end_at: Vec<String>,
}

impl ArgParser {
    pub fn new() -> ArgParser {
        ArgParser {
            flags: HashMap::new(),
            flag_metavar: HashMap::new(),
            positional: Vec::new(),
            remainder: None,
            min_args: 0,
        }
    }

    pub fn flag(
        mut self,
        name: &str,
        flags: &[&str],
        value: Option<&str>,
    ) -> Result<ArgParser, String> {
        if name.is_empty() {
            return Err("Invalid argument name".to_string());
        }
        for &flag in flags {
            if self.flags.contains_key(flag) {
                return Err(format!("Flag '{flag}' already exists"));
            }
            self.flags.insert(flag.to_string(), name.to_string());
            if let Some(v) = value {
                self.flag_metavar.insert(name.to_string(), v.to_string());
            }
        }
        Ok(self)
    }

    pub fn arg(mut self, name: &str) -> Result<ArgParser, String> {
        if name.is_empty() {
            return Err("Invalid argument name".to_string());
        }
        self.positional.push(name.to_string());
        Ok(self)
    }

    pub fn remainder_args(mut self, name: &str) -> Result<ArgParser, String> {
        if name.is_empty() {
            return Err("Invalid argument name".to_string());
        }
        if self.remainder.is_some() {
            return Err("Name of remaining arguments already set".to_string());
        }
        self.remainder = Some(name.to_string());
        Ok(self)
    }

    pub fn min_args(mut self, count: usize) -> Result<ArgParser, String> {
        if count == 0 {
            return Err("Unnecessary minimum argument count".to_string());
        }
        if self.min_args != 0 {
            return Err("Minimum argument count already set".to_string());
        }
        if count > self.positional.len() {
            return Err(format!(
                "Require {count} args, while there are only {} args",
                self.positional.len()
            ));
        }
        self.min_args = count;
        Ok(self)
    }

    pub fn parse_args(&self, args: &[Value]) -> Result<ParseResult, String> {
        let mut result = ParseResult::new();
        result.remainder_name = self.remainder.clone();
        let mut argc = 0;

        let mut args_iter = args.iter();
        while let Some(current) = args_iter.next() {
            let current_str = current.to_string();
            // Check if it's a flag
            if let Some(name) = self.flags.get(&current_str) {
                if let Some(metavar) = self.flag_metavar.get(name) {
                    // Flag with value
                    if let Some(next) = args_iter.next() {
                        result.insert(name.clone(), next.clone());
                    } else {
                        return Err(format!("Missing '{metavar}' after '{current_str}' flag"));
                    }
                } else {
                    // Boolean flag
                    result.insert(name.clone(), Value::Bool(true));
                }
                continue;
            }

            // Check if it's a positional argument
            if let Some(name) = self.positional.get(argc) {
                result.insert(name.clone(), current.clone());
                argc += 1;
                continue;
            }

            // Add to remainder if configured
            if self.remainder.is_some() {
                result.push_remainder(current.clone());
                continue;
            }

            return Err(format!("Unexpected argument: {}", current_str));
        }

        // Check minimum required arguments
        if argc < self.min_args {
            let name = self.positional.get(argc).unwrap();
            return Err(format!("Missing required argument: {name}"));
        }

        Ok(result)
    }

    pub fn print_help(&self) {
        println!("Usage help:");

        // Print positional arguments
        for arg in &self.positional {
            println!("  {}", arg);
        }

        // Print flags
        for (flag, name) in &self.flags {
            if let Some(metavar) = self.flag_metavar.get(name) {
                println!("  {} <{}>", flag, metavar);
            } else {
                println!("  {}", flag);
            }
        }

        // Print remainder
        if let Some(remainder) = &self.remainder {
            println!("  [{}...]", remainder);
        }
    }
}

#[derive(Debug)]
pub struct ParseResult {
    results: HashMap<String, Value>,
    remainder: Vec<Value>,
    pub remainder_name: Option<String>,
}

impl ParseResult {
    pub fn new() -> Self {
        ParseResult {
            results: HashMap::new(),
            remainder: Vec::new(),
            remainder_name: None,
        }
    }

    pub fn insert(&mut self, key: String, value: Value) {
        self.results.insert(key, value);
    }

    pub fn push_remainder(&mut self, value: Value) {
        self.remainder.push(value);
    }

    /// Get a value by key and parse it to the requested type
    pub fn get<T>(&self, key: &str) -> Result<Option<T>, ConversionError>
    where
        T: TryFrom<Value, Error = ConversionError>,
    {
        match self.results.get(key) {
            Some(value) => match T::try_from(value.clone()) {
                Ok(v) => Ok(Some(v)),
                Err(e) => Err(e),
            },
            None => Ok(None),
        }
    }

    /// Get the raw Value without conversion
    pub fn get_value(&self, key: &str) -> Option<&Value> {
        self.results.get(key)
    }

    /// Get remainder arguments parsed to the requested type
    pub fn get_remainder<T>(&self) -> Result<Vec<T>, ConversionError>
    where
        T: TryFrom<Value, Error = ConversionError>,
    {
        let mut result = Vec::new();
        for value in &self.remainder {
            match T::try_from(value.clone()) {
                Ok(v) => result.push(v),
                Err(e) => return Err(e),
            }
        }
        Ok(result)
    }

    /// Get raw remainder Values without conversion
    pub fn get_remainder_values(&self) -> &[Value] {
        &self.remainder
    }

    /// Check if a key exists (useful for boolean flags)
    pub fn contains_key(&self, key: &str) -> bool {
        self.results.contains_key(key)
    }

    /// Get all keys
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.results.keys()
    }

    /// Check if a flag is set (returns true if the key exists and is truthy)
    pub fn is_flag_set(&self, key: &str) -> bool {
        self.results
            .get(key)
            .map(|v| v.is_truthy())
            .unwrap_or(false)
    }
}
