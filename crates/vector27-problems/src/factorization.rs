//! Candidate low-rank dual factorization relation.
//!
//! The public instance is a matrix `A`. A witness consists of matrices `U`
//! and `V` satisfying `A = U V^T`. Verification is efficient. The candidate
//! is unresolved because matrix factorization, alternative witnesses, rank
//! leakage, and reductions to established problems require further analysis.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use vector27_core::ClaimStatus;
use vector27_math::{Fp61, Matrix};
use vector27_random::LabRng;

use crate::descriptor::{
    AdversaryModel, CandidateDescriptor, CaseModel, HardnessExperiment, QuantumModel,
    QuantumResources, ReductionClaim,
};

/// Factorization relation error.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum FactorizationError {
    /// Witness dimensions do not match the public matrix.
    #[error("factorization witness dimensions are incompatible")]
    InvalidDimensions,
}

/// Public matrix instance.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LowRankInstance {
    /// Public matrix `A`.
    pub matrix: Matrix<Fp61>,
}

/// Low-rank factor witness.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LowRankWitness {
    /// Left factor `U`, shape `m x k`.
    pub left: Matrix<Fp61>,
    /// Right factor `V`, shape `n x k`.
    pub right: Matrix<Fp61>,
}

/// Low-rank dual factorization candidate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LowRankDualFactorization;

impl LowRankDualFactorization {
    /// Stable candidate identifier.
    pub const CANDIDATE_ID: &'static str = "V27-DSR-C03";

    /// Generates a rank-`k` toy instance and one witness.
    #[must_use]
    pub fn generate(
        rng: &mut LabRng,
        rows: usize,
        columns: usize,
        rank: usize,
    ) -> (LowRankInstance, LowRankWitness) {
        let left = rng.field_matrix(rows, rank);
        let right = rng.field_matrix(columns, rank);
        let matrix = left
            .multiply_matrix(&right.transpose())
            .expect("generated dimensions agree");
        (LowRankInstance { matrix }, LowRankWitness { left, right })
    }

    /// Verifies `A = U V^T`.
    ///
    /// # Errors
    ///
    /// Returns [`FactorizationError::InvalidDimensions`] if dimensions are
    /// incompatible.
    pub fn verify(
        instance: &LowRankInstance,
        witness: &LowRankWitness,
    ) -> Result<bool, FactorizationError> {
        if witness.left.rows() != instance.matrix.rows()
            || witness.right.rows() != instance.matrix.columns()
            || witness.left.columns() != witness.right.columns()
        {
            return Err(FactorizationError::InvalidDimensions);
        }
        let product = witness
            .left
            .multiply_matrix(&witness.right.transpose())
            .map_err(|_| FactorizationError::InvalidDimensions)?;
        Ok(product == instance.matrix)
    }

    /// Returns the formal hardness experiment for this candidate.
    #[must_use]
    pub fn hardness_experiment() -> HardnessExperiment {
        HardnessExperiment {
            experiment_id: "EXP-HARD-V27-DSR-C03-LOW-RANK-DUAL".to_owned(),
            candidate_id: Self::CANDIDATE_ID.to_owned(),
            objective: "Given A of rank k, output U and V with k columns such that A = U V^T.".to_owned(),
            adversary_receives: vec!["public matrix A".to_owned(), "public rank k".to_owned()],
            permitted_queries: vec!["finite-field arithmetic".to_owned()],
            success_condition: "The adversary outputs U, V and A = U V^T.".to_owned(),
            instance_distribution: "Current laboratory instances are products of uniformly sampled rank-k factors. They are not a cryptographic distribution.".to_owned(),
            case_model: CaseModel::Mixed,
            adversary_model: AdversaryModel::ClassicalAndQuantum {
                classical_time_budget: "At least polynomial-time Gaussian elimination exists; the relevant question is whether a secure cryptographic formulation can avoid equivalent public recovery.".to_owned(),
                quantum: QuantumResources {
                    model: QuantumModel::Unspecified,
                    logical_qubits: None,
                    gate_depth: None,
                    query_budget: None,
                    error_rate_assumption: None,
                    limitations: vec!["No quantum-specific factorization analysis has been completed.".to_owned()],
                },
            },
            advantage_definition: "Adv^hard_A(lambda) = Pr[Exp^hard_A(lambda)=1], over the explicitly stated laboratory distribution; no lambda-to-dimension mapping is currently claimed.".to_owned(),
            known_related_problems: vec!["matrix factorization".to_owned(), "low-rank matrix recovery".to_owned(), "MinRank".to_owned()],
            potential_reductions: vec![ReductionClaim {
                from: "low-rank matrix factorization".to_owned(),
                to: "low-rank dual witness recovery".to_owned(),
                direction: "The candidate is a direct matrix-factorization instance.".to_owned(),
                status: ClaimStatus::Established,
                limitation: "This identifies prior mathematics and prevents an originality claim.".to_owned(),
            }],
        }
    }

    /// Returns the candidate registry record.
    #[must_use]
    pub fn descriptor() -> CandidateDescriptor {
        CandidateDescriptor {
            candidate_id: Self::CANDIDATE_ID.to_owned(),
            name: "Low-Rank Dual Factorization".to_owned(),
            status: ClaimStatus::Unknown,
            algebraic_domain: "Matrices over GF(2^61-1) with a public rank parameter.".to_owned(),
            public_instance_distribution: "Laboratory products of uniform factors; cryptographic distribution and rank-hiding construction are not defined.".to_owned(),
            witness_distribution: "Any factor pair U, V with A = U V^T.".to_owned(),
            verified_relation: "A = U V^T.".to_owned(),
            legitimate_operation: "The generator can retain factors, but no distinct secret-assisted operation with an adversarial advantage has been defined.".to_owned(),
            public_instance_leakage: "The rank of A is public and may reveal generator structure; alternate witnesses make distribution matching unclear.".to_owned(),
            known_related_problems: vec!["matrix factorization".to_owned(), "MinRank".to_owned(), "low-rank recovery".to_owned()],
            potential_reductions: vec![ReductionClaim {
                from: "matrix factorization".to_owned(),
                to: "low-rank dual witness recovery".to_owned(),
                direction: "Direct instance equivalence.".to_owned(),
                status: ClaimStatus::Established,
                limitation: "No distinct VECTOR-27 hardness claim survives this identification.".to_owned(),
            }],
            known_attack_approaches: vec!["Gaussian elimination".to_owned(), "rank-revealing factorization".to_owned(), "MinRank-style algebraic attacks".to_owned()],
            unresolved_questions: vec![
                "Can rank be hidden without introducing a stronger known assumption?".to_owned(),
                "How would a witness be tied to a secret distribution rather than accepting any factor?".to_owned(),
                "Does the candidate add anything beyond low-rank matrix recovery?".to_owned(),
            ],
            research_record: "docs/research/V27-DSR-C03-low-rank-dual-factorization.md".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector27_random::Seed;

    #[test]
    fn generated_factorization_verifies() {
        let seed = Seed::from_bytes([6_u8; 32]);
        let mut rng = LabRng::from_seed(seed);
        let (instance, witness) = LowRankDualFactorization::generate(&mut rng, 4, 3, 2);
        assert!(LowRankDualFactorization::verify(&instance, &witness).expect("valid witness"));
    }
}
