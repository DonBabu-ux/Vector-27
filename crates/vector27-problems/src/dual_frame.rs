//! Candidate dual-frame equation and a negative-control attack path.
//!
//! The public relation is `A X B = C` over a finite field. A witness `X` is
//! efficiently verifiable. This candidate is intentionally retained as a
//! negative control: when `A` has full row rank and `B` is invertible, the
//! witness is recovered by ordinary linear algebra, so no computational
//! asymmetry is present.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use vector27_core::ClaimStatus;
use vector27_math::{Fp61, Matrix};
use vector27_random::LabRng;

use crate::descriptor::{
    AdversaryModel, CandidateDescriptor, CaseModel, HardnessExperiment, QuantumModel,
    QuantumResources, ReductionClaim,
};

/// Dimension or relation error.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DualFrameError {
    /// Public matrices have incompatible dimensions.
    #[error("dual-frame dimensions are incompatible")]
    InvalidDimensions,
    /// A required inverse does not exist.
    #[error("a required matrix is singular")]
    SingularMatrix,
}

/// Public instance for a dual-frame equation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DualFrameInstance {
    /// Left public map, shape `m x n`.
    pub left: Matrix<Fp61>,
    /// Public bilinear frame, shape `n x n`.
    pub frame: Matrix<Fp61>,
    /// Public right-hand side, shape `m x n`.
    pub right: Matrix<Fp61>,
}

/// Witness transformation, shape `n x n`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DualFrameWitness {
    /// Candidate transformation.
    pub transformation: Matrix<Fp61>,
}

/// The dual-frame candidate relation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DualFrameEquation;

impl DualFrameEquation {
    /// Stable candidate identifier.
    pub const CANDIDATE_ID: &'static str = "V27-DSR-C01";

    /// Generates a full-rank toy instance.
    #[must_use]
    pub fn generate(rng: &mut LabRng, dimension: usize) -> (DualFrameInstance, DualFrameWitness) {
        let left = loop {
            let candidate = rng.field_matrix(dimension, dimension);
            if candidate.rank() == dimension {
                break candidate;
            }
        };
        let frame = loop {
            let candidate = rng.field_matrix(dimension, dimension);
            if candidate.rank() == dimension {
                break candidate;
            }
        };
        let transformation = rng.field_matrix(dimension, dimension);
        let right = left
            .multiply_matrix(&transformation)
            .and_then(|intermediate| intermediate.multiply_matrix(&frame))
            .expect("generated dimensions agree");
        (
            DualFrameInstance { left, frame, right },
            DualFrameWitness { transformation },
        )
    }

    /// Verifies the exact public relation.
    ///
    /// # Errors
    ///
    /// Returns a dimension error if matrices are incompatible.
    pub fn verify(
        instance: &DualFrameInstance,
        witness: &DualFrameWitness,
    ) -> Result<bool, DualFrameError> {
        if instance.left.columns() != witness.transformation.rows()
            || witness.transformation.columns() != instance.frame.rows()
            || instance.frame.columns() != instance.right.columns()
            || instance.left.rows() != instance.right.rows()
        {
            return Err(DualFrameError::InvalidDimensions);
        }
        let intermediate = instance
            .left
            .multiply_matrix(&witness.transformation)
            .map_err(|_| DualFrameError::InvalidDimensions)?;
        let product = intermediate
            .multiply_matrix(&instance.frame)
            .map_err(|_| DualFrameError::InvalidDimensions)?;
        Ok(product == instance.right)
    }

    /// Recovers a witness using public linear algebra.
    ///
    /// This function is the concrete reason the candidate is classified as a
    /// disproven asymmetry hypothesis rather than a security assumption.
    ///
    /// # Errors
    ///
    /// Returns an error when dimensions disagree or a matrix is singular.
    pub fn public_solver(instance: &DualFrameInstance) -> Result<DualFrameWitness, DualFrameError> {
        let left_inverse = instance
            .left
            .inverse()
            .ok_or(DualFrameError::SingularMatrix)?;
        let frame_inverse = instance
            .frame
            .inverse()
            .ok_or(DualFrameError::SingularMatrix)?;
        let intermediate = instance
            .right
            .multiply_matrix(&frame_inverse)
            .map_err(|_| DualFrameError::InvalidDimensions)?;
        let transformation = left_inverse
            .multiply_matrix(&intermediate)
            .map_err(|_| DualFrameError::InvalidDimensions)?;
        Ok(DualFrameWitness { transformation })
    }

