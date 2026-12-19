//! Deterministic mathematical fixtures with hand-checkable values.

use vector27_math::{Fp61, Matrix, Polynomial, QuadraticForm};

fn field(value: u64) -> Fp61 {
    Fp61::new(value).expect("fixture value is canonical")
}

/// Returns a fixed `3 x 3` matrix.
///
/// ```text
/// [1 2 3]
/// [0 1 4]
/// [5 6 0]
/// ```
#[must_use]
pub fn deterministic_matrix() -> Matrix<Fp61> {
    Matrix::from_rows(vec![
        vec![field(1), field(2), field(3)],
        vec![field(0), field(1), field(4)],
        vec![field(5), field(6), field(0)],
    ])
    .expect("fixture rows are rectangular")
}

/// Returns `3 + 2x + 4x^2`.
#[must_use]
pub fn deterministic_polynomial() -> Polynomial<Fp61> {
    Polynomial::from_coefficients(vec![field(3), field(2), field(4)])
}

/// Returns the quadratic form with matrix `[[1, 2], [3, 4]]`.
#[must_use]
pub fn deterministic_quadratic_form() -> QuadraticForm<Fp61> {
    QuadraticForm::new(
        Matrix::from_rows(vec![vec![field(1), field(2)], vec![field(3), field(4)]])
            .expect("fixture matrix is rectangular"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_have_stable_values() {
        assert_eq!(deterministic_matrix().rows(), 3);
        assert_eq!(deterministic_polynomial().evaluate(field(2)), field(23));
        assert_eq!(
            deterministic_quadratic_form()
                .evaluate(&[field(2), field(3)])
                .expect("valid point"),
            field(70)
        );
    }
}
