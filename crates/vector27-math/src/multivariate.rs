//! Sparse multivariate polynomials and quadratic-form evaluation.
//!
//! A sparse polynomial stores a constant and monomials. Each monomial is a
//! coefficient plus one exponent per variable. Evaluation takes
//! `O(sum_monomial_degree)` field operations and `O(1)` additional space.

use crate::field::Field;
use crate::matrix::Matrix;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Multivariate polynomial error.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum MultivariateError {
    /// A point did not have the required number of variables.
    #[error("evaluation point has the wrong number of variables")]
    DimensionMismatch,
    /// A monomial exponent was negative.
    #[error("monomial exponents must be non-negative")]
    NegativeExponent,
}

/// A sparse multivariate monomial.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "F: serde::Serialize",
    deserialize = "F: serde::Deserialize<'de>"
))]
pub struct Monomial<F> {
    /// Coefficient.
    pub coefficient: F,
    /// Exponent of each variable.
    pub exponents: Vec<u32>,
}

impl<F> Monomial<F> {
    /// Constructs a monomial.
    ///
    /// # Errors
    ///
    /// Returns [`MultivariateError::NegativeExponent`] if any exponent is
    /// encoded with a negative integer.
    pub fn new(coefficient: F, exponents: Vec<u32>) -> Result<Self, MultivariateError> {
        Ok(Self {
            coefficient,
            exponents,
        })
    }

    /// Returns the total degree.
    #[must_use]
    pub fn total_degree(&self) -> u64 {
        self.exponents
            .iter()
            .map(|exponent| u64::from(*exponent))
            .sum()
    }
}

/// A sparse multivariate polynomial.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "F: serde::Serialize",
    deserialize = "F: serde::Deserialize<'de>"
))]
pub struct MultivariatePolynomial<F> {
    /// Constant term.
    pub constant: F,
    /// Non-constant monomials.
    pub terms: Vec<Monomial<F>>,
}

impl<F> MultivariatePolynomial<F>
where
    F: Field,
{
    /// Constructs a polynomial.
    #[must_use]
    pub fn new(constant: F, terms: Vec<Monomial<F>>) -> Self {
        Self { constant, terms }
    }

    /// Returns the number of variables.
    #[must_use]
    pub fn variables(&self) -> usize {
        self.terms
            .iter()
            .map(|term| term.exponents.len())
            .max()
            .unwrap_or(0)
    }

    /// Returns the maximum total degree.
    #[must_use]
    pub fn total_degree(&self) -> u64 {
        self.terms
            .iter()
            .map(Monomial::total_degree)
            .max()
            .unwrap_or(0)
    }

    /// Evaluates the polynomial at a point.
    ///
    /// # Errors
    ///
    /// Returns [`MultivariateError::DimensionMismatch`] if the point does not
    /// cover every variable.
    pub fn evaluate(&self, point: &[F]) -> Result<F, MultivariateError> {
        let variable_count = self.variables();
        if point.len() < variable_count {
            return Err(MultivariateError::DimensionMismatch);
        }
        let mut value = self.constant;
        for term in &self.terms {
            let mut term_value = term.coefficient;
            for (variable, exponent) in term.exponents.iter().enumerate() {
                for _ in 0..*exponent {
                    term_value = term_value * *point.get(variable).expect("dimension checked");
                }
            }
            value = value + term_value;
        }
        Ok(value)
    }
}

/// A homogeneous-plus-linear quadratic form `x^T A x`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "F: serde::Serialize",
    deserialize = "F: serde::Deserialize<'de>"
))]
pub struct QuadraticForm<F> {
    /// Coefficient matrix. The form uses the full matrix, not only one triangle.
    pub matrix: Matrix<F>,
}

