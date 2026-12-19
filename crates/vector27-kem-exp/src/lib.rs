//! Gated namespace for future `VECTOR27-KEM-EXP` research.
//!
//! **RESEARCH ONLY.** Batch 0–2 intentionally does not implement a KEM. The
//! project milestone requires a defensible mathematical hardness candidate
//! before construction. This crate therefore exposes only status metadata and
//! an explicit refusal path.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use vector27_core::{EXPERIMENTAL_KEM_ID, RESEARCH_ONLY_LABEL};

/// Current experimental KEM status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExperimentalKemStatus {
    /// No construction has been specified.
    NotInstantiated,
    /// A construction exists only as an experiment.
    Experimental,
    /// A construction passed the project gates for a separate release.
    ApprovedResearchConstruction,
}

/// Why construction is unavailable.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum KemUnavailableError {
    /// The hardness candidate has not passed the construction gate.
    #[error(
        "VECTOR27-KEM-EXP is not instantiated: AE-V27-SPEC-001 has not established a defensible hardness candidate"
    )]
    ConstructionGateOpen,
}

/// Returns immutable experimental KEM status.
#[must_use]
pub fn status() -> ExperimentalKemStatus {
    ExperimentalKemStatus::NotInstantiated
}

/// Returns the experimental identifier and mandatory label.
#[must_use]
pub fn identity() -> (&'static str, &'static str) {
    (EXPERIMENTAL_KEM_ID, RESEARCH_ONLY_LABEL)
}

/// Explicitly refuses construction until the research gate is satisfied.
pub fn refuse_construction() -> Result<(), KemUnavailableError> {
    Err(KemUnavailableError::ConstructionGateOpen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction_is_gated() {
        assert_eq!(status(), ExperimentalKemStatus::NotInstantiated);
        assert_eq!(
            refuse_construction(),
            Err(KemUnavailableError::ConstructionGateOpen)
        );
        assert_eq!(identity().0, "VECTOR27-KEM-EXP");
    }
}
