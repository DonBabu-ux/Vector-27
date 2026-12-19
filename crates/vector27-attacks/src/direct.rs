//! Direct algebraic and bounded preimage attacks.

use vector27_math::{Fp61, Vector};
use vector27_problems::{DualFrameEquation, DualFrameWitness, LocalInversionInstance};

use crate::model::{AttackAnalysis, AttackEvidence, AttackKind, AttackStatus, ComputationModel};

/// Recovers a dual-frame witness with the public linear-algebra solver.
pub fn dual_frame_public_solver(
    instance: &vector27_problems::DualFrameInstance,
) -> Result<DualFrameWitness, vector27_problems::dual_frame::DualFrameError> {
    DualFrameEquation::public_solver(instance)
}

/// Searches an explicit finite candidate list for a public preimage.
///
/// The candidate list is bounded and supplied by the analyst. This helper is
/// not a scalable exhaustive-search implementation over `GF(q)^n`.
#[must_use]
pub fn bounded_preimage_search(
    instance: &LocalInversionInstance,
    candidates: impl IntoIterator<Item = Vector<Fp61>>,
) -> Option<Vector<Fp61>> {
    candidates.into_iter().find(|candidate| {
        instance
            .map
            .evaluate(candidate)
            .is_ok_and(|value| value == instance.target)
    })
}

/// Returns the reproducible analysis record for the dual-frame solver.
#[must_use]
pub fn dual_frame_solver_analysis() -> AttackAnalysis {
    AttackAnalysis {
        attack_kind: AttackKind::DirectAlgebraic,
        status: AttackStatus::Implemented,
        mathematical_target: "Recover X satisfying A X B = C.".to_owned(),
        required_input: vec!["public A, B, and C".to_owned()],
        algorithm: "Compute X = A^-1 C B^-1 using finite-field Gaussian elimination.".to_owned(),
        computation_model: ComputationModel::Classical,
        time_complexity: "O(n^3) field operations for square n x n matrices.".to_owned(),
        memory_complexity: "O(n^2) field elements.".to_owned(),
        success_probability: "1 for the generated full-rank square family.".to_owned(),
        parameter_dependence:
            "Cubic in the square matrix dimension; no cryptographic dimension is defined."
                .to_owned(),
        evidence: AttackEvidence::Experiment {
            artifact: "unit test public_solver_recovers_generated_witness in vector27-problems"
                .to_owned(),
        },
        limitations: vec![
            "Does not cover singular or restricted-domain generalizations.".to_owned(),
            "The successful attack disproves the desired asymmetry for this candidate family."
                .to_owned(),
        ],
        affected_claim_status: Some(vector27_core::ClaimStatus::Disproven),
    }
}