    /// Returns the formal hardness experiment for this candidate.
    #[must_use]
    pub fn hardness_experiment() -> HardnessExperiment {
        HardnessExperiment {
            experiment_id: "EXP-HARD-V27-DSR-C01-DUAL-FRAME".to_owned(),
            candidate_id: Self::CANDIDATE_ID.to_owned(),
            objective: "Given A, B, and C, output X satisfying A X B = C.".to_owned(),
            adversary_receives: vec!["public matrix A".to_owned(), "public matrix B".to_owned(), "public matrix C".to_owned()],
            permitted_queries: vec!["finite-field arithmetic and matrix multiplication".to_owned()],
            success_condition: "The adversary outputs X and A X B = C.".to_owned(),
            instance_distribution: "Current laboratory instances use uniform full-rank square matrices. A cryptographic parameter distribution is not defined.".to_owned(),
            case_model: CaseModel::AverageCase,
            adversary_model: AdversaryModel::ClassicalAndQuantum {
                classical_time_budget: "Polynomial-time Gaussian elimination in the matrix dimension.".to_owned(),
                quantum: QuantumResources {
                    model: QuantumModel::FaultTolerant,
                    logical_qubits: None,
                    gate_depth: None,
                    query_budget: None,
                    error_rate_assumption: None,
                    limitations: vec!["No quantum speedup is needed because a classical polynomial-time solver exists.".to_owned()],
                },
            },
            advantage_definition: "Adv^hard_A(lambda) = Pr[Exp^hard_A(lambda)=1]. For the generated full-rank family this is 1 for the public solver.".to_owned(),
            known_related_problems: vec!["linear matrix equations".to_owned(), "Sylvester-type matrix equations".to_owned()],
            potential_reductions: vec![ReductionClaim {
                from: "linear matrix equations".to_owned(),
                to: "dual-frame witness recovery".to_owned(),
                direction: "Direct reduction by Gaussian elimination for the full-rank square family.".to_owned(),
                status: ClaimStatus::Proven,
                limitation: "The elementary algebra is documented; this does not establish a cryptographic reduction theorem.".to_owned(),
            }],
        }
    }

    /// Returns the candidate registry record.
    #[must_use]
    pub fn descriptor() -> CandidateDescriptor {
        CandidateDescriptor {
            candidate_id: Self::CANDIDATE_ID.to_owned(),
            name: "Dual-Frame Equation Negative Control".to_owned(),
            status: ClaimStatus::Disproven,
            algebraic_domain: "Matrices over GF(2^61-1); the current instance family is square and full rank.".to_owned(),
            public_instance_distribution: "Uniform full-rank square matrices in the laboratory; no asymptotic cryptographic family exists.".to_owned(),
            witness_distribution: "A matrix X satisfying A X B = C.".to_owned(),
            verified_relation: "A X B = C.".to_owned(),
            legitimate_operation: "A secret witness can be stored and used, but the same witness is recoverable publicly.".to_owned(),
            public_instance_leakage: "The full-rank structure makes the witness algebraically recoverable.".to_owned(),
            known_related_problems: vec!["linear matrix equations".to_owned(), "Sylvester equations".to_owned()],
            potential_reductions: vec![ReductionClaim {
                from: "linear matrix equations".to_owned(),
                to: "dual-frame witness recovery".to_owned(),
                direction: "Direct Gaussian-elimination reduction.".to_owned(),
                status: ClaimStatus::Proven,
                limitation: "Applies to the current full-rank square family only.".to_owned(),
            }],
            known_attack_approaches: vec!["Gaussian elimination".to_owned(), "matrix inversion".to_owned()],
            unresolved_questions: vec![
                "Can a non-linear or restricted-domain generalization avoid public recovery?".to_owned(),
                "Would such a generalization be mathematically distinct from existing structured linear algebra?".to_owned(),
            ],
            research_record: "docs/research/V27-DSR-C01-dual-frame-negative-control.md".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector27_random::Seed;

    #[test]
    fn public_solver_recovers_generated_witness() {
        let seed = Seed::from_bytes([5_u8; 32]);
        let mut rng = LabRng::from_seed(seed);
        let (instance, witness) = DualFrameEquation::generate(&mut rng, 3);
        let recovered = DualFrameEquation::public_solver(&instance).expect("invertible instance");
        assert_eq!(recovered, witness);
        assert!(DualFrameEquation::verify(&instance, &witness).expect("valid witness"));
    }
}
