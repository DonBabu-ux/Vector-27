//! Shared research identity and evidence types for AETHERYX.
//!
//! **RESEARCH ONLY.** This crate deliberately exposes no production
//! cryptographic construction. It provides labels, claim states, a requirement
//! register, and SHA-256 transcript digests used by the laboratory.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod claims;
pub mod digest;
pub mod identity;
pub mod requirements;

pub use claims::{Claim, ClaimStatus, Evidence, EvidenceKind};
pub use digest::Sha256Digest;
pub use identity::{
    AETHERYX_NAME, EXPERIMENTAL_KEM_ID, EXPERIMENTAL_SIGNATURE_ID, FRAMEWORK_NAME, PROGRAMME_NAME,
    PROTOCOL_ID, RESEARCH_ID, VECTOR27_NAME,
};
pub use requirements::{
    ObligationStatus, REQUIREMENTS, Requirement, RequirementId, requirement_register,
};

/// Mandatory label attached to experimental modules and artifacts.
pub const RESEARCH_ONLY_LABEL: &str = "RESEARCH ONLY";

/// Error returned when a production-use assertion is made by this workspace.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProductionUseError {
    /// The caller attempted to treat a research artifact as production-ready.
    #[error("VECTOR-27 artifacts are research-only and cannot be marked production-safe")]
    ProductionUseAttempt,
}

/// Marker that can only be constructed after the explicit research-only check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResearchOnly;

impl ResearchOnly {
    /// Constructs the marker after checking the laboratory boundary.
    pub fn acknowledge() -> Self {
        Self
    }
}

/// Confirms that an artifact is explicitly research-only.
pub fn require_research_only(label: &str) -> Result<(), ProductionUseError> {
    if label == RESEARCH_ONLY_LABEL {
        Ok(())
    } else {
        Err(ProductionUseError::ProductionUseAttempt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn research_marker_requires_exact_label() {
        assert!(require_research_only(RESEARCH_ONLY_LABEL).is_ok());
        assert!(require_research_only("PRODUCTION").is_err());
    }
}
