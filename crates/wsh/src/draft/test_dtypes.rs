use wsh2::dtypes::{ConversionError, Key, Scalar, Value};

#[test]
fn test_key_from_string() {
    assert_eq!(Key::from_string("hello"), Key::Str("hello".to_string()));
    assert_eq!(Key::from_string("123"), Key::Int(123));
}

#[test]
fn test_value_from_string() {
    assert_eq!(
        Value::from_string("hello"),
        Value::Scalar(Scalar::Str("hello".to_string()))
    );
    assert_eq!(Value::from_string("123"), Value::Scalar(Scalar::Int(123)));
    assert_eq!(
        Value::from_string("3.14"),
        Value::Scalar(Scalar::Float(3.14))
    );
    assert_eq!(
        Value::from_string("true"),
        Value::Scalar(Scalar::Bool(true))
    );
    assert_eq!(
        Value::from_string("false"),
        Value::Scalar(Scalar::Bool(false))
    );
}

#[test]
fn test_value_convenience_constructors() {
    assert_eq!(
        Value::str("hello"),
        Value::Scalar(Scalar::Str("hello".to_string()))
    );
    assert_eq!(Value::int(123), Value::Scalar(Scalar::Int(123)));
    assert_eq!(Value::float(3.14), Value::Scalar(Scalar::Float(3.14)));
    assert_eq!(Value::bool(true), Value::Scalar(Scalar::Bool(true)));
}

#[test]
fn test_parse_float_types() {
    let float_val = Value::float(3.14);
    let f32_result: f32 = float_val.parse().unwrap();
    assert!((f32_result - 3.14).abs() < f32::EPSILON);

    let f64_result: f64 = float_val.parse().unwrap();
    assert!((f64_result - 3.14).abs() < f64::EPSILON);

    let int_val = Value::int(42);
    let f64_from_int: f64 = int_val.parse().unwrap();
    assert_eq!(f64_from_int, 42.0);
}

#[test]
fn test_parse_bool() {
    let expected = true;
    let given = Value::bool(expected);
    let result: bool = given.parse().unwrap();
    assert_eq!(result, true);

    let expected = false;
    let given = Value::bool(expected);
    let result: bool = given.parse().unwrap();
    assert_eq!(result, false);

    let expected = true;
    let given = Value::str(expected.to_string());
    let result: bool = given.parse().unwrap();
    assert_eq!(result, expected);

    let expected = false;
    let given = Value::str(expected.to_string());
    let result: bool = given.parse().unwrap();
    assert_eq!(result, expected);

    let given = Value::int(1);
    let result: bool = given.parse().unwrap();
    assert_eq!(result, true);

    let given = Value::int(0);
    let result: bool = given.parse().unwrap();
    assert_eq!(result, false);

    let given = Value::int(-1);
    let result: bool = given.parse().unwrap();
    assert_eq!(result, true);
}

#[test]
fn test_parse_string() {
    let expected = "hello";
    let given = Value::str(expected);
    let result: String = given.parse().unwrap();
    assert_eq!(result, expected);

    let expected = "42";
    let given = Value::int(expected.parse().unwrap());
    let result: String = given.parse().unwrap();
    assert_eq!(result, expected);

    let expected = "1.42";
    let given = Value::float(expected.parse().unwrap());
    let result: String = given.parse().unwrap();
    assert_eq!(result, expected);
}

#[test]
fn test_parse_char() {
    let expected = 'h';
    let given = Value::str(expected.to_string());
    let result: char = given.parse().unwrap();
    assert_eq!(result, expected);

    let given = Value::str("");
    let result: Result<char, ConversionError> = given.parse();
    assert!(result.is_err());
    assert!(matches!(
        result.unwrap_err(),
        ConversionError::EmptyString { .. },
    ));

    let given = Value::str("hello");
    let result: Result<char, ConversionError> = given.parse();
    assert!(result.is_err());
    assert!(matches!(
        result.unwrap_err(),
        ConversionError::MultipleCharacters,
    ));
}

#[test]
fn test_key_scalar_conversion() {
    let key = Key::str("hello");
    let scalar: Scalar = key.clone().into();
    assert_eq!(scalar, Scalar::Str("hello".to_string()));

    let key = Key::int(42);
    let scalar: Scalar = key.into();
    assert_eq!(scalar, Scalar::Int(42));

    // Scalar to Key
    let scalar = Scalar::Str("test".to_string());
    let key: Key = scalar.try_into().unwrap();
    assert_eq!(key, Key::Str("test".to_string()));

    let scalar = Scalar::Int(123);
    let key: Key = scalar.try_into().unwrap();
    assert_eq!(key, Key::Int(123));

    // Float and Bool cannot be converted to Key
    let scalar = Scalar::Float(3.14);
    let result: Result<Key, ConversionError> = scalar.try_into();
    assert!(result.is_err());

    let scalar = Scalar::Bool(true);
    let result: Result<Key, ConversionError> = scalar.try_into();
    assert!(result.is_err());
}

#[test]
fn test_value_key_conversion() {
    let value = Value::str("hello");
    let key: Key = value.parse().unwrap();
    assert_eq!(key, Key::Str("hello".to_string()));

    let value = Value::int(42);
    let key: Key = value.parse().unwrap();
    assert_eq!(key, Key::Int(42));

    // Float and Bool values cannot be converted to Key
    let value = Value::float(3.14);
    let result: Result<Key, ConversionError> = value.parse();
    assert!(result.is_err());

    let value = Value::bool(true);
    let result: Result<Key, ConversionError> = value.parse();
    assert!(result.is_err());
}

#[test]
fn test_scalar_convenience_constructors() {
    assert_eq!(Scalar::str("hello"), Scalar::Str("hello".to_string()));
    assert_eq!(Scalar::int(42), Scalar::Int(42));
    assert_eq!(Scalar::float(3.14), Scalar::Float(3.14));
    assert_eq!(Scalar::bool(true), Scalar::Bool(true));
}

#[test]
fn test_scalar_from_string() {
    assert_eq!(
        Scalar::from_string("hello"),
        Scalar::Str("hello".to_string())
    );
    assert_eq!(Scalar::from_string("123"), Scalar::Int(123));
    assert_eq!(Scalar::from_string("3.14"), Scalar::Float(3.14));
    assert_eq!(Scalar::from_string("true"), Scalar::Bool(true));
    assert_eq!(Scalar::from_string("false"), Scalar::Bool(false));
}

#[test]
fn test_scalar_truthy_falsy() {
    assert!(Scalar::Bool(true).is_truthy());
    assert!(Scalar::Bool(false).is_falsy());
    assert!(Scalar::Int(1).is_truthy());
    assert!(Scalar::Int(0).is_falsy());
    assert!(Scalar::Float(1.0).is_truthy());
    assert!(Scalar::Float(0.0).is_falsy());
    assert!(Scalar::Str("hello".to_string()).is_truthy());
    assert!(Scalar::Str("".to_string()).is_falsy());
}

#[test]
fn test_value_truthy_falsy() {
    assert!(Value::bool(true).is_truthy());
    assert!(Value::bool(false).is_falsy());
    assert!(Value::int(1).is_truthy());
    assert!(Value::int(0).is_falsy());
    assert!(Value::float(1.0).is_truthy());
    assert!(Value::float(0.0).is_falsy());
    assert!(Value::str("hello").is_truthy());
    assert!(Value::str("").is_falsy());
    assert!(Value::list(vec![Value::int(1)]).is_truthy());
    assert!(Value::list(vec![]).is_falsy());
}
