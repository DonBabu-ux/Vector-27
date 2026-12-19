//! Reproducible benchmark methodology for AETHERYX.
//!
//! **RESEARCH ONLY.** This crate does not contain recorded benchmark results.
//! A result may be published only with complete environment, versions,
//! parameters, and execution method.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use vector27_core::RESEARCH_ONLY_LABEL;
use vector27_lab::EnvironmentMetadata;

/// Required benchmark methodology fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkMethodology {
    /// Benchmark identifier.
    pub benchmark_id: String,
    /// Mandatory experimental label.
    pub research_only: String,
    /// Exact source revision.
    pub source_revision: String,
    /// Rust compiler version.
    pub rustc_version: String,
    /// Operating-system and architecture.
    pub environment: EnvironmentMetadata,
    /// Exact input dimensions and parameters.
    pub parameters: String,
    /// Repetition and warm-up policy.
    pub execution_method: String,
    /// CPU frequency/governor policy, if known.
    pub cpu_governor: Option<String>,
    /// Whether power management was disabled, if known.
    pub power_management_disabled: Option<bool>,
}

impl BenchmarkMethodology {
    /// Constructs methodology metadata from a captured environment.
    #[must_use]
    pub fn new(
        benchmark_id: impl Into<String>,
        parameters: impl Into<String>,
        execution_method: impl Into<String>,
    ) -> Self {
        let environment = vector27_lab::environment_metadata();
        Self {
            benchmark_id: benchmark_id.into(),
            research_only: RESEARCH_ONLY_LABEL.to_owned(),
            source_revision: environment.source_revision.clone(),
            rustc_version: environment.rustc.clone(),
            environment,
            parameters: parameters.into(),
            execution_method: execution_method.into(),
            cpu_governor: None,
            power_management_disabled: None,
        }
    }
}

/// Returns the explicit statement that no result is recorded here.
#[must_use]
pub fn no_published_results_statement() -> &'static str {
    "NO BENCHMARK RESULTS ARE PUBLISHED IN THIS WORKSPACE; run and record them separately with complete methodology metadata."
}
