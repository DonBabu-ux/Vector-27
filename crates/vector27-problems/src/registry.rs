//! Candidate registry.

use crate::descriptor::CandidateDescriptor;
use crate::dual_frame::DualFrameEquation;
use crate::factorization::LowRankDualFactorization;
use crate::local_inversion::LocalInversionRelation;

/// Returns all current candidate descriptors.
#[must_use]
pub fn candidate_descriptors() -> Vec<CandidateDescriptor> {
    vec![
        DualFrameEquation::descriptor(),
        LocalInversionRelation::descriptor(),
        LowRankDualFactorization::descriptor(),
    ]
}

/// Serializes the candidate registry as canonical JSON.
#[must_use]
pub fn candidate_registry_json() -> String {
    serde_json::to_string_pretty(&candidate_descriptors())
        .expect("candidate descriptors are serializable")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_unique() {
        let descriptors = candidate_descriptors();
        let mut identifiers: Vec<_> = descriptors
            .iter()
            .map(|descriptor| descriptor.candidate_id.as_str())
            .collect();
        identifiers.sort_unstable();
        let count = identifiers.len();
        identifiers.dedup();
        assert_eq!(identifiers.len(), count);
    }
}
