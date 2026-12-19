//! Machine-readable experiment records and JSON Lines recording.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;
use vector27_core::{RESEARCH_ID, RESEARCH_ONLY_LABEL};
use vector27_random::Seed;

/// Recorder I/O or schema error.
#[derive(Debug, Error)]
pub enum RecorderError {
    /// The experiment identifier was empty or malformed.
    #[error("experiment identifier must contain only ASCII letters, digits, '.', '_', or '-'")]
    InvalidExperimentId,
    /// The record was missing required metadata.
    #[error("experiment record is missing required metadata: {0}")]
    MissingMetadata(&'static str),
    /// An artifact could not be written.
    #[error("failed to write experiment artifact: {0}")]
    Io(#[from] std::io::Error),
    /// JSON serialization failed.
    #[error("failed to serialize experiment record: {0}")]
    Json(#[from] serde_json::Error),
}

/// Environment metadata captured for every experiment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentMetadata {
    /// Operating-system family.
    pub os: String,
    /// CPU architecture.
    pub architecture: String,
    /// Exact Rust compiler version.
    pub rustc: String,
    /// Source revision, or `unknown` for an uncommitted tree.
    pub source_revision: String,
    /// Whether the source tree had uncommitted changes.
    pub source_dirty: Option<bool>,
}

/// Captures current process and build metadata.
#[must_use]
pub fn environment_metadata() -> EnvironmentMetadata {
    EnvironmentMetadata {
        os: std::env::consts::OS.to_owned(),
        architecture: std::env::consts::ARCH.to_owned(),
        rustc: option_env!("V27_RUSTC_VERSION")
            .unwrap_or("unknown")
            .to_owned(),
        source_revision: option_env!("V27_GIT_REVISION")
            .unwrap_or("unknown")
            .to_owned(),
        source_dirty: None,
    }
}

/// Immutable experiment metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExperimentMetadata {
    /// Record schema version.
    pub schema_version: u32,
    /// Stable experiment identifier.
    pub experiment_id: String,
    /// Candidate problem identifier.
    pub candidate_id: String,
    /// AETHERYX research milestone.
    pub research_id: String,
    /// Mandatory experimental label.
    pub research_only: String,
    /// Reproducibility seed in hexadecimal form.
    pub seed_hex: String,
    /// Exact experiment parameters.
    pub parameters: BTreeMap<String, serde_json::Value>,
    /// Execution environment.
    pub environment: EnvironmentMetadata,
}

impl ExperimentMetadata {
    /// Constructs validated experiment metadata.
    ///
    /// # Errors
    ///
    /// Returns [`RecorderError::InvalidExperimentId`] for an invalid identifier.
    pub fn new(
        experiment_id: impl Into<String>,
        candidate_id: impl Into<String>,
        seed: Seed,
        parameters: BTreeMap<String, serde_json::Value>,
    ) -> Result<Self, RecorderError> {
        let experiment_id = experiment_id.into();
        if experiment_id.is_empty()
            || !experiment_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        {
            return Err(RecorderError::InvalidExperimentId);
        }
        let candidate_id = candidate_id.into();
        if candidate_id.is_empty() {
            return Err(RecorderError::MissingMetadata("candidate_id"));
        }
        Ok(Self {
            schema_version: 1,
            experiment_id,
            candidate_id,
            research_id: RESEARCH_ID.to_owned(),
            research_only: RESEARCH_ONLY_LABEL.to_owned(),
            seed_hex: seed.to_hex(),
            parameters,
            environment: environment_metadata(),
        })
    }
}

/// Result of an individual trial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrialResult {
    /// Trial index.
    pub trial: usize,
    /// Whether the attack or test met its success condition.
    pub success: bool,
    /// Optional elapsed time in nanoseconds.
    pub elapsed_ns: Option<u64>,
    /// Optional failure or negative observation.
    pub note: Option<String>,
}

/// Raw numerical observation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    /// Observation name.
    pub name: String,
    /// Observed value.
    pub value: f64,
    /// Unit label.
    pub unit: String,
}

/// Descriptive statistic over observations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatisticalSummary {
    /// Number of observations.
    pub count: usize,
    /// Arithmetic mean.
    pub mean: f64,
    /// Unbiased sample variance; zero for one observation.
    pub sample_variance: f64,
    /// Minimum.
    pub minimum: f64,
    /// Maximum.
    pub maximum: f64,
}

impl StatisticalSummary {
    /// Computes a summary from observations.
    ///
    /// # Errors
    ///
    /// Returns an error when observations are empty or contain a non-finite
    /// value.
    pub fn from_observations(observations: &[Observation]) -> Result<Self, RecorderError> {
        if observations.is_empty() {
            return Err(RecorderError::MissingMetadata("observations"));
        }
        if observations
            .iter()
            .any(|observation| !observation.value.is_finite())
        {
            return Err(RecorderError::MissingMetadata("finite observations"));
        }
        let count = observations.len();
        let mean = observations
            .iter()
            .map(|observation| observation.value)
            .sum::<f64>()
            / count as f64;
        let sample_variance = if count == 1 {
            0.0
        } else {
            observations
                .iter()
                .map(|observation| {
                    let delta = observation.value - mean;
                    delta * delta
                })
                .sum::<f64>()
                / (count - 1) as f64
        };
        Ok(Self {
            count,
            mean,
            sample_variance,
            minimum: observations
                .iter()
                .map(|observation| observation.value)
                .fold(f64::INFINITY, f64::min),
            maximum: observations
                .iter()
                .map(|observation| observation.value)
                .fold(f64::NEG_INFINITY, f64::max),
        })
    }
}