impl<F> QuadraticForm<F>
where
    F: Field,
{
    /// Constructs a quadratic form.
    #[must_use]
    pub fn new(matrix: Matrix<F>) -> Self {
        Self { matrix }
    }

    /// Evaluates `x^T A x`.
    ///
    /// # Errors
    ///
    /// Returns a dimension mismatch if the matrix is not square or the point
    /// length differs from the matrix dimension.
    pub fn evaluate(&self, point: &[F]) -> Result<F, crate::matrix::LinearAlgebraError> {
        if self.matrix.rows() != self.matrix.columns() || point.len() != self.matrix.columns() {
            return Err(crate::matrix::LinearAlgebraError::DimensionMismatch(
                "quadratic form must be square and match the point dimension",
            ));
        }
        let mut value = F::ZERO;
        for row in 0..self.matrix.rows() {
            for column in 0..self.matrix.columns() {
                let coefficient = self.matrix.get(row, column).expect("in bounds");
                value = value + *coefficient * point[row] * point[column];
            }
        }
        Ok(value)
    }

    /// Computes the gradient `((A + A^T)x)_i`.
    ///
    /// # Errors
    ///
    /// Returns a dimension mismatch if the matrix is not square or the point
    /// length differs from the matrix dimension.
    pub fn gradient(&self, point: &[F]) -> Result<Vec<F>, crate::matrix::LinearAlgebraError> {
        if self.matrix.rows() != self.matrix.columns() || point.len() != self.matrix.columns() {
            return Err(crate::matrix::LinearAlgebraError::DimensionMismatch(
                "quadratic form must be square and match the point dimension",
            ));
        }
        let mut gradient = vec![F::ZERO; point.len()];
        for (row, entry) in gradient.iter_mut().enumerate() {
            let mut value = F::ZERO;
            for (column, coordinate) in point.iter().enumerate() {
                let symmetric = *self.matrix.get(row, column).expect("in bounds")
                    + *self.matrix.get(column, row).expect("in bounds");
                value = value + symmetric * *coordinate;
            }
            *entry = value;
        }
        Ok(gradient)
    }

    /// Computes the Hessian `A + A^T`.
    ///
    /// # Errors
    ///
    /// Returns a dimension mismatch if the matrix is not square.
    pub fn hessian(&self) -> Result<Matrix<F>, crate::matrix::LinearAlgebraError> {
        if self.matrix.rows() != self.matrix.columns() {
            return Err(crate::matrix::LinearAlgebraError::DimensionMismatch(
                "quadratic form must be square",
            ));
        }
        let mut rows = Vec::with_capacity(self.matrix.rows());
        for row in 0..self.matrix.rows() {
            let mut values = Vec::with_capacity(self.matrix.columns());
            for column in 0..self.matrix.columns() {
                values.push(
                    *self.matrix.get(row, column).expect("in bounds")
                        + *self.matrix.get(column, row).expect("in bounds"),
                );
            }
            rows.push(values);
        }
        Ok(Matrix::from_rows(rows).expect("matrix rows remain rectangular"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Fp61;

    fn field(value: u64) -> Fp61 {
        Fp61::new(value).expect("canonical")
    }

    #[test]
    fn evaluates_sparse_polynomial() {
        let polynomial = MultivariatePolynomial::new(
            field(2),
            vec![
                Monomial::new(field(3), vec![1, 0]).expect("valid monomial"),
                Monomial::new(field(4), vec![0, 2]).expect("valid monomial"),
            ],
        );
        assert_eq!(
            polynomial
                .evaluate(&[field(5), field(6)])
                .expect("valid point"),
            field(2 + 15 + 144)
        );
    }

    #[test]
    fn evaluates_quadratic_form() {
        let matrix = Matrix::from_rows(vec![vec![field(1), field(2)], vec![field(3), field(4)]])
            .expect("matrix");
        let form = QuadraticForm::new(matrix);
        assert_eq!(
            form.evaluate(&[field(2), field(3)]).expect("valid point"),
            field(70)
        );
        assert_eq!(
            form.gradient(&[field(2), field(3)]).expect("valid point"),
            vec![field(19), field(34)]
        );
        assert_eq!(
            form.hessian().expect("square form"),
            Matrix::from_rows(vec![vec![field(2), field(5)], vec![field(5), field(8)]])
                .expect("matrix")
        );
    }

    #[test]
    fn quadratic_forms_reject_non_square_matrices() {
        let form = QuadraticForm::new(
            Matrix::from_rows(vec![vec![field(1), field(2), field(3)]]).expect("matrix"),
        );
        assert!(form.evaluate(&[field(1), field(2), field(3)]).is_err());
        assert!(form.gradient(&[field(1), field(2), field(3)]).is_err());
        assert!(form.hessian().is_err());
    }
}
