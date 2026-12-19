//! Canonical project identifiers.

/// Programme name.
pub const PROGRAMME_NAME: &str = "AETHERYX";
/// Mathematical framework name.
pub const FRAMEWORK_NAME: &str = "VECTOR-27";
/// Combined display name.
pub const AETHERYX_NAME: &str = "AETHERYX — VECTOR-27";
/// Short vector framework label.
pub const VECTOR27_NAME: &str = "VECTOR-27";
/// Research identifier for Batch 0–2.
pub const RESEARCH_ID: &str = "AE-V27-SPEC-001";
/// Experimental KEM identifier. No KEM is currently implemented or approved.
pub const EXPERIMENTAL_KEM_ID: &str = "VECTOR27-KEM-EXP";
/// Experimental signature identifier. No signature scheme is currently implemented or approved.
pub const EXPERIMENTAL_SIGNATURE_ID: &str = "VECTOR27-SIG-EXP";
/// Protocol research identifier.
pub const PROTOCOL_ID: &str = "AETHERYX-VECTOR/0.1";
/// Candidate research direction identifier.
pub const DSR_DIRECTION_ID: &str = "V27-DSR";

/// Returns the canonical immutable identity record.
#[must_use]
pub fn identity() -> crate::identity::IdentityRecord {
    crate::identity::IdentityRecord {
        programme: PROGRAMME_NAME.to_owned(),
        framework: FRAMEWORK_NAME.to_owned(),
        research_id: RESEARCH_ID.to_owned(),
        candidate_direction: DSR_DIRECTION_ID.to_owned(),
        experimental_kem: EXPERIMENTAL_KEM_ID.to_owned(),
        experimental_signature: EXPERIMENTAL_SIGNATURE_ID.to_owned(),
        protocol: PROTOCOL_ID.to_owned(),
        status: "RESEARCH BASELINE INITIATED — BATCH 0–2".to_owned(),
    }
}

/// Canonical immutable project identity.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IdentityRecord {
    /// Programme name.
    pub programme: String,
    /// Mathematical framework.
    pub framework: String,
    /// Research milestone identifier.
    pub research_id: String,
    /// Candidate direction identifier.
    pub candidate_direction: String,
    /// Experimental KEM identifier.
    pub experimental_kem: String,
    /// Experimental signature identifier.
    pub experimental_signature: String,
    /// Protocol identifier.
    pub protocol: String,
    /// Human-readable status.
    pub status: String,
}
