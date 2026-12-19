//! Attack metadata required by the research protocol.

use serde::{Deserialize, Serialize};
use vector27_core::ClaimStatus;

/// Supported attack families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttackKind {
    /// Direct substitution or algebraic manipulation.
    DirectAlgebraic,
    /// Degree-two linearization and related elimination.
    Linearization,
    /// Groebner-basis computation.
    GroebnerBasis,
    /// Rank and kernel computation.
    RankKernel,
    /// Recovery of hidden generator structure.
    StructuralRecovery,
    /// Distinguishing statistical distributions.
    StatisticalDistinguisher,
    /// Meet-in-the-middle search.
    MeetInTheMiddle,
    /// Combinatorial enumeration.
    CombinatorialSearch,
    /// Collision search.
    Collision,
    /// Preimage search.
    Preimage,
    /// Classical exhaustive search.
    ClassicalBruteForce,
    /// Quantum generic search.
    QuantumSearch,
    /// Quantum algebraic attack.
    QuantumAlgebraic,
    /// Quantum decoding attack.
    QuantumDecoding,
}

/// Computation model for an attack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ComputationModel {
    /// Deterministic classical computation.
    Classical,
    /// Randomized classical computation.
    ProbabilisticClassical,
    /// Bounded-error quantum computation; resource text must be explicit.
    Quantum {
        /// Resource assumptions.
        resources: String,
    },
}

/// Evidence state for an attack analysis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AttackEvidence {
    /// A reproducible experiment is available.
    Experiment {
        /// Artifact path or identifier.
        artifact: String,
    },
    /// A counterexample was reproduced.
    Counterexample {
        /// Artifact path or identifier.
        artifact: String,
    },
    /// The analysis is based on a cited result.
    Literature {
        /// Stable citation.
        citation: String,
    },
    /// The analysis has not been executed.
    NotRun,
}

/// Implementation status of an attack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttackStatus {
    /// Executable research code exists.
    Implemented,
    /// Only a formal resource analysis exists.
    AnalysisOnly,
    /// A cited published implementation or attack exists.
    PublishedReference,
}

/// Complete attack-analysis record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttackAnalysis {
    /// Attack family.
    pub attack_kind: AttackKind,
    /// Implementation status.
    pub status: AttackStatus,
    /// Mathematical target.
    pub mathematical_target: String,
    /// Information required by the attack.
    pub required_input: Vec<String>,
    /// Algorithm description.
    pub algorithm: String,
    /// Computation model.
    pub computation_model: ComputationModel,
    /// Time complexity.
    pub time_complexity: String,
    /// Memory complexity.
    pub memory_complexity: String,
    /// Success probability or explicit unknown marker.
    pub success_probability: String,
    /// Parameter dependence.
    pub parameter_dependence: String,
    /// Evidence state.
    pub evidence: AttackEvidence,
    /// Explicit limitations.
    pub limitations: Vec<String>,
    /// Classification of any hardness claim affected by this attack.
    pub affected_claim_status: Option<ClaimStatus>,
}

impl AttackAnalysis {
    /// Constructs an analysis-only attack plan.
    #[must_use]
    pub fn analysis_only(
        attack_kind: AttackKind,
        mathematical_target: String,
        algorithm: String,
        time_complexity: String,
        memory_complexity: String,
        limitations: Vec<String>,
    ) -> Self {
        Self {
            attack_kind,
            status: AttackStatus::AnalysisOnly,
            mathematical_target,
            required_input: Vec::new(),
            algorithm,
            computation_model: ComputationModel::Classical,
            time_complexity,
            memory_complexity,
            success_probability: "UNKNOWN — not executed".to_owned(),
            parameter_dependence: "Must be specified before execution.".to_owned(),
            evidence: AttackEvidence::NotRun,
            limitations,
            affected_claim_status: None,
        }
    }
}
