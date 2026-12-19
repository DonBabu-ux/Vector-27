//! Artifact envelopes and workspace verification.
//!
//! **RESEARCH ONLY.** This crate validates serialization and research-gate
//! metadata. It does not certify a cryptographic construction.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use thiserror::Error;
use vector27_attacks::templates::standard_attack_plans;
use vector27_baselines::baseline_registry;
use vector27_core::{
    EXPERIMENTAL_KEM_ID, EXPERIMENTAL_SIGNATURE_ID, RESEARCH_ID, RESEARCH_ONLY_LABEL, Sha256Digest,
    requirement_register,
};
use vector27_kem_exp::ExperimentalKemStatus;
use vector27_problems::candidate_descriptors;
use vector27_sign_exp::ExperimentalSignatureStatus;

/// Artifact verification error.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum VerificationError {
    /// The envelope schema was unsupported.
    #[error("unsupported artifact schema version: {0}")]
    UnsupportedSchema(u32),
    /// The envelope did not carry the research-only label.
    #[error("artifact is missing the mandatory research-only label")]
    MissingResearchLabel,
    /// The payload digest did not match.
    #[error("public-instance digest mismatch")]
    DigestMismatch,
    /// The candidate identifier did not match the registry.
    #[error("candidate identifier is not registered: {0}")]
    UnknownCandidate(String),
    /// A workspace-level invariant did not hold.
    #[error("workspace invariant failed: {0}")]
    WorkspaceInvariant(&'static str),
    /// Serialization failed.
    #[error("artifact serialization failed: {0}")]
    Json(String),
}

impl From<serde_json::Error> for VerificationError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error.to_string())
    }
}

/// A serializable envelope for a public mathematical instance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PublicInstanceEnvelope<T> {
    /// Envelope schema version.
    pub schema_version: u32,
    /// Mandatory experimental label.
    pub research_only: String,
    /// Registered candidate identifier.
    pub candidate_id: String,
    /// SHA-256 digest of the canonical payload bytes.
    pub payload_sha256: String,
    /// Public mathematical instance.
    pub payload: T,
}

impl<T> PublicInstanceEnvelope<T>
where
    T: Serialize,
{
    /// Constructs a verified envelope.
    ///
    /// # Errors
    ///
    /// Returns a JSON error if the payload cannot be serialized.
    pub fn new(candidate_id: impl Into<String>, payload: T) -> Result<Self, VerificationError> {
        let candidate_id = candidate_id.into();
        let payload_bytes = serde_json::to_vec(&payload)?;
        let digest = Sha256Digest::of_parts(b"public-instance-envelope", &[&payload_bytes]);
        Ok(Self {
            schema_version: 1,
            research_only: RESEARCH_ONLY_LABEL.to_owned(),
            candidate_id,
            payload_sha256: digest.to_hex(),
            payload,
        })
    }

    /// Recomputes and checks the payload digest.
    ///
    /// # Errors
    ///
    /// Returns an error for a wrong schema, missing label, unknown candidate,
    /// serialization failure, or digest mismatch.
    pub fn verify(&self) -> Result<(), VerificationError> {
        if self.schema_version != 1 {
            return Err(VerificationError::UnsupportedSchema(self.schema_version));
        }
        if self.research_only != RESEARCH_ONLY_LABEL {
            return Err(VerificationError::MissingResearchLabel);
        }
        if !candidate_descriptors()
            .iter()
            .any(|descriptor| descriptor.candidate_id == self.candidate_id)
        {
            return Err(VerificationError::UnknownCandidate(
                self.candidate_id.clone(),
            ));
        }
        let payload_bytes = serde_json::to_vec(&self.payload)?;
        let digest = Sha256Digest::of_parts(b"public-instance-envelope", &[&payload_bytes]);
        if digest.to_hex() != self.payload_sha256 {
            return Err(VerificationError::DigestMismatch);
        }
        Ok(())
    }
}

/// Workspace-level Batch 0–2 audit manifest.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorkspaceVerificationManifest {
    /// Manifest schema version.
    pub schema_version: u32,
    /// Canonical project identity.
    pub identity: vector27_core::identity::IdentityRecord,
    /// Mandatory label.
    pub research_only: String,
    /// Research milestone identifier.
    pub research_id: String,
    /// Number of registered candidates.
    pub candidate_count: usize,
    /// Number of baseline records.
    pub baseline_count: usize,
    /// Number of attack plans.
    pub attack_plan_count: usize,
    /// Number of requirements.
    pub requirement_count: usize,
    /// Experimental KEM status.
    pub kem_status: ExperimentalKemStatus,
    /// Experimental signature status.
    pub signature_status: ExperimentalSignatureStatus,
    /// Requirement register.
    pub requirements: Vec<vector27_core::Requirement>,
}

