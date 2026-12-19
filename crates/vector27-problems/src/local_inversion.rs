//! Candidate local inversion of a public quadratic map.
//!
//! This is an experimental research record, not a cryptographic construction.
//! The map is `F(x) = Q(x) + Lx + c` over `GF(2^61 - 1)`. A secret root
//! `x0` with invertible Jacobian permits Newton iteration for nearby target
//! perturbations. The adversary receives only the public map and base target.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use vector27_core::ClaimStatus;
use vector27_math::field::Field;
use vector27_math::{Fp61, Matrix, Vector};
use vector27_random::LabRng;

use crate::descriptor::{
    AdversaryModel, CandidateDescriptor, CaseModel, HardnessExperiment, QuantumModel,
    QuantumResources, ReductionClaim,
};

/// Error in local-inversion operations.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum LocalInversionError {
    /// Public map dimensions are inconsistent.
    #[error("quadratic map dimensions are inconsistent")]
    InvalidDimensions,
    /// Newton iteration did not converge within its bound.
    #[error("Newton iteration did not converge in {0} iterations")]
    NonConvergence(usize),
    /// The Jacobian was singular.
    #[error("the local Jacobian is singular")]
    SingularJacobian,
}

/// A public quadratic map from `GF(q)^n` to `GF(q)^n`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct QuadraticMap {
    /// Linear coefficient matrix.
    pub linear: Matrix<Fp61>,
    /// One quadratic coefficient matrix per output coordinate.
    pub quadratic: Vec<Matrix<Fp61>>,
    /// Constant output vector.
    pub constant: Vector<Fp61>,
}

impl QuadraticMap {
    /// Constructs and validates a quadratic map.
    ///
    /// # Errors
    ///
    /// Returns [`LocalInversionError::InvalidDimensions`] if dimensions do not
    /// agree.
    pub fn new(
        linear: Matrix<Fp61>,
        quadratic: Vec<Matrix<Fp61>>,
        constant: Vector<Fp61>,
    ) -> Result<Self, LocalInversionError> {
        let dimension = linear.columns();
        if linear.rows() != dimension
            || constant.len() != dimension
            || quadratic.len() != dimension
            || quadratic
                .iter()
                .any(|matrix| matrix.rows() != dimension || matrix.columns() != dimension)
        {
            return Err(LocalInversionError::InvalidDimensions);
        }
        Ok(Self {
            linear,
            quadratic,
            constant,
        })
    }

    /// Evaluates the map in `O(n^3)` field operations.
    ///
    /// # Errors
    ///
    /// Returns [`LocalInversionError::InvalidDimensions`] for an incompatible
    /// input.
    pub fn evaluate(&self, point: &Vector<Fp61>) -> Result<Vector<Fp61>, LocalInversionError> {
        let dimension = self.linear.columns();
        if point.len() != dimension {
            return Err(LocalInversionError::InvalidDimensions);
        }
        let mut output = Vec::with_capacity(dimension);
        for row in 0..dimension {
            let mut value = *self.constant.get(row).expect("dimension checked");
            for column in 0..dimension {
                value = value
                    + *self.linear.get(row, column).expect("in bounds")
                        * *point.get(column).expect("in bounds");
            }
            let quadratic = self
                .quadratic
                .get(row)
                .expect("one quadratic form per output coordinate");
            let mut quadratic_value = Fp61::ZERO;
            for left in 0..dimension {
                for right in 0..dimension {
                    quadratic_value = quadratic_value
                        + *quadratic.get(left, right).expect("in bounds")
                            * *point.get(left).expect("in bounds")
                            * *point.get(right).expect("in bounds");
                }
            }
            value = value + quadratic_value;
            output.push(value);
        }
        Ok(Vector::new(output))
    }

