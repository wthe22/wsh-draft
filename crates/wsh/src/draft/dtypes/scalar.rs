#[derive(Debug, Clone, PartialEq)]
pub enum ConversionError {
    /// Cannot convert between incompatible types
    IncompatibleType {
        from: &'static str,
        to: &'static str,
    },
    OutOfRange {
        target_type: &'static str,
    },
    ParseFailed {
        target_type: &'static str,
    },
    EmptyString {
        target_type: &'static str,
    },
    MultipleCharacters,
}

impl std::fmt::Display for ConversionError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::IncompatibleType { from, to } => {
                write!(f, "cannot convert {} to {}", from, to)
            }
            Self::OutOfRange { target_type } => {
                write!(f, "value out of range for {}", target_type)
            }
            Self::ParseFailed { target_type } => {
                write!(f, "failed to parse string as {}", target_type)
            }
            Self::EmptyString { target_type } => {
                write!(f, "cannot convert empty string to {}", target_type)
            }
            Self::MultipleCharacters => {
                write!(f, "string contains more than one character")
            }
        }
    }
}

impl std::error::Error for ConversionError {}

#[derive(Debug, Clone, PartialEq)]
pub enum Scalar {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
}

impl std::fmt::Display for Scalar {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Scalar::Str(s) => write!(f, "{}", s),
            Scalar::Int(i) => write!(f, "{}", i),
            Scalar::Float(fl) => write!(f, "{}", fl),
            Scalar::Bool(b) => write!(f, "{}", b),
        }
    }
}

impl Scalar {
    // ============ Convenient constructors ============

    pub fn str(s: impl Into<String>) -> Self {
        Scalar::Str(s.into())
    }

    pub fn int(i: i64) -> Self {
        Scalar::Int(i)
    }

    pub fn float(f: f64) -> Self {
        Scalar::Float(f)
    }

    pub fn bool(b: bool) -> Self {
        Scalar::Bool(b)
    }

    // ============ Core methods ============

    pub fn type_name(&self) -> &'static str {
        match self {
            Scalar::Str(_) => "str",
            Scalar::Int(_) => "int",
            Scalar::Float(_) => "float",
            Scalar::Bool(_) => "bool",
        }
    }

    pub fn from_string(input: &str) -> Self {
        if input == "true" {
            Scalar::Bool(true)
        } else if input == "false" {
            Scalar::Bool(false)
        } else if let Ok(i) = input.parse::<i64>() {
            Scalar::Int(i)
        } else if let Ok(f) = input.parse::<f64>() {
            Scalar::Float(f)
        } else {
            Scalar::Str(input.to_string())
        }
    }

    pub fn parse<T>(&self) -> Result<T, ConversionError>
    where
        T: TryFrom<Scalar, Error = ConversionError>,
    {
        T::try_from(self.clone())
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Scalar::Bool(b) => *b,
            Scalar::Int(i) => *i != 0,
            Scalar::Float(f) => *f != 0.0,
            Scalar::Str(s) => !s.is_empty(),
        }
    }

    pub fn is_falsy(&self) -> bool {
        !self.is_truthy()
    }
}

// ============ From Rust types -> Scalar ============

impl From<String> for Scalar {
    fn from(s: String) -> Self {
        Scalar::Str(s)
    }
}

impl From<&str> for Scalar {
    fn from(s: &str) -> Self {
        Scalar::Str(s.to_string())
    }
}

impl From<i64> for Scalar {
    fn from(i: i64) -> Self {
        Scalar::Int(i)
    }
}

impl From<f64> for Scalar {
    fn from(f: f64) -> Self {
        Scalar::Float(f)
    }
}

impl From<bool> for Scalar {
    fn from(b: bool) -> Self {
        Scalar::Bool(b)
    }
}

// ============ TryFrom Scalar -> Rust types ============

fn try_to_integer<T>(scalar: Scalar, target_type: &'static str) -> Result<T, ConversionError>
where
    T: TryFrom<i64> + std::str::FromStr,
    T::Error: std::fmt::Display,
    <T as std::str::FromStr>::Err: std::fmt::Display,
{
    match scalar {
        Scalar::Int(i) => T::try_from(i).map_err(|_| ConversionError::OutOfRange { target_type }),
        Scalar::Float(f) => {
            let truncated = f.trunc() as i64;
            T::try_from(truncated).map_err(|_| ConversionError::OutOfRange { target_type })
        }
        Scalar::Str(s) => s
            .parse::<T>()
            .map_err(|_| ConversionError::ParseFailed { target_type }),
        _ => Err(ConversionError::IncompatibleType {
            from: scalar.type_name(),
            to: target_type,
        }),
    }
}

macro_rules! impl_try_from_scalar_for_int {
    ($($t:ty),*) => {
        $(
            impl TryFrom<Scalar> for $t {
                type Error = ConversionError;
                fn try_from(scalar: Scalar) -> Result<Self, Self::Error> {
                    try_to_integer(scalar, stringify!($t))
                }
            }
        )*
    };
}

impl_try_from_scalar_for_int!(i8, i16, i32, i64, u8, u16, u32, u64, usize);

macro_rules! impl_try_from_scalar_for_float {
    ($($t:ty),*) => {
        $(
            impl TryFrom<Scalar> for $t {
                type Error = ConversionError;
                fn try_from(scalar: Scalar) -> Result<Self, Self::Error> {
                    match scalar {
                        Scalar::Float(f) => Ok(f as $t),
                        Scalar::Int(i) => Ok(i as $t),
                        Scalar::Str(s) => s.parse::<$t>().map_err(|_| ConversionError::ParseFailed {
                            target_type: stringify!($t),
                        }),
                        _ => Err(ConversionError::IncompatibleType {
                            from: scalar.type_name(),
                            to: stringify!($t),
                        }),
                    }
                }
            }
        )*
    };
}

impl_try_from_scalar_for_float!(f32, f64);

impl TryFrom<Scalar> for bool {
    type Error = ConversionError;
    fn try_from(scalar: Scalar) -> Result<Self, Self::Error> {
        match scalar {
            Scalar::Bool(b) => Ok(b),
            Scalar::Str(s) => match s.as_str() {
                "true" => Ok(true),
                "false" => Ok(false),
                _ => Err(ConversionError::ParseFailed {
                    target_type: "bool",
                }),
            },
            Scalar::Int(i) => Ok(i != 0),
            Scalar::Float(f) => Ok(f != 0.0),
        }
    }
}

impl TryFrom<Scalar> for String {
    type Error = ConversionError;
    fn try_from(scalar: Scalar) -> Result<Self, Self::Error> {
        Ok(scalar.to_string())
    }
}

impl TryFrom<Scalar> for char {
    type Error = ConversionError;
    fn try_from(scalar: Scalar) -> Result<Self, Self::Error> {
        match scalar {
            Scalar::Str(s) => {
                let mut chars = s.chars();
                let first = chars.next().ok_or(ConversionError::EmptyString {
                    target_type: "char",
                })?;
                if chars.next().is_some() {
                    return Err(ConversionError::MultipleCharacters);
                }
                Ok(first)
            }
            _ => Err(ConversionError::IncompatibleType {
                from: scalar.type_name(),
                to: "char",
            }),
        }
    }
}