/// Experiment-level interpretation. Negative and inconclusive results are retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExperimentOutcome {
    /// The stated success event was observed.
    Positive,
    /// A failure or counterexample was observed.
    Negative,
    /// Evidence was insufficient to decide.
    Inconclusive,
    /// The experiment could not complete.
    Error,
}

/// One named measurement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    /// Measurement name.
    pub name: String,
    /// Numeric value.
    pub value: f64,
    /// Unit label.
    pub unit: String,
}

/// Complete machine-readable experiment record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExperimentRecord {
    /// Immutable metadata.
    pub metadata: ExperimentMetadata,
    /// Experiment-level interpretation.
    pub outcome: ExperimentOutcome,
    /// Unix timestamp in milliseconds when the record was created.
    pub created_unix_ms: u128,
    /// Raw observations.
    pub observations: Vec<Observation>,
    /// Optional statistical summary.
    pub summary: Option<StatisticalSummary>,
    /// Trial outcomes.
    pub trials: Vec<TrialResult>,
    /// Named measurements.
    pub measurements: Vec<Measurement>,
    /// Explicit limitations.
    pub limitations: Vec<String>,
    /// Analyst notes.
    pub notes: Vec<String>,
}

impl ExperimentRecord {
    /// Constructs a record and computes its statistical summary.
    ///
    /// # Errors
    ///
    /// Returns [`RecorderError::MissingMetadata`] if observations are absent or
    /// non-finite.
    pub fn new(
        metadata: ExperimentMetadata,
        outcome: ExperimentOutcome,
        observations: Vec<Observation>,
    ) -> Result<Self, RecorderError> {
        let summary = if observations.is_empty() {
            None
        } else {
            Some(StatisticalSummary::from_observations(&observations)?)
        };
        let created_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_millis());
        Ok(Self {
            metadata,
            outcome,
            created_unix_ms,
            observations,
            summary,
            trials: Vec::new(),
            measurements: Vec::new(),
            limitations: Vec::new(),
            notes: Vec::new(),
        })
    }
}

/// Append-only JSON Lines experiment recorder.
#[derive(Debug, Clone)]
pub struct ExperimentRecorder {
    path: PathBuf,
}

impl ExperimentRecorder {
    /// Creates a recorder targeting a JSON Lines file.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the target path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends one record as a single JSON line.
    ///
    /// # Errors
    ///
    /// Returns [`RecorderError::Io`] or [`RecorderError::Json`] on failure.
    pub fn append(&self, record: &ExperimentRecord) -> Result<(), RecorderError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        let mut encoded = serde_json::to_string(record)?;
        encoded.push('\n');
        file.write_all(encoded.as_bytes())?;
        file.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn summary_retains_observations() {
        let observations = vec![
            Observation {
                name: "rank".to_owned(),
                value: 2.0,
                unit: "dimension".to_owned(),
            },
            Observation {
                name: "rank".to_owned(),
                value: 4.0,
                unit: "dimension".to_owned(),
            },
        ];
        let summary =
            StatisticalSummary::from_observations(&observations).expect("valid observations");
        assert_eq!(summary.count, 2);
        assert_eq!(summary.mean, 3.0);
        assert_eq!(summary.sample_variance, 2.0);
    }

    #[test]
    fn metadata_enforces_research_label() {
        let metadata = ExperimentMetadata::new(
            "candidate-test-1",
            "V27-DSR-C02",
            Seed::from_bytes([1_u8; 32]),
            BTreeMap::new(),
        )
        .expect("valid metadata");
        assert_eq!(metadata.research_only, RESEARCH_ONLY_LABEL);
    }

    #[test]
    fn metadata_rejects_malformed_identifiers() {
        assert!(matches!(
            ExperimentMetadata::new(
                "bad id with spaces",
                "V27-DSR-C02",
                Seed::from_bytes([1_u8; 32]),
                BTreeMap::new()
            ),
            Err(RecorderError::InvalidExperimentId)
        ));
        assert!(matches!(
            ExperimentMetadata::new(
                "",
                "V27-DSR-C02",
                Seed::from_bytes([1_u8; 32]),
                BTreeMap::new()
            ),
            Err(RecorderError::InvalidExperimentId)
        ));
        assert!(matches!(
            ExperimentMetadata::new(
                "valid-id",
                "",
                Seed::from_bytes([1_u8; 32]),
                BTreeMap::new()
            ),
            Err(RecorderError::MissingMetadata("candidate_id"))
        ));
    }

    #[test]
    fn summary_rejects_empty_or_non_finite_observations() {
        assert!(StatisticalSummary::from_observations(&[]).is_err());
        let observations = vec![Observation {
            name: "NaN".to_owned(),
            value: f64::NAN,
            unit: "none".to_owned(),
        }];
        assert!(StatisticalSummary::from_observations(&observations).is_err());
    }

    #[test]
    fn record_without_observations_is_valid() {
        let metadata = ExperimentMetadata::new(
            "empty-observations",
            "V27-DSR-C02",
            Seed::from_bytes([2_u8; 32]),
            BTreeMap::new(),
        )
        .expect("valid metadata");
        let record = ExperimentRecord::new(metadata, ExperimentOutcome::Inconclusive, Vec::new())
            .expect("empty observations are allowed");
        assert!(record.summary.is_none());
        assert_eq!(record.metadata.schema_version, 1);
    }
}
