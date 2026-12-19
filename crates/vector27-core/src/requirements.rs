//! Traceable V27 security and research requirements.

use serde::{Deserialize, Serialize};

/// Stable requirement identifiers from Batch 0–2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RequirementId {
    /// V27-S01.
    MathematicalCorrectness,
    /// V27-S02.
    EfficientLegitimateOperation,
    /// V27-S03.
    PublicInstanceResistance,
    /// V27-S04.
    ClassicalAttackResistance,
    /// V27-S05.
    QuantumAttackResistance,
    /// V27-S06.
    FormalKemSecurityTarget,
    /// V27-S07.
    FormalSignatureSecurityTarget,
    /// V27-S08.
    HybridCompositionSecurity,
    /// V27-S09.
    SideChannelResistance,
    /// V27-S10.
    ProtocolSecurity,
    /// V27-S11.
    Interoperability,
    /// V27-S12.
    PracticalPerformance,
}

impl RequirementId {
    /// Canonical `V27-Sxx` text.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MathematicalCorrectness => "V27-S01",
            Self::EfficientLegitimateOperation => "V27-S02",
            Self::PublicInstanceResistance => "V27-S03",
            Self::ClassicalAttackResistance => "V27-S04",
            Self::QuantumAttackResistance => "V27-S05",
            Self::FormalKemSecurityTarget => "V27-S06",
            Self::FormalSignatureSecurityTarget => "V27-S07",
            Self::HybridCompositionSecurity => "V27-S08",
            Self::SideChannelResistance => "V27-S09",
            Self::ProtocolSecurity => "V27-S10",
            Self::Interoperability => "V27-S11",
            Self::PracticalPerformance => "V27-S12",
        }
    }
}

/// Current disposition of a requirement obligation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ObligationStatus {
    /// No satisfying proof or test exists yet.
    Open,
    /// A reproducible test currently exercises the obligation.
    Tested,
    /// A formal proof artifact currently discharges the obligation.
    Proven,
    /// A counterexample or attack invalidates the requirement.
    Disproven,
    /// The requirement is not applicable at the current milestone.
    NotApplicable,
}

/// One traceable requirement and its obligation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requirement {
    /// Stable identifier.
    pub id: RequirementId,
    /// Requirement title.
    pub title: &'static str,
    /// Concrete proof or test obligation.
    pub obligation: &'static str,
    /// Current status.
    pub status: ObligationStatus,
}

/// All Batch 0–2 requirements in canonical order.
pub const REQUIREMENTS: [Requirement; 12] = [
    Requirement {
        id: RequirementId::MathematicalCorrectness,
        title: "Mathematical correctness",
        obligation: "Unit, boundary, property, and reference tests for every adopted operation.",
        status: ObligationStatus::Tested,
    },
    Requirement {
        id: RequirementId::EfficientLegitimateOperation,
        title: "Efficient legitimate operation",
        obligation: "A measured, reproducible implementation of the proposed secret-assisted operation.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::PublicInstanceResistance,
        title: "Public-instance resistance",
        obligation: "A leakage analysis and attacks that recover the hidden structure from public data.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::ClassicalAttackResistance,
        title: "Classical attack resistance",
        obligation: "Classical attack analysis with reproducible results and explicit parameter dependence.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::QuantumAttackResistance,
        title: "Quantum attack resistance",
        obligation: "Quantum resource analysis and attack bounds under an explicit computational model.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::FormalKemSecurityTarget,
        title: "Formal KEM security target",
        obligation: "A reduction from a precisely stated KEM game to a candidate assumption.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::FormalSignatureSecurityTarget,
        title: "Formal signature security target",
        obligation: "A reduction from EUF-CMA or an explicitly scoped target to a candidate assumption.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::HybridCompositionSecurity,
        title: "Hybrid composition security",
        obligation: "A reviewed combiner and proof under the stated hybrid adversarial model.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::SideChannelResistance,
        title: "Side-channel resistance",
        obligation: "Constant-time review and leakage measurements on every secret-dependent operation.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::ProtocolSecurity,
        title: "Protocol security",
        obligation: "An analysed protocol transcript with downgrade and replay resistance.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::Interoperability,
        title: "Interoperability",
        obligation: "Stable encodings, test vectors, and a compatibility specification.",
        status: ObligationStatus::Open,
    },
    Requirement {
        id: RequirementId::PracticalPerformance,
        title: "Practical performance",
        obligation: "Benchmarks with complete environment, versions, parameters, and methodology.",
        status: ObligationStatus::Open,
    },
];

/// Returns a serializable copy of the complete requirement register.
#[must_use]
pub fn requirement_register() -> Vec<Requirement> {
    REQUIREMENTS.to_vec()
}
