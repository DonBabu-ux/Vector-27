//! Quantum attack resource analyses.
//!
//! These routines describe idealized query-complexity scaling. They do not
//! estimate practical feasibility and do not include error correction,
//! circuit compilation, data loading, or verification costs.

use serde::{Deserialize, Serialize};

/// Quantum search model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuantumSearchModel {
    /// Ideal Grover search over a marked-item oracle.
    IdealGrover,
    /// Bounded-error search with explicit resource accounting still required.
    BoundedError,
}

/// Grover-style generic-search analysis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroverSearchAnalysis {
    /// Selected model.
    pub model: QuantumSearchModel,
    /// Size of the classical search space.
    pub search_space_size: f64,
    /// Approximate oracle-query order.
    pub oracle_query_order: f64,
    /// Success probability under the selected model.
    pub success_probability: String,
    /// Explicit caveats.
    pub limitations: Vec<String>,
}

/// Computes the idealized Grover query order for a search-space size.
#[must_use]
pub fn grover_search_analysis(search_space_size: f64) -> GroverSearchAnalysis {
    let query_order = search_space_size.sqrt();
    GroverSearchAnalysis {
        model: QuantumSearchModel::IdealGrover,
        search_space_size,
        oracle_query_order: query_order,
        success_probability: "Constant probability in the ideal oracle model; bounded-error implementation cost is not modeled.".to_owned(),
        limitations: vec![
            "Oracle construction cost is excluded.".to_owned(),
            "Qubit initialization, routing, and error correction are excluded.".to_owned(),
            "A practical attack requires a complete fault-tolerant resource analysis.".to_owned(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grover_scaling_is_square_root() {
        let analysis = grover_search_analysis(1_000_000.0);
        assert!((analysis.oracle_query_order - 1_000.0).abs() < f64::EPSILON);
    }
}
