use crate::dtypes::key::Key;
use crate::dtypes::scalar::ConversionError;
use crate::dtypes::scalar::Scalar;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Scalar(Scalar),
    List(Vec<Value>),
    Map(HashMap<Key, Value>),
}

impl std::fmt::Display for Value {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Value::Scalar(s) => write!(formatter, "{}", s),
            Value::List(items) => {
                let items_str: Vec<String> = items.iter().map(|v| v.to_string()).collect();
                write!(formatter, "[{}]", items_str.join(", "))
            }
            Value::Map(map) => {
                let pairs: Vec<String> = map.iter().map(|(k, v)| format!("{}: {}", k, v)).collect();
                write!(formatter, "{{{}}}", pairs.join(", "))
            }
        }
    }
}

impl Value {
    // ============ Convenient constructors ============

    pub fn str(s: impl Into<String>) -> Self {
        Value::Scalar(Scalar::Str(s.into()))
    }

    pub fn int(i: i64) -> Self {
        Value::Scalar(Scalar::Int(i))
    }

    pub fn float(f: f64) -> Self {
        Value::Scalar(Scalar::Float(f))
    }

    pub fn bool(b: bool) -> Self {
        Value::Scalar(Scalar::Bool(b))
    }

    pub fn list(items: Vec<Value>) -> Self {
        Value::List(items)
    }

    pub fn map(map: HashMap<Key, Value>) -> Self {
        Value::Map(map)
    }

    pub fn list_from<T>(items: impl IntoIterator<Item = T>) -> Self
    where
        T: Into<Value>,
    {
        Value::List(items.into_iter().map(|item| item.into()).collect())
    }

    // ============ Core methods ============

    pub fn parse<T>(&self) -> Result<T, ConversionError>
    where
        T: TryFrom<Value, Error = ConversionError>,
    {
        T::try_from(self.clone())
    }

    pub fn from_string(input: &str) -> Self {
        Value::Scalar(Scalar::from_string(input))
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Scalar(s) => s.type_name(),
            Value::List(_) => "list",
            Value::Map(_) => "map",
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Scalar(s) => s.is_truthy(),
            Value::List(items) => !items.is_empty(),
            Value::Map(map) => !map.is_empty(),
        }
    }

    pub fn is_falsy(&self) -> bool {
        !self.is_truthy()
    }

    pub fn starts_with(&self, prefix: &str) -> bool {
        match self {
            Value::Scalar(s) => s.to_string().starts_with(prefix),
            _ => false,
        }
    }
}

// ============ From * -> Value ============

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::str(s)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::str(s)
    }
}

impl From<i64> for Value {
    fn from(i: i64) -> Self {
        Value::int(i)
    }
}

impl From<f64> for Value {
    fn from(f: f64) -> Self {
        Value::float(f)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::bool(b)
    }
}

impl<T> From<Vec<T>> for Value
where
    T: Into<Value>,
{
    fn from(items: Vec<T>) -> Self {
        Value::List(items.into_iter().map(|item| item.into()).collect())
    }
}

// ============ TryFrom Value -> * ============

macro_rules! impl_try_from_value {
    ($($t:ty),*) => {
        $(
            impl TryFrom<Value> for $t {
                type Error = ConversionError;
                fn try_from(value: Value) -> Result<Self, Self::Error> {
                    match value {
                        Value::Scalar(s) => <$t>::try_from(s),
                        _ => Err(ConversionError::IncompatibleType {
                            from: value.type_name(),
                            to: stringify!($t),
                        }),
                    }
                }
            }
        )*
    };
}

impl_try_from_value!(
    i8, i16, i32, i64, u8, u16, u32, u64, usize, f32, f64, bool, char
);

impl TryFrom<Value> for String {
    type Error = ConversionError;
    fn try_from(value: Value) -> Result<Self, Self::Error> {
        Ok(value.to_string())
    }
}

impl TryFrom<Value> for Scalar {
    type Error = ConversionError;
    fn try_from(value: Value) -> Result<Self, Self::Error> {
        match value {
            Value::Scalar(s) => Ok(s),
            _ => Err(ConversionError::IncompatibleType {
                from: value.type_name(),
                to: "Scalar",
            }),
        }
    }
}

impl TryFrom<Value> for Key {
    type Error = ConversionError;
    fn try_from(value: Value) -> Result<Self, Self::Error> {
        match value {
            Value::Scalar(s) => Key::try_from(s),
            _ => Err(ConversionError::IncompatibleType {
                from: value.type_name(),
                to: "Key",
            }),
        }
    }
}

// ============ Collection conversions ============

impl<T> TryFrom<Value> for Vec<T>
where
    T: TryFrom<Value, Error = ConversionError>,
{
    type Error = ConversionError;
    fn try_from(value: Value) -> Result<Self, Self::Error> {
        match value {
            Value::List(items) => items.into_iter().map(T::try_from).collect(),
            _ => Err(ConversionError::IncompatibleType {
                from: value.type_name(),
                to: "Vec",
            }),
        }
    }
}

impl<T> TryFrom<Value> for HashMap<Key, T>
where
    T: TryFrom<Value, Error = ConversionError>,
{
    type Error = ConversionError;
    fn try_from(value: Value) -> Result<Self, Self::Error> {
        match value {
            Value::Map(map) => map
                .into_iter()
                .map(|(k, v)| T::try_from(v).map(|converted| (k, converted)))
                .collect(),
            _ => Err(ConversionError::IncompatibleType {
                from: value.type_name(),
                to: "HashMap",
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec_to_value_conversion() {
        // Vec<String> to Value
        let strings = vec!["hello".to_string(), "world".to_string()];
        let value: Value = strings.into();
        assert_eq!(
            value,
            Value::list(vec![Value::str("hello"), Value::str("world")])
        );

        // Vec<&str> to Value
        let value: Value = vec!["a", "b", "c"].into();
        assert_eq!(
            value,
            Value::list(vec![Value::str("a"), Value::str("b"), Value::str("c")])
        );

        // Vec<i64> to Value
        let value: Value = vec![1, 2, 3].into();
        assert_eq!(
            value,
            Value::list(vec![Value::int(1), Value::int(2), Value::int(3)])
        );

        // Vec<bool> to Value
        let value: Value = vec![true, false].into();
        assert_eq!(
            value,
            Value::list(vec![Value::bool(true), Value::bool(false)])
        );
    }

    #[test]
    fn test_vec_to_vec_value_conversion() {
        // Vec<String> to Vec<Value>
        let strings = vec!["hello".to_string(), "world".to_string()];
        let values: Vec<Value> = strings.into_iter().map(Into::into).collect();
        assert_eq!(values, vec![Value::str("hello"), Value::str("world")]);

        // Vec<i64> to Vec<Value>
        let numbers = vec![1, 2, 3];
        let values: Vec<Value> = numbers.into_iter().map(Into::into).collect();
        assert_eq!(values, vec![Value::int(1), Value::int(2), Value::int(3)]);
    }

    #[test]
    fn test_list_from_method() {
        // From Vec
        let value = Value::list_from(vec!["a", "b", "c"]);
        assert_eq!(
            value,
            Value::list(vec![Value::str("a"), Value::str("b"), Value::str("c")])
        );

        // From array
        let value = Value::list_from(["x", "y", "z"]);
        assert_eq!(
            value,
            Value::list(vec![Value::str("x"), Value::str("y"), Value::str("z")])
        );

        // From range
        let value = Value::list_from(1..4);
        assert_eq!(
            value,
            Value::list(vec![Value::int(1), Value::int(2), Value::int(3)])
        );
    }
}
