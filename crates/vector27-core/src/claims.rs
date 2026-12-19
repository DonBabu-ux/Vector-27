//! Evidence-aware mathematical and cryptographic claim states.

use serde::{Deserialize, Serialize};

/// Required classification for every research claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClaimStatus {
    /// Supported by cited existing research.
    Established,
    /// A candidate conjecture that still requires investigation.
    Proposed,
    /// A formally demonstrated statement with a documented proof.
    Proven,
    /// Contradicted by a counterexample or attack.
    Disproven,
    /// Evidence is insufficient to classify the claim.
    Unknown,
}

/// Kind of evidence supporting or refuting a claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    /// A primary paper or standard.
    Publication,
    /// A documented formal derivation or proof artifact.
    Proof,
    /// A reproducible source-code experiment.
    Experiment,
    /// A counterexample.
    Counterexample,
    /// An implementation-backed attack.
    Attack,
    /// An explicit analyst judgment without proof.
    Analysis,
    /// A negative or unresolved observation.
    NegativeResult,
}

/// A traceable evidence reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    /// Evidence category.
    pub kind: EvidenceKind,
    /// Stable citation, path, or artifact identifier.
    pub reference: String,
    /// Optional explanatory note.
    pub note: Option<String>,
}

/// A classified research claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    /// Stable claim identifier.
    pub id: String,
    /// Exact claim text.
    pub statement: String,
    /// Required evidence classification.
    pub status: ClaimStatus,
    /// Supporting or refuting evidence.
    pub evidence: Vec<Evidence>,
}

impl Claim {
    /// Constructs a claim with its classification and evidence.
    pub fn new(
        id: impl Into<String>,
        statement: impl Into<String>,
        status: ClaimStatus,
        evidence: Vec<Evidence>,
    ) -> Self {
        Self {
            id: id.into(),
            statement: statement.into(),
            status,
            evidence,
        }
    }
}
