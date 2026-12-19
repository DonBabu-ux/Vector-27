//! Gated namespace for future `VECTOR27-SIG-EXP` research.
//!
//! **RESEARCH ONLY.** Batch 0–2 intentionally does not implement a signature
//! scheme. A formal unforgeability target and a defensible hardness candidate
//! are prerequisites. This crate exposes only status metadata and an explicit
//! refusal path.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use vector27_core::{EXPERIMENTAL_SIGNATURE_ID, RESEARCH_ONLY_LABEL};

/// Current experimental signature status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExperimentalSignatureStatus {
    /// No construction has been specified.
    NotInstantiated,
    /// A construction exists only as an experiment.
    Experimental,
    /// A construction passed the project gates for a separate release.
    ApprovedResearchConstruction,
}

/// Why construction is unavailable.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SignatureUnavailableError {
    /// The hardness and formal-target gates have not been satisfied.
    #[error(
        "VECTOR27-SIG-EXP is not instantiated: the hardness and formal unforgeability gates remain open"
    )]
    ConstructionGateOpen,
}

/// Returns immutable experimental signature status.
#[must_use]
pub fn status() -> ExperimentalSignatureStatus {
    ExperimentalSignatureStatus::NotInstantiated
}

/// Returns the experimental identifier and mandatory label.
#[must_use]
pub fn identity() -> (&'static str, &'static str) {
    (EXPERIMENTAL_SIGNATURE_ID, RESEARCH_ONLY_LABEL)
}

/// Explicitly refuses construction until the research gate is satisfied.
pub fn refuse_construction() -> Result<(), SignatureUnavailableError> {
    Err(SignatureUnavailableError::ConstructionGateOpen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction_is_gated() {
        assert_eq!(status(), ExperimentalSignatureStatus::NotInstantiated);
        assert_eq!(
            refuse_construction(),
            Err(SignatureUnavailableError::ConstructionGateOpen)
        );
        assert_eq!(identity().0, "VECTOR27-SIG-EXP");
    }
}
