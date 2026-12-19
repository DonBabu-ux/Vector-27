//! Minimal reproducible Batch 0–2 smoke experiment.
//!
//! Run with:
//! `cargo run -p vector27-attacks --example batch02_smoke -- [output.jsonl]`
//!
//! The example records actual observations only. It makes no security claim.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use vector27_attacks::{LinearizationAttack, bounded_preimage_search, dual_frame_public_solver};
use vector27_core::RESEARCH_ONLY_LABEL;
use vector27_lab::{
    ExperimentMetadata, ExperimentOutcome, ExperimentRecord, ExperimentRecorder, Measurement,
    Observation, TrialResult,
};
use vector27_math::{Fp61, Vector};
use vector27_problems::{DualFrameEquation, LocalInversionRelation, LowRankDualFactorization};
use vector27_random::{LabRng, Seed};

fn field(value: u64) -> Fp61 {
    Fp61::new(value).expect("canonical value")
}

fn base_parameters() -> BTreeMap<String, serde_json::Value> {
    let mut parameters = BTreeMap::new();
    parameters.insert(
        "output".to_owned(),
        serde_json::Value::String(
            "actual smoke-run output; not a benchmark publication".to_owned(),
        ),
    );
    parameters
}

fn c01_record() -> ExperimentRecord {
    let seed = Seed::from_bytes([0x11; 32]);
    let mut rng = LabRng::from_seed(seed);
    let dimension = 4;
    let (instance, witness) = DualFrameEquation::generate(&mut rng, dimension);
    let started = Instant::now();
    let recovered = dual_frame_public_solver(&instance);
    let elapsed_ns = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
    let success = recovered
        .as_ref()
        .is_ok_and(|candidate| *candidate == witness)
        && recovered.as_ref().is_ok_and(|candidate| {
            DualFrameEquation::verify(&instance, candidate).unwrap_or(false)
        });

    let mut parameters = base_parameters();
    parameters.insert("dimension".to_owned(), serde_json::Value::from(dimension));
    let metadata = ExperimentMetadata::new(
        "SMOKE-V27-DSR-C01-PUBLIC-SOLVER",
        DualFrameEquation::CANDIDATE_ID,
        seed,
        parameters,
    )
    .expect("valid experiment metadata");
    let mut record = ExperimentRecord::new(
        metadata,
        if success {
            ExperimentOutcome::Positive
        } else {
            ExperimentOutcome::Negative
        },
        vec![Observation {
            name: "candidate_matrix_dimension".to_owned(),
            value: dimension as f64,
            unit: "field elements per side".to_owned(),
        }],
    )
    .expect("valid record");
    record.trials.push(TrialResult {
        trial: 0,
        success,
        elapsed_ns: Some(elapsed_ns),
        note: Some(
            "Successful public recovery is the expected negative control for hardness.".to_owned(),
        ),
    });
    record.measurements.push(Measurement {
        name: "public_solver_elapsed".to_owned(),
        value: elapsed_ns as f64,
        unit: "nanoseconds".to_owned(),
    });
    record.limitations.push(
        "Toy dimension on a shared mobile environment; timing is not a benchmark publication."
            .to_owned(),
    );
    record.notes.push(
        "C01 is DISPROVEN as a hardness hypothesis; public Gaussian elimination recovers X."
            .to_owned(),
    );
    record
}

