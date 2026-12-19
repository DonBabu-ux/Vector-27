//! Attack-analysis framework for VECTOR-27 candidates.
//!
//! **RESEARCH ONLY.** Implemented attacks are transparent laboratory tools.
//! Analysis-only templates never imply that an attack was run or succeeded.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod direct;
pub mod linearization;
pub mod model;
pub mod quantum;
pub mod templates;

pub use direct::{bounded_preimage_search, dual_frame_public_solver};
pub use linearization::{LinearizationAttack, LinearizationError};
pub use model::{AttackAnalysis, AttackEvidence, AttackKind, AttackStatus, ComputationModel};
pub use quantum::{GroverSearchAnalysis, QuantumSearchModel};
pub use templates::standard_attack_plans;
