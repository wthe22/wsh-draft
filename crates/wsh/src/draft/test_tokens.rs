use std::collections::HashMap;

use wsh::utils::dtypes::Value;
use wsh::utils::tokens::tokenize_with_variables;

#[test]
fn test_basic_tokenization() {
    let vars = HashMap::new();
    let tokens = tokenize_with_variables("hello world 123", &vars);

    assert_eq!(tokens.len(), 3);
    assert!(matches!(tokens[0], Value::Str(ref s) if s == "hello"));
    assert!(matches!(tokens[1], Value::Str(ref s) if s == "world"));
    assert!(matches!(tokens[2], Value::Int(123)));
}

#[test]
fn test_unquoted_variable_with_braces() {
    let mut vars = HashMap::new();
    vars.insert("NUM".to_string(), Value::Int(42));
    vars.insert("FLAG".to_string(), Value::Bool(true));
    vars.insert("PI".to_string(), Value::Float(3.14));

    let tokens = tokenize_with_variables("${NUM} ${FLAG} ${PI}", &vars);

    assert_eq!(tokens.len(), 3);
    assert!(matches!(tokens[0], Value::Int(42)));
    assert!(matches!(tokens[1], Value::Bool(true)));
    assert!(matches!(tokens[2], Value::Float(f) if (f - 3.14).abs() < f64::EPSILON));
}

#[test]
fn test_fstring_variable_expansion() {
    let mut vars = HashMap::new();
    vars.insert("USER".to_string(), Value::Str("Alice".to_string()));
    vars.insert("NUM".to_string(), Value::Int(42));

    let tokens = tokenize_with_variables("$\"Hello {USER}, your number is {NUM}\"", &vars);

    assert_eq!(tokens.len(), 1);
    assert!(matches!(tokens[0], Value::Str(ref s) if s == "Hello Alice, your number is 42"));
}

#[test]
fn test_undefined_variables() {
    let vars = HashMap::new();

    let tokens = tokenize_with_variables("${UNDEFINED}", &vars);

    assert_eq!(tokens.len(), 1);
    assert!(matches!(tokens[0], Value::Str(ref s) if s == "${UNDEFINED}"));
}

#[test]
fn test_escaped_quotes_in_string() {
    let vars = HashMap::new();
    let tokens = tokenize_with_variables("\"hello \\\"world\\\"\"", &vars);

    assert_eq!(tokens.len(), 1);
    assert!(matches!(tokens[0], Value::Str(ref s) if s == "hello \"world\""));
}

#[test]
fn test_empty_input() {
    let vars = HashMap::new();
    let tokens = tokenize_with_variables("", &vars);

    assert_eq!(tokens.len(), 0);
}

#[test]
fn test_only_whitespace() {
    let vars = HashMap::new();
    let tokens = tokenize_with_variables("   \t  ", &vars);

    assert_eq!(tokens.len(), 0);
}

#[test]
fn test_variable_types_preservation() {
    let mut vars = HashMap::new();
    vars.insert("STR".to_string(), Value::Str("hello".to_string()));
    vars.insert("INT".to_string(), Value::Int(-123));
    vars.insert("FLOAT".to_string(), Value::Float(3.14159));
    vars.insert("BOOL_T".to_string(), Value::Bool(true));
    vars.insert("BOOL_F".to_string(), Value::Bool(false));

    let tokens = tokenize_with_variables("${STR} ${INT} ${FLOAT} ${BOOL_T} ${BOOL_F}", &vars);

    assert_eq!(tokens.len(), 5);
    assert!(matches!(tokens[0], Value::Str(ref s) if s == "hello"));
    assert!(matches!(tokens[1], Value::Int(-123)));
    assert!(matches!(tokens[2], Value::Float(f) if (f - 3.14159).abs() < f64::EPSILON));
    assert!(matches!(tokens[3], Value::Bool(true)));
    assert!(matches!(tokens[4], Value::Bool(false)));
}

#[test]
fn test_mixed_content() {
    let mut vars = HashMap::new();
    vars.insert("CMD".to_string(), Value::Str("echo".to_string()));
    vars.insert("COUNT".to_string(), Value::Int(42));

    let tokens = tokenize_with_variables("${CMD} -n ${COUNT}", &vars);

    assert_eq!(tokens.len(), 3);
    assert!(matches!(tokens[0], Value::Str(ref s) if s == "echo"));
    assert!(matches!(tokens[1], Value::Str(ref s) if s == "-n"));
    assert!(matches!(tokens[2], Value::Int(42)));
}

#[test]
fn test_fstring_vs_variable_behavior() {
    let mut vars = HashMap::new();
    vars.insert("NUM".to_string(), Value::Int(123));

    // Unquoted variable: preserves type
    let unquoted_tokens = tokenize_with_variables("${NUM}", &vars);
    assert_eq!(unquoted_tokens.len(), 1);
    assert!(matches!(unquoted_tokens[0], Value::Int(123)));

    // F-string: expands to string
    let fstring_tokens = tokenize_with_variables("$\"{NUM}\"", &vars);
    assert_eq!(fstring_tokens.len(), 1);
    assert!(matches!(fstring_tokens[0], Value::Str(ref s) if s == "123"));

    // F-string with mixed content
    let mixed_tokens = tokenize_with_variables("$\"Value: {NUM}\"", &vars);
    assert_eq!(mixed_tokens.len(), 1);
    assert!(matches!(mixed_tokens[0], Value::Str(ref s) if s == "Value: 123"));
}

#[test]
fn test_single_quoted_string() {
    let vars = HashMap::new();
    let tokens = tokenize_with_variables("'hello world'", &vars);

    assert_eq!(tokens.len(), 1);
    assert!(matches!(tokens[0], Value::Str(ref s) if s == "hello world"));
}
