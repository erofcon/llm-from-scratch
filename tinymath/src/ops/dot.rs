use crate::error::DotError;
use crate::matrix::Matrix;
use crate::vector::Vector;


// Общий интерфейс операции dot
pub trait Dot<Rhs = Self> {
    type Output;

    fn dot(&self, rhs: &Rhs) -> Result<Self::Output, DotError>;
}


// Универсальная функция dot
pub fn dot<A, B>(
    lhs: &A,
    rhs: &B,
) -> Result<<A as Dot<B>>::Output, DotError>
where
    A: Dot<B>,
{
    lhs.dot(rhs)
}


// --------------------------------------------------
// Vector · Vector
// --------------------------------------------------

impl Dot<Vector> for Vector {
    type Output = f64;

    fn dot(&self, rhs: &Vector) -> Result<f64, DotError> {
        if self.len() != rhs.len() {
            return Err(DotError::DimensionMismatch {
                left: self.len(),
                right: rhs.len(),
            });
        }

        let result = self
            .as_slice()
            .iter()
            .zip(rhs.as_slice().iter())
            .map(|(x, y)| x * y)
            .sum::<f64>();

        Ok(result)
    }
}


// --------------------------------------------------
// Matrix · Matrix
// --------------------------------------------------

impl Dot<Matrix> for Matrix {
    type Output = Matrix;

    fn dot(&self, rhs: &Matrix) -> Result<Matrix, DotError> {
        if self.cols() != rhs.rows() {
            return Err(DotError::DimensionMismatch {
                left: self.cols(),
                right: rhs.rows(),
            });
        }

        let mut result = Matrix::zeros(
            self.rows(),
            rhs.cols(),
        )?;

        for i in 0..self.rows() {
            for k in 0..self.cols() {
                let a = self[(i, k)];

                for j in 0..rhs.cols() {
                    result[(i, j)] += a * rhs[(k, j)];
                }
            }
        }

        Ok(result)
    }
}


// --------------------------------------------------
// Matrix · Vector
// --------------------------------------------------

impl Dot<Vector> for Matrix {
    type Output = Vector;

    fn dot(&self, rhs: &Vector) -> Result<Vector, DotError> {
        if self.cols() != rhs.len() {
            return Err(DotError::DimensionMismatch {
                left: self.cols(),
                right: rhs.len(),
            });
        }

        let mut result = Vec::with_capacity(self.rows());

        for i in 0..self.rows() {
            let sum = (0..self.cols())
                .map(|j| self[(i, j)] * rhs[j])
                .sum::<f64>();

            result.push(sum);
        }

        Ok(Vector::new(result))
    }
}


// --------------------------------------------------
// Vector · Matrix
// --------------------------------------------------

impl Dot<Matrix> for Vector {
    type Output = Vector;

    fn dot(&self, rhs: &Matrix) -> Result<Vector, DotError> {
        if self.len() != rhs.rows() {
            return Err(DotError::DimensionMismatch {
                left: self.len(),
                right: rhs.rows(),
            });
        }

        let mut result = vec![0.0; rhs.cols()];

        for i in 0..rhs.rows() {
            let value = self[i];

            for j in 0..rhs.cols() {
                result[j] += value * rhs[(i, j)];
            }
        }

        Ok(Vector::new(result))
    }
}