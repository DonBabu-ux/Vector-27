//! Reproducible experiment recording for AETHERYX.
//!
//! **RESEARCH ONLY.** Records include exact seeds, parameters, toolchain
//! metadata, observations, outcomes, and limitations. Negative and inconclusive
//! outcomes are first-class values and are never omitted.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod fixtures;
pub mod record;

pub use fixtures::{deterministic_matrix, deterministic_polynomial, deterministic_quadratic_form};
pub use record::{
    EnvironmentMetadata, ExperimentMetadata, ExperimentOutcome, ExperimentRecord,
    ExperimentRecorder, Measurement, Observation, RecorderError, StatisticalSummary, TrialResult,
    environment_metadata,
};