/// Builds the current workspace verification manifest.
#[must_use]
pub fn workspace_manifest() -> WorkspaceVerificationManifest {
    WorkspaceVerificationManifest {
        schema_version: 1,
        identity: vector27_core::identity::identity(),
        research_only: RESEARCH_ONLY_LABEL.to_owned(),
        research_id: RESEARCH_ID.to_owned(),
        candidate_count: candidate_descriptors().len(),
        baseline_count: baseline_registry().len(),
        attack_plan_count: standard_attack_plans().len(),
        requirement_count: requirement_register().len(),
        kem_status: vector27_kem_exp::status(),
        signature_status: vector27_sign_exp::status(),
        requirements: requirement_register(),
    }
}

/// Verifies the Batch 0–2 workspace invariants.
///
/// # Errors
///
/// Returns an error if identifiers, labels, registry coverage, or construction
/// gates are inconsistent.
pub fn verify_workspace() -> Result<WorkspaceVerificationManifest, VerificationError> {
    let manifest = workspace_manifest();
    if manifest.research_only != RESEARCH_ONLY_LABEL {
        return Err(VerificationError::WorkspaceInvariant(
            "missing research-only label",
        ));
    }
    if manifest.identity.experimental_kem != EXPERIMENTAL_KEM_ID
        || manifest.identity.experimental_signature != EXPERIMENTAL_SIGNATURE_ID
    {
        return Err(VerificationError::WorkspaceInvariant(
            "experimental identifiers changed",
        ));
    }
    if manifest.requirement_count != 12 {
        return Err(VerificationError::WorkspaceInvariant(
            "requirement register must contain 12 entries",
        ));
    }
    if manifest.kem_status != ExperimentalKemStatus::NotInstantiated
        || manifest.signature_status != ExperimentalSignatureStatus::NotInstantiated
    {
        return Err(VerificationError::WorkspaceInvariant(
            "experimental constructions must remain gated",
        ));
    }
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector27_math::{Field, Fp61, Vector};
    use vector27_problems::LocalInversionRelation;
    use vector27_random::{LabRng, Seed};

    #[test]
    fn public_instance_envelope_round_trips() {
        let seed = Seed::from_bytes([10_u8; 32]);
        let mut rng = LabRng::from_seed(seed);
        let (instance, _) = LocalInversionRelation::generate(&mut rng, 2);
        let envelope = PublicInstanceEnvelope::new(LocalInversionRelation::CANDIDATE_ID, instance)
            .expect("serializable payload");
        assert!(envelope.verify().is_ok());
    }

    #[test]
    fn workspace_gate_passes() {
        let manifest = verify_workspace().expect("valid workspace");
        assert_eq!(manifest.candidate_count, 3);
        assert_eq!(manifest.requirement_count, 12);
        assert_eq!(manifest.attack_plan_count, 12);
        assert_eq!(manifest.baseline_count, 22);
    }

    #[test]
    fn envelope_rejects_tampering_and_unknown_candidates() {
        let seed = Seed::from_bytes([13_u8; 32]);
        let mut rng = LabRng::from_seed(seed);
        let (instance, _) = LocalInversionRelation::generate(&mut rng, 2);
        let mut envelope =
            PublicInstanceEnvelope::new(LocalInversionRelation::CANDIDATE_ID, instance)
                .expect("serializable payload");
        assert_eq!(envelope.verify(), Ok(()));
        envelope.payload.target = Vector::new(vec![Fp61::ZERO; 2]);
        assert_eq!(envelope.verify(), Err(VerificationError::DigestMismatch));

        let mut forged =
            PublicInstanceEnvelope::new("V27-DSR-UNKNOWN", 7_u64).expect("serializable payload");
        assert_eq!(
            forged.verify(),
            Err(VerificationError::UnknownCandidate(
                "V27-DSR-UNKNOWN".to_owned()
            ))
        );
        forged.candidate_id = LocalInversionRelation::CANDIDATE_ID.to_owned();
        forged.research_only = "PRODUCTION".to_owned();
        assert_eq!(
            forged.verify(),
            Err(VerificationError::MissingResearchLabel)
        );
        forged.research_only = vector27_core::RESEARCH_ONLY_LABEL.to_owned();
        forged.schema_version = 2;
        assert_eq!(
            forged.verify(),
            Err(VerificationError::UnsupportedSchema(2))
        );
    }
}
