//! Explicit candidate descriptors and adversarial-game templates.

use serde::{Deserialize, Serialize};
use vector27_core::ClaimStatus;

/// Whether an experiment studies average-case or worst-case inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaseModel {
    /// Instances follow the stated distribution.
    AverageCase,
    /// Success is required for every valid instance.
    WorstCase,
    /// Both models are relevant and must be distinguished.
    Mixed,
}

/// Computational model used by a quantum attack analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuantumModel {
    /// Fault-tolerant circuit model with bounded error.
    FaultTolerant,
    /// Noiseless idealized oracle model; useful only as an upper-bound model.
    IdealOracle,
    /// Resource model has not been selected.
    Unspecified,
}

/// Explicit quantum resource assumptions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantumResources {
    /// Selected model.
    pub model: QuantumModel,
    /// Logical qubits, if bounded.
    pub logical_qubits: Option<u64>,
    /// Gate depth, if bounded.
    pub gate_depth: Option<u64>,
    /// Query budget, if bounded.
    pub query_budget: Option<u64>,
    /// Logical or physical error-rate assumption.
    pub error_rate_assumption: Option<String>,
    /// Additional resource caveats.
    pub limitations: Vec<String>,
}

/// Adversary model in a hardness experiment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AdversaryModel {
    /// Probabilistic polynomial-time classical adversary.
    Classical {
        /// Formal time budget or asymptotic class.
        time_budget: String,
    },
    /// Quantum adversary with explicit resources.
    Quantum(QuantumResources),
    /// Analysis must separately cover classical and quantum adversaries.
    ClassicalAndQuantum {
        /// Classical budget.
        classical_time_budget: String,
        /// Quantum resources.
        quantum: QuantumResources,
    },
}

/// A proposed or established reduction relationship.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReductionClaim {
    /// Source problem.
    pub from: String,
    /// Target problem.
    pub to: String,
    /// Reduction direction.
    pub direction: String,
    /// Current evidence status.
    pub status: ClaimStatus,
    /// Limitation or pending obligation.
    pub limitation: String,
}

/// A fully specified hardness experiment template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardnessExperiment {
    /// Stable experiment identifier.
    pub experiment_id: String,
    /// Candidate problem identifier.
    pub candidate_id: String,
    /// Exact objective.
    pub objective: String,
    /// Data supplied to the adversary.
    pub adversary_receives: Vec<String>,
    /// Queries available to the adversary.
    pub permitted_queries: Vec<String>,
    /// Exact success condition.
    pub success_condition: String,
    /// Instance distribution.
    pub instance_distribution: String,
    /// Average- or worst-case model.
    pub case_model: CaseModel,
    /// Adversary model.
    pub adversary_model: AdversaryModel,
    /// Advantage definition, only populated after the experiment is specified.
    pub advantage_definition: String,
    /// Related known problems.
    pub known_related_problems: Vec<String>,
    /// Proposed reductions and their current status.
    pub potential_reductions: Vec<ReductionClaim>,
}

/// Registry description of one candidate research record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateDescriptor {
    /// Stable candidate identifier.
    pub candidate_id: String,
    /// Candidate name.
    pub name: String,
    /// Current claim classification.
    pub status: ClaimStatus,
    /// Mathematical domain summary.
    pub algebraic_domain: String,
    /// Public instance distribution summary.
    pub public_instance_distribution: String,
    /// Witness distribution summary.
    pub witness_distribution: String,
    /// Exact verified relation summary.
    pub verified_relation: String,
    /// Secret-assisted operation summary.
    pub legitimate_operation: String,
    /// Public leakage analysis summary.
    pub public_instance_leakage: String,
    /// Known related problems.
    pub known_related_problems: Vec<String>,
    /// Potential reductions.
    pub potential_reductions: Vec<ReductionClaim>,
    /// Known attack directions.
    pub known_attack_approaches: Vec<String>,
    /// Unresolved mathematical questions.
    pub unresolved_questions: Vec<String>,
    /// Source research record path.
    pub research_record: String,
}