    /// Computes the Jacobian at a point in `O(n^3)` field operations.
    ///
    /// # Errors
    ///
    /// Returns [`LocalInversionError::InvalidDimensions`] for an incompatible
    /// input.
    pub fn jacobian(&self, point: &Vector<Fp61>) -> Result<Matrix<Fp61>, LocalInversionError> {
        let dimension = self.linear.columns();
        if point.len() != dimension {
            return Err(LocalInversionError::InvalidDimensions);
        }
        let mut jacobian = Matrix::zeros(dimension, dimension);
        for output in 0..dimension {
            let quadratic = self
                .quadratic
                .get(output)
                .expect("one quadratic form per output coordinate");
            for derivative in 0..dimension {
                let mut value = *self.linear.get(output, derivative).expect("in bounds");
                for variable in 0..dimension {
                    let derivative_coefficient =
                        *quadratic.get(derivative, variable).expect("in bounds")
                            + *quadratic.get(variable, derivative).expect("in bounds");
                    value =
                        value + derivative_coefficient * *point.get(variable).expect("in bounds");
                }
                debug_assert!(jacobian.set(output, derivative, value));
            }
        }
        Ok(jacobian)
    }
}

/// Public instance for the local-inversion candidate.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LocalInversionInstance {
    /// Public quadratic map.
    pub map: QuadraticMap,
    /// Public base target `U = F(x0)`.
    pub target: Vector<Fp61>,
}

/// Secret key used only for the local inversion experiment.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LocalInversionSecretKey {
    /// Secret root of the public map.
    pub root: Vector<Fp61>,
}

/// Experimental relation and local inversion operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalInversionRelation;

impl LocalInversionRelation {
    /// Stable candidate identifier.
    pub const CANDIDATE_ID: &'static str = "V27-DSR-C02";

    /// Generates a toy instance with an invertible Jacobian at the secret root.
    #[must_use]
    pub fn generate(
        rng: &mut LabRng,
        dimension: usize,
    ) -> (LocalInversionInstance, LocalInversionSecretKey) {
        let map = QuadraticMap::new(
            rng.field_matrix(dimension, dimension),
            (0..dimension)
                .map(|_| rng.field_matrix(dimension, dimension))
                .collect(),
            rng.field_vector(dimension),
        )
        .expect("generated dimensions agree");

        let root = loop {
            let candidate = rng.field_vector(dimension);
            let jacobian = map.jacobian(&candidate).expect("dimensions agree");
            if jacobian.rank() == dimension {
                break candidate;
            }
        };
        let target = map.evaluate(&root).expect("dimensions agree");
        (
            LocalInversionInstance { map, target },
            LocalInversionSecretKey { root },
        )
    }

    /// Verifies that a witness is a preimage of the public target.
    ///
    /// # Errors
    ///
    /// Returns a dimension error if the witness is incompatible.
    pub fn verify(
        instance: &LocalInversionInstance,
        witness: &Vector<Fp61>,
    ) -> Result<bool, LocalInversionError> {
        Ok(instance.map.evaluate(witness)? == instance.target)
    }

    /// Performs bounded Newton inversion from the secret root.
    ///
    /// The operation solves `F(z) = U + delta`. It is only defined as a local
    /// operation for perturbations in the basin of attraction; convergence is
    /// checked rather than assumed.
    ///
    /// # Errors
    ///
    /// Returns an error when dimensions disagree, the Jacobian is singular, or
    /// iteration does not converge.
    pub fn secret_assisted_invert(
        instance: &LocalInversionInstance,
        secret_key: &LocalInversionSecretKey,
        delta: &Vector<Fp61>,
        maximum_iterations: usize,
    ) -> Result<Vector<Fp61>, LocalInversionError> {
        if delta.len() != instance.target.len() {
            return Err(LocalInversionError::InvalidDimensions);
        }
        let perturbed_target = instance.target.clone() + delta.clone();
        let mut point = secret_key.root.clone();
        for _ in 0..maximum_iterations {
            let value = instance.map.evaluate(&point)?;
            let residual = perturbed_target.clone() - value;
            if residual.as_slice().iter().all(|value| *value == Fp61::ZERO) {
                return Ok(point);
            }
            let jacobian = instance.map.jacobian(&point)?;
            let step = jacobian
                .solve_vector(&residual)
                .ok_or(LocalInversionError::SingularJacobian)?;
            point = point - step;
        }
        Err(LocalInversionError::NonConvergence(maximum_iterations))
    }

