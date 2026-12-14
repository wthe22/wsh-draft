use crate::utils::argparser::ArgParser;
use crate::utils::dtypes::Value;
use crate::utils::shell::{ShellBuiltin, ShellCommand, ShellContext};

pub const COMMAND: ShellCommand = ShellCommand {
    name: "set",
    function: shell_set,
    usage: "key operator value",
    description: "Set a variable with assignment operators (=, +=, -=, *=, /=, %=)",
};

enum ExitStatus {
    Success = 0,
    InvalidArgument = 2,
    IncompatibleTypes = 3,
    DivisionByZero = 4,
}

struct Args {
    key: String,
    op: String,
    value: Value,
}

fn get_parser() -> Result<ArgParser, String> {
    Ok(ArgParser::new()
        .arg("key")?
        .arg("op")?
        .arg("value")?
        .min_args(3)?)
}

fn parse_args(args: &[Value]) -> Result<Args, String> {
    let parser = get_parser().unwrap();
    let parsed = parser.parse_args(args)?;
    Ok(Args {
        key: parsed.get("key").map_err(|e| e.to_string())?.unwrap(),
        op: parsed.get("op").map_err(|e| e.to_string())?.unwrap(),
        value: parsed.get_value("value").unwrap().clone(),
    })
}

pub fn shell_set(args: &[Value], ctx: &mut ShellContext, _builtin: &ShellBuiltin) -> i32 {
    let args = match parse_args(args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            return ExitStatus::InvalidArgument as i32;
        }
    };

    let result = match args.op.as_str() {
        "=" => {
            // Simple assignment
            Ok(args.value)
        }
        "+=" => {
            // Addition assignment
            if let Some(current) = ctx.variables.get(&args.key) {
                perform_arithmetic_operation(current, &args.value, |a, b| a + b)
            } else {
                Ok(args.value)
            }
        }
        "-=" => {
            // Subtraction assignment
            if let Some(current) = ctx.variables.get(&args.key) {
                perform_arithmetic_operation(current, &args.value, |a, b| a - b)
            } else {
                // If variable doesn't exist, treat as 0 - value
                perform_arithmetic_operation(&Value::Int(0), &args.value, |a, b| a - b)
            }
        }
        "*=" => {
            // Multiplication assignment
            if let Some(current) = ctx.variables.get(&args.key) {
                perform_arithmetic_operation(current, &args.value, |a, b| a * b)
            } else {
                // If variable doesn't exist, treat as 0 * value = 0
                Ok(Value::Int(0))
            }
        }
        "/=" => {
            // Division assignment
            if let Some(current) = ctx.variables.get(&args.key) {
                perform_division_operation(current, &args.value)
            } else {
                // If variable doesn't exist, treat as 0 / value = 0 (if value != 0)
                perform_division_operation(&Value::Int(0), &args.value)
            }
        }
        "%=" => {
            // Modulo assignment
            if let Some(current) = ctx.variables.get(&args.key) {
                perform_modulo_operation(current, &args.value)
            } else {
                // If variable doesn't exist, treat as 0 % value = 0 (if value != 0)
                perform_modulo_operation(&Value::Int(0), &args.value)
            }
        }
        _ => {
            eprintln!("{}: unsupported operator '{}'", COMMAND.name, args.op);
            eprintln!("Supported operators: =, +=, -=, *=, /=, %=");
            return ExitStatus::InvalidArgument as i32;
        }
    };

    match result {
        Ok(value) => {
            ctx.variables.insert(args.key, value);
            ExitStatus::Success as i32
        }
        Err(e) => {
            eprintln!("{}: {}", COMMAND.name, e);
            match e.as_str() {
                s if s.contains("division by zero") || s.contains("modulo by zero") => {
                    ExitStatus::DivisionByZero as i32
                }
                _ => ExitStatus::IncompatibleTypes as i32,
            }
        }
    }
}

fn perform_arithmetic_operation<F>(left: &Value, right: &Value, op: F) -> Result<Value, String>
where
    F: Fn(f64, f64) -> f64,
{
    let left_num = value_to_number(left)?;
    let right_num = value_to_number(right)?;
    let result = op(left_num, right_num);

    // Preserve integer type if both operands can be considered integers and result is whole
    let left_is_integer = matches!(left, Value::Int(_)) || (matches!(left, Value::Bool(_)));
    let right_is_integer = matches!(right, Value::Int(_)) || (matches!(right, Value::Bool(_)));

    if left_is_integer && right_is_integer && result.fract() == 0.0 {
        Ok(Value::Int(result as i64))
    } else {
        Ok(Value::Float(result))
    }
}

