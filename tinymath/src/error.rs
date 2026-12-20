use std::fmt;

// ShapeError отвечает за ошибки создания матриц
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapeError {
    DataLengthMismatch { expected: usize, actual: usize },
    DimensionOverflow,
}

impl fmt::Display for ShapeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::DataLengthMismatch { expected, actual } => {
                write!(f, "Expected {expected} elements, but got {actual}")
            }

            Self::DimensionOverflow => {
                write!(f, "Matrix dimensions overflow usize")
            }
        }
    }
}

impl std::error::Error for ShapeError {}

// DotError отвечает за ошибки при выполнении умножения
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DotError {
    DimensionMismatch { left: usize, right: usize },
    Shape(ShapeError),
}

impl fmt::Display for DotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch { left, right } => {
                write!(f, "Incompatible dimensions: {left} != {right}")
            }

            Self::Shape(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for DotError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Shape(error) => Some(error),
            Self::DimensionMismatch { .. } => None,
        }
    }
}

impl From<ShapeError> for DotError {
    fn from(error: ShapeError) -> Self {
        Self::Shape(error)
    }
}
