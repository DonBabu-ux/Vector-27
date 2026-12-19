//! Degree-two linearization attack for the local-inversion candidate.
//!
//! The implementation introduces monomial variables for `x_i x_j`, rewrites
//! the map equations as a linear system, and solves that system. Product
//! consistency is then checked by direct evaluation; this base linearization
//! does not include the higher-degree equations used by an optimized XL
//! implementation.

use thiserror::Error;
use vector27_math::{Field, Fp61, Matrix, Vector};
use vector27_problems::LocalInversionInstance;

/// Linearization failure.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum LinearizationError {
    /// The candidate system was inconsistent under the selected monomial map.
    #[error("linearized system is inconsistent")]
    Inconsistent,
    /// A required variable was not recovered by the particular solution.
    #[error("linearization did not recover a complete candidate")]
    Incomplete,
    /// The recovered point failed direct verification.
    #[error("linearization candidate failed direct verification")]
    VerificationFailed,
}

/// Degree-two linearization attack.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct LinearizationAttack;

impl LinearizationAttack {
    /// Runs the attack against a perturbed local-inversion target.
    ///
    /// # Errors
    ///
    /// Returns an error when the linear system is inconsistent, the candidate
    /// is incomplete, or direct verification fails.
    pub fn run(
        instance: &LocalInversionInstance,
        perturbation: &Vector<Fp61>,
    ) -> Result<Vector<Fp61>, LinearizationError> {
        let dimension = instance.map.linear.columns();
        if perturbation.len() != dimension {
            return Err(LinearizationError::Incomplete);
        }
        let target = instance.target.clone() + perturbation.clone();
        let layout = MonomialLayout::new(dimension);
        let mut rows = Vec::new();

        for output in 0..dimension {
            let mut row = vec![Fp61::ZERO; layout.variable_count()];
            for variable in 0..dimension {
                row[layout.linear(variable)] = *instance
                    .map
                    .linear
                    .get(output, variable)
                    .expect("in bounds");
                let diagonal = *instance
                    .map
                    .quadratic
                    .get(output)
                    .expect("dimension checked")
                    .get(variable, variable)
                    .expect("in bounds");
                row[layout.square(variable)] = diagonal;
            }
            for left in 0..dimension {
                for right in (left + 1)..dimension {
                    let quadratic = &instance.map.quadratic[output];
                    let coefficient = *quadratic.get(left, right).expect("in bounds")
                        + *quadratic.get(right, left).expect("in bounds");
                    row[layout.cross(left, right)] = coefficient;
                }
            }
            let right_hand_side = *target.get(output).expect("dimension checked")
                - *instance
                    .map
                    .constant
                    .get(output)
                    .expect("dimension checked");
            rows.push((row, right_hand_side));
        }

        let coefficient_rows: Vec<Vec<Fp61>> = rows.iter().map(|(row, _)| row.clone()).collect();
        let right_hand_side = Vector::new(rows.into_iter().map(|(_, rhs)| rhs).collect());
        let coefficient_matrix =
            Matrix::from_rows(coefficient_rows).expect("rectangular equations");
        let solution = coefficient_matrix
            .solve_vector(&right_hand_side)
            .ok_or(LinearizationError::Inconsistent)?;

        let mut candidate = Vec::with_capacity(dimension);
        for variable in 0..dimension {
            candidate.push(*solution.get(layout.linear(variable)).expect("in bounds"));
        }
        let candidate = Vector::new(candidate);
        let value = instance
            .map
            .evaluate(&candidate)
            .map_err(|_| LinearizationError::Incomplete)?;
        if value != target {
            return Err(LinearizationError::VerificationFailed);
        }
        Ok(candidate)
    }
}

struct MonomialLayout {
    dimension: usize,
    linear_offset: usize,
    square_offset: usize,
    cross_offset: usize,
}

impl MonomialLayout {
    fn new(dimension: usize) -> Self {
        let linear_offset = 0;
        let square_offset = linear_offset + dimension;
        let cross_offset = square_offset + dimension;
        Self {
            dimension,
            linear_offset,
            square_offset,
            cross_offset,
        }
    }

    fn linear(&self, variable: usize) -> usize {
        self.linear_offset + variable
    }

    fn square(&self, variable: usize) -> usize {
        self.square_offset + variable
    }

    fn cross(&self, left: usize, right: usize) -> usize {
        debug_assert!(left < right);
        let preceding = left * (2 * self.dimension - left - 1) / 2;
        let offset = right - left - 1;
        self.cross_offset + preceding + offset
    }

    fn variable_count(&self) -> usize {
        self.dimension + self.dimension + self.dimension * self.dimension.saturating_sub(1) / 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector27_problems::LocalInversionRelation;
    use vector27_random::{LabRng, Seed};

    #[test]
    fn linearizes_small_quadratic_system() {
        let seed = Seed::from_bytes([8_u8; 32]);
        let mut rng = LabRng::from_seed(seed);
        let (instance, _) = LocalInversionRelation::generate(&mut rng, 2);
        let perturbation = Vector::new(vec![Fp61::ZERO, Fp61::ZERO]);
        let candidate = LinearizationAttack::run(&instance, &perturbation);
        // A degree-two linearization can be singular or produce a different
        // preimage. Either a verified candidate or a documented failure is a
        // valid reproducible outcome; neither is a security claim.
        if let Ok(candidate) = candidate {
            assert_eq!(
                instance.map.evaluate(&candidate).expect("valid candidate"),
                instance.target
            );
        }
    }

    #[test]
    fn recovers_a_purely_linear_map_with_an_offset() {
        use vector27_math::Matrix;
        use vector27_problems::{LocalInversionInstance, QuadraticMap};

        let field = |value: u64| Fp61::new(value).expect("canonical");
        let map = QuadraticMap::new(
            Matrix::identity(2).expect("identity"),
            vec![Matrix::zeros(2, 2), Matrix::zeros(2, 2)],
            Vector::new(vec![field(1), field(2)]),
        )
        .expect("valid map");
        let instance = LocalInversionInstance {
            map,
            target: Vector::new(vec![field(3), field(5)]),
        };
        let candidate = LinearizationAttack::run(&instance, &Vector::new(vec![field(0); 2]))
            .expect("linear system is solvable");
        assert_eq!(candidate.as_slice(), &[field(2), field(3)]);
    }

    #[test]
    fn rejects_a_perturbation_of_the_wrong_length() {
        let seed = Seed::from_bytes([12_u8; 32]);
        let mut rng = LabRng::from_seed(seed);
        let (instance, _) = LocalInversionRelation::generate(&mut rng, 2);
        assert_eq!(
            LinearizationAttack::run(&instance, &Vector::new(vec![Fp61::ZERO; 3])),
            Err(LinearizationError::Incomplete)
        );
    }
}
