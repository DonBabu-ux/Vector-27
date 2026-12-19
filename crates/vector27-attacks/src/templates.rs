//! Standard attack-analysis templates required by the research protocol.

use crate::model::{AttackAnalysis, AttackKind, ComputationModel};

/// Returns one analysis-only template for each required attack family not
/// implemented as a specialized executable routine.
#[must_use]
pub fn standard_attack_plans() -> Vec<AttackAnalysis> {
    let mut plans = Vec::with_capacity(12);

    plans.push(AttackAnalysis::analysis_only(
        AttackKind::GroebnerBasis,
        "Solve a quadratic system represented by a candidate map.".to_owned(),
        "Compute a Groebner basis over a finite field, then extract candidate roots.".to_owned(),
        "Polynomial in the number and degree of equations for a fixed elimination order; exact scaling is target-specific.".to_owned(),
        "Potentially polynomial in basis size; exact scaling is target-specific.".to_owned(),
        vec!["No Gröbner implementation or experiment is included in Batch 0–2.".to_owned()],
    ));

    plans.push(AttackAnalysis::analysis_only(
        AttackKind::RankKernel,
        "Recover a hidden dual frame or generator matrix from a public relation.".to_owned(),
        "Form the public coefficient matrix, compute rank, row-reduced form, and nullspace.".to_owned(),
        "O(r c min(r,c)) field operations for an r x c matrix.".to_owned(),
        "O(r c) field elements.".to_owned(),
        vec!["The rank/kernel primitives are implemented in vector27-math, but candidate-specific structural attacks are incomplete.".to_owned()],
    ));

    plans.push(AttackAnalysis::analysis_only(
        AttackKind::StructuralRecovery,
        "Recover hidden generator structure from public algebraic relations.".to_owned(),
        "Enumerate parameter-sharing, symmetries, coordinate changes, and low-rank structure."
            .to_owned(),
        "UNKNOWN — depends on candidate parameter family.".to_owned(),
        "UNKNOWN — depends on candidate parameter family.".to_owned(),
        vec!["No structural-recovery theorem is claimed.".to_owned()],
    ));

    plans.push(AttackAnalysis::analysis_only(
        AttackKind::StatisticalDistinguisher,
        "Distinguish public instance distributions from the intended hidden distribution.".to_owned(),
        "Predefine a statistic, evaluate it on independent seeded samples, and calibrate under a null model.".to_owned(),
        "O(t n) for n samples and a statistic costing O(t).".to_owned(),
        "O(n) observations plus statistic state.".to_owned(),
        vec!["No statistical distinguishers have been validated for a candidate family.".to_owned()],
    ));

    plans.push(AttackAnalysis::analysis_only(
        AttackKind::MeetInTheMiddle,
        "Find a witness by matching independently computable partial states.".to_owned(),
        "Enumerate two partial-state sets, hash or sort one, and search for matches.".to_owned(),
        "Approximately O(2^(N/2)) for an N-bit unstructured split, plus list-merging cost."
            .to_owned(),
        "O(2^(N/2)) list entries in the straightforward model.".to_owned(),
        vec![
            "Candidate-specific splitting points and state independence are unresolved.".to_owned(),
        ],
    ));

    plans.push(AttackAnalysis::analysis_only(
        AttackKind::CombinatorialSearch,
        "Search a constrained witness space defined by algebraic invariants.".to_owned(),
        "Enumerate invariant-consistent states with pruning.".to_owned(),
        "UNKNOWN — depends on the invariant system and branching factor.".to_owned(),
        "UNKNOWN — depends on pruning strategy.".to_owned(),
        vec!["No candidate has a defined combinatorial witness encoding.".to_owned()],
    ));

    plans.push(AttackAnalysis::analysis_only(
        AttackKind::Collision,
        "Find colliding public encodings or states where the relation is applicable.".to_owned(),
        "Define the collision target, apply the generic collision search, and verify candidates.".to_owned(),
        "Generic birthday bound is approximately O(2^(N/2)); candidate-specific structure may change it.".to_owned(),
        "Approximately O(2^(N/2)) stored states in the generic model.".to_owned(),
        vec!["No VECTOR-27 hash-like encoding has been defined.".to_owned()],
    ));

    plans.push(AttackAnalysis::analysis_only(
        AttackKind::Preimage,
        "Find a public instance preimage or relation witness.".to_owned(),
        "Use candidate-specific algebraic inversion, exhaustive search, or a generic search oracle.".to_owned(),
        "UNKNOWN — depends on candidate and field size.".to_owned(),
        "UNKNOWN — depends on candidate and search strategy.".to_owned(),
        vec!["Preimage hardness has not been established for any current candidate.".to_owned()],
    ));

    plans.push(AttackAnalysis::analysis_only(
        AttackKind::ClassicalBruteForce,
        "Enumerate a finite candidate witness space.".to_owned(),
        "Exhaustively enumerate all encodings and verify each candidate.".to_owned(),
        "O(|candidate space|) verification time.".to_owned(),
        "O(1) additional memory with streaming enumeration.".to_owned(),
        vec!["The full Fp61 witness space is too large for practical enumeration and is not benchmarked.".to_owned()],
    ));

    let quantum_grover = AttackAnalysis::analysis_only(
        AttackKind::QuantumSearch,
        "Find a marked witness in an unstructured finite search space.".to_owned(),
        "Ideal Grover search followed by direct verification.".to_owned(),
        "O(sqrt(|candidate space|)) oracle queries in the ideal model.".to_owned(),
        "Space and fault-tolerance overhead are target- and oracle-dependent.".to_owned(),
        vec!["Oracle construction and practical fault-tolerance costs are not modeled.".to_owned()],
    );
    plans.push(quantum_grover);

    let mut quantum_algebraic = AttackAnalysis::analysis_only(
        AttackKind::QuantumAlgebraic,
        "Solve or linearize a candidate algebraic relation using quantum algebraic techniques.".to_owned(),
        "Specify a quantum linear-system or polynomial-system algorithm and count all resources.".to_owned(),
        "UNKNOWN — no quantum algebraic algorithm has been selected or justified for a current candidate.".to_owned(),
        "UNKNOWN.".to_owned(),
        vec!["A classical-to-quantum algebraic speedup must not be asserted without a circuit-level analysis.".to_owned()],
    );
    quantum_algebraic.computation_model = ComputationModel::Quantum {
        resources: "Fault-tolerant bounded-error model; logical qubits, depth, and error assumptions are OPEN.".to_owned(),
    };
    plans.push(quantum_algebraic);

    let mut quantum_decoding = AttackAnalysis::analysis_only(
        AttackKind::QuantumDecoding,
        "Evaluate candidate decoding assumptions against quantum decoding algorithms and recent stabilizer-decoding literature.".to_owned(),
        "Construct the exact decoding problem, apply an identified algorithm, and account for decoding rate, noise, and oracle costs.".to_owned(),
        "UNKNOWN — no VECTOR-27 decoding problem has been defined.".to_owned(),
        "UNKNOWN.".to_owned(),
        vec!["This framework does not claim quantum resistance for any candidate.".to_owned()],
    );
    quantum_decoding.computation_model = ComputationModel::Quantum {
        resources: "Fault-tolerant bounded-error model; all candidate-specific resources are OPEN."
            .to_owned(),
    };
    plans.push(quantum_decoding);

    plans
}