fn perform_division_operation(left: &Value, right: &Value) -> Result<Value, String> {
    let left_num = value_to_number(left)?;
    let right_num = value_to_number(right)?;

    if right_num == 0.0 {
        return Err("division by zero".to_string());
    }

    let result = left_num / right_num;

    // Preserve integer type if both operands can be considered integers and result is whole
    let left_is_integer = matches!(left, Value::Int(_)) || (matches!(left, Value::Bool(_)));
    let right_is_integer = matches!(right, Value::Int(_)) || (matches!(right, Value::Bool(_)));

    if left_is_integer && right_is_integer && result.fract() == 0.0 {
        Ok(Value::Int(result as i64))
    } else {
        Ok(Value::Float(result))
    }
}

fn perform_modulo_operation(left: &Value, right: &Value) -> Result<Value, String> {
    let left_num = value_to_number(left)?;
    let right_num = value_to_number(right)?;

    if right_num == 0.0 {
        return Err("modulo by zero".to_string());
    }

    let result = left_num % right_num;

    // Preserve integer type if both operands can be considered integers
    let left_is_integer = matches!(left, Value::Int(_)) || (matches!(left, Value::Bool(_)));
    let right_is_integer = matches!(right, Value::Int(_)) || (matches!(right, Value::Bool(_)));

    if left_is_integer && right_is_integer {
        Ok(Value::Int(result as i64))
    } else {
        Ok(Value::Float(result))
    }
}