    /// Returns the formal hardness experiment for this candidate.
    #[must_use]
    pub fn hardness_experiment() -> HardnessExperiment {
        HardnessExperiment {
            experiment_id: "EXP-HARD-V27-DSR-C02-LOCAL-INVERSION".to_owned(),
            candidate_id: Self::CANDIDATE_ID.to_owned(),
            objective: "Given the public map and target, recover any point z with F(z) = U + delta.".to_owned(),
            adversary_receives: vec![
                "public quadratic map F".to_owned(),
                "public base target U = F(x0)".to_owned(),
                "public perturbation delta".to_owned(),
            ],
            permitted_queries: vec!["evaluation of F at adversary-selected points".to_owned()],
            success_condition: "The adversary outputs z and F(z) = U + delta.".to_owned(),
            instance_distribution: "For a stated dimension n, sample the map coefficients uniformly, sample x0 uniformly conditioned on det(J_F(x0)) != 0, set U = F(x0), and sample delta uniformly from GF(q)^n.".to_owned(),
            case_model: CaseModel::AverageCase,
            adversary_model: AdversaryModel::ClassicalAndQuantum {
                classical_time_budget: "PPT in the explicit input length; exact polynomial and parameter mapping are OPEN.".to_owned(),
                quantum: QuantumResources {
                    model: QuantumModel::FaultTolerant,
                    logical_qubits: None,
                    gate_depth: None,
                    query_budget: None,
                    error_rate_assumption: None,
                    limitations: vec![
                        "Generic quantum evaluation and preimage attacks have not been benchmarked.".to_owned(),
                        "Algebraic quantum attacks are unresolved.".to_owned(),
                    ],
                },
            },
            advantage_definition: "Adv^hard_A(lambda) = Pr[Exp^hard_A(lambda)=1], where the probability is over the stated instance distribution and the adversary's coins.".to_owned(),
            known_related_problems: vec![
                "random multivariate quadratic equation solving".to_owned(),
                "average-case polynomial-system solving".to_owned(),
                "random polynomial-map inversion".to_owned(),
            ],
            potential_reductions: vec![ReductionClaim {
                from: "random multivariate quadratic equation solving".to_owned(),
                to: "local quadratic-map inversion".to_owned(),
                direction: "The candidate instance is a restricted shifted MQ instance; the exact reduction and loss are OPEN.".to_owned(),
                status: ClaimStatus::Proposed,
                limitation: "No reduction has been written or proved.".to_owned(),
            }],
        }
    }

