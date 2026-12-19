//! Candidate mathematical problems for VECTOR-27.
//!
//! **RESEARCH ONLY.** The modules implement transparent relations and toy
//! parameterizations for cryptanalysis. They do not define production KEMs or
//! signatures, and no candidate is asserted to be hard.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod descriptor;
pub mod dual_frame;
pub mod factorization;
pub mod local_inversion;
pub mod registry;

pub use descriptor::{
    AdversaryModel, CandidateDescriptor, CaseModel, HardnessExperiment, QuantumModel,
    QuantumResources, ReductionClaim,
};
pub use dual_frame::{DualFrameEquation, DualFrameInstance, DualFrameWitness};
pub use factorization::{LowRankDualFactorization, LowRankInstance, LowRankWitness};
pub use local_inversion::{
    LocalInversionInstance, LocalInversionRelation, LocalInversionSecretKey, QuadraticMap,
};
pub use registry::{candidate_descriptors, candidate_registry_json};