fn value_to_number(value: &Value) -> Result<f64, String> {
    match value {
        Value::Int(i) => Ok(*i as f64),
        Value::Float(f) => Ok(*f),
        Value::Str(s) => s
            .parse::<f64>()
            .map_err(|_| format!("cannot convert '{}' to number", s)),
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::shell::ShellContext;

    #[test]
    fn test_assignment_operator() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Test = operator
        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("=".to_string()),
            Value::Int(42),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("x"), Some(&Value::Int(42)));
    }

    #[test]
    fn test_addition_assignment() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Set initial value
        ctx.variables.insert("x".to_string(), Value::Int(10));

        // Test += operator
        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("+=".to_string()),
            Value::Int(5),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("x"), Some(&Value::Int(15)));

        // Test += with floats
        ctx.variables.insert("y".to_string(), Value::Float(3.5));
        let args = vec![
            Value::Str("y".to_string()),
            Value::Str("+=".to_string()),
            Value::Float(1.5),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("y"), Some(&Value::Float(5.0)));

        // Test += on non-existing variable
        let args = vec![
            Value::Str("z".to_string()),
            Value::Str("+=".to_string()),
            Value::Int(100),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("z"), Some(&Value::Int(100)));
    }

    #[test]
    fn test_subtraction_assignment() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Set initial value
        ctx.variables.insert("x".to_string(), Value::Int(10));

        // Test -= operator
        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("-=".to_string()),
            Value::Int(3),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("x"), Some(&Value::Int(7)));

        // Test -= on non-existing variable (should be 0 - value)
        let args = vec![
            Value::Str("y".to_string()),
            Value::Str("-=".to_string()),
            Value::Int(5),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("y"), Some(&Value::Int(-5)));
    }

    #[test]
    fn test_multiplication_assignment() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Set initial value
        ctx.variables.insert("x".to_string(), Value::Int(6));

        // Test *= operator
        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("*=".to_string()),
            Value::Int(7),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("x"), Some(&Value::Int(42)));

        // Test *= with float
        ctx.variables.insert("y".to_string(), Value::Float(2.5));
        let args = vec![
            Value::Str("y".to_string()),
            Value::Str("*=".to_string()),
            Value::Float(4.0),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("y"), Some(&Value::Float(10.0)));

        // Test *= on non-existing variable (should be 0)
        let args = vec![
            Value::Str("z".to_string()),
            Value::Str("*=".to_string()),
            Value::Int(100),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("z"), Some(&Value::Int(0)));
    }

    #[test]
    fn test_division_assignment() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Set initial value
        ctx.variables.insert("x".to_string(), Value::Int(20));

        // Test /= operator
        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("/=".to_string()),
            Value::Int(4),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("x"), Some(&Value::Int(5)));

        // Test /= with float result
        ctx.variables.insert("y".to_string(), Value::Int(7));
        let args = vec![
            Value::Str("y".to_string()),
            Value::Str("/=".to_string()),
            Value::Int(2),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("y"), Some(&Value::Float(3.5)));

        // Test division by zero
        ctx.variables.insert("z".to_string(), Value::Int(10));
        let args = vec![
            Value::Str("z".to_string()),
            Value::Str("/=".to_string()),
            Value::Int(0),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 4); // DivisionByZero exit status
    }

    #[test]
    fn test_modulo_assignment() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Set initial value
        ctx.variables.insert("x".to_string(), Value::Int(17));

        // Test %= operator
        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("%=".to_string()),
            Value::Int(5),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("x"), Some(&Value::Int(2)));

        // Test modulo by zero
        ctx.variables.insert("y".to_string(), Value::Int(10));
        let args = vec![
            Value::Str("y".to_string()),
            Value::Str("%=".to_string()),
            Value::Int(0),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 4); // DivisionByZero exit status
    }

    #[test]
    fn test_mixed_types() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Test int + float = float
        ctx.variables.insert("x".to_string(), Value::Int(5));
        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("+=".to_string()),
            Value::Float(2.5),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("x"), Some(&Value::Float(7.5)));

        // Test bool operations (true = 1, false = 0)
        ctx.variables.insert("y".to_string(), Value::Bool(true));
        let args = vec![
            Value::Str("y".to_string()),
            Value::Str("+=".to_string()),
            Value::Int(5),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("y"), Some(&Value::Int(6)));
    }

    #[test]
    fn test_string_to_number_conversion() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Test string number conversion
        ctx.variables
            .insert("x".to_string(), Value::Str("10".to_string()));
        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("+=".to_string()),
            Value::Str("5".to_string()),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("x"), Some(&Value::Float(15.0)));

        // Test invalid string conversion
        ctx.variables
            .insert("y".to_string(), Value::Str("hello".to_string()));
        let args = vec![
            Value::Str("y".to_string()),
            Value::Str("+=".to_string()),
            Value::Int(5),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 3); // IncompatibleTypes exit status
    }

    #[test]
    fn test_unsupported_operator() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("**=".to_string()),
            Value::Int(2),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 2); // InvalidArgument exit status
    }

    #[test]
    fn test_type_preservation() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Integer operations should preserve integer type when result is whole
        ctx.variables.insert("x".to_string(), Value::Int(10));
        let args = vec![
            Value::Str("x".to_string()),
            Value::Str("/=".to_string()),
            Value::Int(2),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert!(matches!(ctx.variables.get("x"), Some(Value::Int(5))));

        // Integer operations should become float when result is not whole
        ctx.variables.insert("y".to_string(), Value::Int(7));
        let args = vec![
            Value::Str("y".to_string()),
            Value::Str("/=".to_string()),
            Value::Int(2),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert!(matches!(ctx.variables.get("y"), Some(Value::Float(f)) if *f == 3.5));
    }

    #[test]
    fn test_comprehensive_assignment_operations() {
        let mut ctx = ShellContext::new();
        let builtin = crate::utils::shell::ShellBuiltin::new();

        // Test comprehensive workflow with all operators

        // Start with assignment
        let args = vec![
            Value::Str("counter".to_string()),
            Value::Str("=".to_string()),
            Value::Int(10),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("counter"), Some(&Value::Int(10)));

        // Add to counter
        let args = vec![
            Value::Str("counter".to_string()),
            Value::Str("+=".to_string()),
            Value::Int(5),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("counter"), Some(&Value::Int(15)));

        // Multiply counter
        let args = vec![
            Value::Str("counter".to_string()),
            Value::Str("*=".to_string()),
            Value::Int(2),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("counter"), Some(&Value::Int(30)));

        // Divide counter
        let args = vec![
            Value::Str("counter".to_string()),
            Value::Str("/=".to_string()),
            Value::Int(3),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("counter"), Some(&Value::Int(10)));

        // Get modulo
        let args = vec![
            Value::Str("counter".to_string()),
            Value::Str("%=".to_string()),
            Value::Int(3),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("counter"), Some(&Value::Int(1)));

        // Subtract to get negative
        let args = vec![
            Value::Str("counter".to_string()),
            Value::Str("-=".to_string()),
            Value::Int(5),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("counter"), Some(&Value::Int(-4)));

        // Test with float operations
        let args = vec![
            Value::Str("pi".to_string()),
            Value::Str("=".to_string()),
            Value::Float(3.14159),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);

        let args = vec![
            Value::Str("pi".to_string()),
            Value::Str("*=".to_string()),
            Value::Int(2),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("pi"), Some(&Value::Float(6.28318)));

        // Test string number operations
        let args = vec![
            Value::Str("str_num".to_string()),
            Value::Str("=".to_string()),
            Value::Str("100".to_string()),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);

        let args = vec![
            Value::Str("str_num".to_string()),
            Value::Str("+=".to_string()),
            Value::Str("50".to_string()),
        ];
        let result = shell_set(&args, &mut ctx, &builtin);
        assert_eq!(result, 0);
        assert_eq!(ctx.variables.get("str_num"), Some(&Value::Float(150.0)));
    }
}
