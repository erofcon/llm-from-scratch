#![forbid(unsafe_code)]

mod error;
mod matrix;
mod ops;
mod vector;

pub use error::{DotError, ShapeError};
pub use matrix::Matrix;
pub use vector::Vector;

pub use ops::dot::{dot, Dot};