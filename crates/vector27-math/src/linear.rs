//! Linear transformations over finite fields.

use crate::field::Field;
use crate::matrix::{LinearAlgebraError, Matrix, Vector};
use serde::{Deserialize, Serialize};

/// A linear map represented by a matrix in the standard basis.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "F: serde::Serialize",
    deserialize = "F: serde::Deserialize<'de>"
))]
pub struct LinearTransformation<F> {
    matrix: Matrix<F>,
}

impl<F> LinearTransformation<F>
where
    F: Field,
{
    /// Constructs a transformation from a matrix.
    #[must_use]
    pub fn new(matrix: Matrix<F>) -> Self {
        Self { matrix }
    }

    /// Returns the standard-basis matrix.
    #[must_use]
    pub fn matrix(&self) -> &Matrix<F> {
        &self.matrix
    }

    /// Applies the transformation to a vector.
    ///
    /// # Errors
    ///
    /// Returns a dimension error if the vector length is incompatible.
    pub fn apply(&self, vector: &Vector<F>) -> Result<Vector<F>, LinearAlgebraError> {
        self.matrix.multiply_vector(vector)
    }

    /// Computes the composition `self ∘ other`.
    ///
    /// # Errors
    ///
    /// Returns a dimension error if the matrices cannot compose.
    pub fn compose(&self, other: &Self) -> Result<Self, LinearAlgebraError> {
        Ok(Self::new(self.matrix.multiply_matrix(&other.matrix)?))
    }

    /// Returns the rank of the transformation.
    #[must_use]
    pub fn rank(&self) -> usize {
        self.matrix.rank()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Fp61;

    #[test]
    fn composes_transformations() {
        let field = |value| Fp61::new(value).expect("canonical");
        let first = LinearTransformation::new(
            Matrix::from_rows(vec![vec![field(1), field(0)], vec![field(0), field(1)]])
                .expect("matrix"),
        );
        let second = LinearTransformation::new(
            Matrix::from_rows(vec![vec![field(2), field(0)], vec![field(0), field(3)]])
                .expect("matrix"),
        );
        let composed = first.compose(&second).expect("compatible");
        let vector = Vector::new(vec![field(4), field(5)]);
        let output = composed.apply(&vector).expect("compatible");
        assert_eq!(output.as_slice(), &[field(8), field(15)]);
    }
}
