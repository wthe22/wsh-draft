use crate::dtypes::scalar::ConversionError;
use crate::dtypes::scalar::Scalar;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    Str(String),
    Int(i64),
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Key::Str(s) => write!(f, "{}", s),
            Key::Int(i) => write!(f, "{}", i),
        }
    }
}

impl Key {
    // ============ Convenient constructors ============

    pub fn str(s: impl Into<String>) -> Self {
        Key::Str(s.into())
    }

    pub fn int(i: i64) -> Self {
        Key::Int(i)
    }

    // ============ Core methods ============

    pub fn type_name(&self) -> &'static str {
        match self {
            Key::Str(_) => "str",
            Key::Int(_) => "int",
        }
    }

    pub fn from_string(input: &str) -> Self {
        if let Ok(i) = input.parse::<i64>() {
            Key::Int(i)
        } else {
            Key::Str(input.to_string())
        }
    }

    pub fn parse<T>(&self) -> Result<T, ConversionError>
    where
        T: TryFrom<Key, Error = ConversionError>,
    {
        T::try_from(self.clone())
    }
}

// ============ Key <-> Scalar conversions ============

impl TryFrom<Scalar> for Key {
    type Error = ConversionError;

    fn try_from(scalar: Scalar) -> Result<Self, Self::Error> {
        match scalar {
            Scalar::Str(s) => Ok(Key::Str(s)),
            Scalar::Int(i) => Ok(Key::Int(i)),
            _ => Err(ConversionError::IncompatibleType {
                from: scalar.type_name(),
                to: "Key",
            }),
        }
    }
}

impl From<Key> for Scalar {
    fn from(key: Key) -> Self {
        match key {
            Key::Str(s) => Scalar::Str(s),
            Key::Int(i) => Scalar::Int(i),
        }
    }
}

// ============ From Rust types -> Key ============

impl From<String> for Key {
    fn from(s: String) -> Self {
        Key::Str(s)
    }
}

impl From<&str> for Key {
    fn from(s: &str) -> Self {
        Key::Str(s.to_string())
    }
}

impl From<i64> for Key {
    fn from(i: i64) -> Self {
        Key::Int(i)
    }
}