fn c02_record() -> ExperimentRecord {
    let seed = Seed::from_bytes([0x22; 32]);
    let mut rng = LabRng::from_seed(seed);
    let dimension = 3;
    let (instance, secret_key) = LocalInversionRelation::generate(&mut rng, dimension);

    let zero_delta = Vector::new(vec![Fp61::new(0).expect("canonical"); dimension]);
    let base_inversion =
        LocalInversionRelation::secret_assisted_invert(&instance, &secret_key, &zero_delta, 8);

    let mut perturbation_coordinates = vec![Fp61::new(0).expect("canonical"); dimension];
    perturbation_coordinates[0] = field(1);
    let perturbation = Vector::new(perturbation_coordinates);
    let perturbed_inversion =
        LocalInversionRelation::secret_assisted_invert(&instance, &secret_key, &perturbation, 8);

    let linearization = LinearizationAttack::run(&instance, &zero_delta);
    let bounded_search = bounded_preimage_search(
        &instance,
        vec![
            secret_key.root.clone(),
            Vector::new(vec![field(0); dimension]),
        ],
    );

    let trials = vec![
        TrialResult {
            trial: 0,
            success: base_inversion.is_ok(),
            elapsed_ns: None,
            note: Some("zero-perturbation Newton inversion from the secret root".to_owned()),
        },
        TrialResult {
            trial: 1,
            success: perturbed_inversion.is_ok(),
            elapsed_ns: None,
            note: Some("perturbed target; success depends on field-level convergence".to_owned()),
        },
        TrialResult {
            trial: 2,
            success: linearization.is_ok(),
            elapsed_ns: None,
            note: Some("base degree-two linearization of the public system".to_owned()),
        },
        TrialResult {
            trial: 3,
            success: bounded_search.is_some(),
            elapsed_ns: None,
            note: Some("explicit bounded candidate list containing the root".to_owned()),
        },
    ];

    let mut parameters = base_parameters();
    parameters.insert("dimension".to_owned(), serde_json::Value::from(dimension));
    parameters.insert(
        "perturbation".to_owned(),
        serde_json::Value::String("e_0".to_owned()),
    );
    let metadata = ExperimentMetadata::new(
        "SMOKE-V27-DSR-C02-LOCAL-INVERSION",
        LocalInversionRelation::CANDIDATE_ID,
        seed,
        parameters,
    )
    .expect("valid experiment metadata");
    let mut record = ExperimentRecord::new(
        metadata,
        ExperimentOutcome::Inconclusive,
        vec![Observation {
            name: "candidate_dimension".to_owned(),
            value: dimension as f64,
            unit: "variables / equations".to_owned(),
        }],
    )
    .expect("valid record");
    record.trials = trials;
    record.limitations.push(
        "Toy dimension only; successful zero-delta inversion and bounded-list search are not hardness evidence.".to_owned(),
    );
    record.limitations.push(
        "Linearization and perturbed Newton outcomes are reported as observed without tuning."
            .to_owned(),
    );
    record.notes.push(
        "C02 remains PROPOSED/UNKNOWN as a hardness candidate; no reduction or security proof exists."
            .to_owned(),
    );
    record
}

fn c03_record() -> ExperimentRecord {
    let seed = Seed::from_bytes([0x33; 32]);
    let mut rng = LabRng::from_seed(seed);
    let rows = 4;
    let columns = 3;
    let rank = 2;
    let (instance, witness) = LowRankDualFactorization::generate(&mut rng, rows, columns, rank);
    let verified = LowRankDualFactorization::verify(&instance, &witness).unwrap_or(false);
    let observed_rank = instance.matrix.rank();

    let mut parameters = base_parameters();
    parameters.insert("rows".to_owned(), serde_json::Value::from(rows));
    parameters.insert("columns".to_owned(), serde_json::Value::from(columns));
    parameters.insert("declared_rank".to_owned(), serde_json::Value::from(rank));
    let metadata = ExperimentMetadata::new(
        "SMOKE-V27-DSR-C03-FACTORIZATION",
        LowRankDualFactorization::CANDIDATE_ID,
        seed,
        parameters,
    )
    .expect("valid experiment metadata");
    let mut record = ExperimentRecord::new(
        metadata,
        if verified {
            ExperimentOutcome::Positive
        } else {
            ExperimentOutcome::Negative
        },
        vec![Observation {
            name: "observed_rank".to_owned(),
            value: observed_rank as f64,
            unit: "matrix rank".to_owned(),
        }],
    )
    .expect("valid record");
    record.trials.push(TrialResult {
        trial: 0,
        success: verified,
        elapsed_ns: None,
        note: Some("direct verification of A = U V^T".to_owned()),
    });
    record.limitations.push(
        "Rank is public in this laboratory instance; no hiding construction is implemented."
            .to_owned(),
    );
    record.notes.push(
        "C03 is UNKNOWN and overlaps known matrix factorization / MinRank territory.".to_owned(),
    );
    record
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("results/batch02-smoke.jsonl"));
    let recorder = ExperimentRecorder::new(&output);
    for record in [c01_record(), c02_record(), c03_record()] {
        if record.metadata.research_only != RESEARCH_ONLY_LABEL {
            return Err("missing research-only label".into());
        }
        recorder.append(&record)?;
        println!(
            "{} outcome={:?} limitations={}",
            record.metadata.experiment_id,
            record.outcome,
            record.limitations.len()
        );
    }
    println!("wrote {}", recorder.path().display());
    Ok(())
}