    /// Returns the candidate registry record.
    #[must_use]
    pub fn descriptor() -> CandidateDescriptor {
        CandidateDescriptor {
            candidate_id: Self::CANDIDATE_ID.to_owned(),
            name: "Local Quadratic Inverse Relation".to_owned(),
            status: ClaimStatus::Proposed,
            algebraic_domain: "Maps F: GF(2^61-1)^n -> GF(2^61-1)^n with F(x) = Q(x) + Lx + c.".to_owned(),
            public_instance_distribution: "Uniform coefficients and a uniformly sampled root conditioned on a nonsingular Jacobian; no security-parameter scaling is defined yet.".to_owned(),
            witness_distribution: "Any preimage of the perturbed target; the secret-assisted path starts from a designated root x0.".to_owned(),
            verified_relation: "F(z) = U + delta.".to_owned(),
            legitimate_operation: "Newton iteration initialized at secret x0; convergence and work bounds are empirical and currently OPEN.".to_owned(),
            public_instance_leakage: "U is one public image of x0; the full Jacobian at x0 is computable from public data and U.".to_owned(),
            known_related_problems: vec![
                "multivariate quadratic (MQ) solving".to_owned(),
                "shifted polynomial-system solving".to_owned(),
                "average-case polynomial-map inversion".to_owned(),
            ],
            potential_reductions: vec![ReductionClaim {
                from: "random multivariate quadratic equation solving".to_owned(),
                to: "local quadratic-map inversion".to_owned(),
                direction: "Candidate-to-candidate relation only; no formal reduction exists.".to_owned(),
                status: ClaimStatus::Proposed,
                limitation: "Dimension, error, and conditioning losses are unresolved.".to_owned(),
            }],
            known_attack_approaches: vec![
                "direct algebraic solving".to_owned(),
                "linearization/XL for small dimension".to_owned(),
                "Groebner-basis computation".to_owned(),
                "generic quantum preimage search".to_owned(),
                "structural recovery of the root from U".to_owned(),
            ],
            unresolved_questions: vec![
                "Does a secret root provide an asymptotic advantage, or only a constant-factor one?".to_owned(),
                "What parameter family supports a worst-to-average-case argument?".to_owned(),
                "Do classical or quantum algorithms exploit the public Jacobian singularity structure?".to_owned(),
            ],
            research_record: "docs/research/V27-DSR-C02-local-quadratic-inverse.md".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector27_random::Seed;

    #[test]
    fn generated_secret_assisted_operation_can_verify() {
        let seed = Seed::from_bytes([3_u8; 32]);
        let mut rng = LabRng::from_seed(seed);
        let (instance, secret_key) = LocalInversionRelation::generate(&mut rng, 2);
        let delta = Vector::new(vec![Fp61::ZERO, Fp61::ZERO]);
        let witness =
            LocalInversionRelation::secret_assisted_invert(&instance, &secret_key, &delta, 4)
                .expect("base target converges");
        assert!(LocalInversionRelation::verify(&instance, &witness).expect("valid witness"));
    }

    #[test]
    fn public_map_and_target_serialize() {
        let seed = Seed::from_bytes([4_u8; 32]);
        let mut rng = LabRng::from_seed(seed);
        let (instance, _) = LocalInversionRelation::generate(&mut rng, 2);
        let encoded = serde_json::to_string(&instance).expect("serializable instance");
        let decoded: LocalInversionInstance =
            serde_json::from_str(&encoded).expect("valid instance");
        assert_eq!(instance, decoded);
    }

    #[test]
    fn evaluate_and_jacobian_use_one_quadratic_form_per_output() {
        let field = |value: u64| Fp61::new(value).expect("canonical");
        let linear = Matrix::from_rows(vec![vec![field(1), field(0)], vec![field(0), field(1)]])
            .expect("linear matrix");
        let quadratic = vec![
            Matrix::from_rows(vec![vec![field(1), field(0)], vec![field(0), field(0)]])
                .expect("quadratic form"),
            Matrix::from_rows(vec![vec![field(0), field(1)], vec![field(0), field(0)]])
                .expect("quadratic form"),
        ];
        let map = QuadraticMap::new(linear, quadratic, Vector::new(vec![field(0), field(0)]))
            .expect("valid map");
        let point = Vector::new(vec![field(2), field(3)]);
        assert_eq!(
            map.evaluate(&point).expect("valid point"),
            Vector::new(vec![field(6), field(9)])
        );
        let jacobian = map.jacobian(&point).expect("valid point");
        assert_eq!(
            jacobian,
            Matrix::from_rows(vec![vec![field(5), field(0)], vec![field(3), field(3)]])
                .expect("jacobian")
        );
    }

    #[test]
    fn jacobian_satisfies_the_quadratic_taylor_identity() {
        let seed = Seed::from_bytes([11_u8; 32]);
        let mut rng = LabRng::from_seed(seed);
        let (instance, _) = LocalInversionRelation::generate(&mut rng, 3);
        let point = rng.field_vector(3);
        let direction = rng.field_vector(3);
        let jacobian = instance.map.jacobian(&point).expect("valid point");
        let linear_step = jacobian
            .multiply_vector(&direction)
            .expect("dimension matches");
        let moved = instance
            .map
            .evaluate(&(point.clone() + direction.clone()))
            .expect("valid point");
        let base = instance.map.evaluate(&point).expect("valid point");
        let quadratic_only = QuadraticMap::new(
            Matrix::zeros(3, 3),
            instance.map.quadratic.clone(),
            Vector::new(vec![Fp61::ZERO; 3]),
        )
        .expect("valid quadratic part");
        let second_order = quadratic_only
            .evaluate(&direction)
            .expect("valid direction");
        assert_eq!(moved, base + linear_step + second_order);
    }
}
