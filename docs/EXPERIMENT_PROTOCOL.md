# Experiment and Reproducibility Protocol

**Status:** Protocol for Batch 0–2 experiments.  
**Label:** `RESEARCH ONLY`

## 1. Principles

1. **Record before claiming.** No result is reported without seed, parameters, environment,
   observations, outcome, and limitations.
2. **Determinism for laboratory instances.** Generated instances use `LabRng` seeded with a
   recorded 32-byte hexadecimal seed.
3. **OS entropy only for fresh seeds.** `generate_os_seed()` may create a new seed, but the seed
   must be recorded before the experiment can be reproduced.
4. **Preserve negative and inconclusive outcomes.** `Negative`, `Inconclusive`, and `Error` are
   valid outcomes and must not be silently dropped.
5. **Separate experiment from proof.** A successful small-dimension run is not a hardness proof.
6. **No benchmark publication without complete methodology.** Timing on a shared environment is
   not a benchmark result unless the methodology fields are complete.

## 2. Experiment record schema

`ExperimentRecord` contains:

- `metadata.schema_version` (currently `1`);
- `metadata.experiment_id` (ASCII letters, digits, `.`, `_`, `-`; non-empty);
- `metadata.candidate_id` (non-empty; one of the registered candidate identifiers or a declared
  experiment label);
- `metadata.research_id` (`AE-V27-SPEC-001`);
- `metadata.research_only` (must equal `RESEARCH ONLY`);
- `metadata.seed_hex` (64 hexadecimal characters representing 32 bytes);
- `metadata.parameters` (string-keyed JSON object with exact parameters);
- `metadata.environment`:
  - `os`, `architecture`;
  - exact `rustc` version captured at build time;
  - `source_revision` captured from `git rev-parse HEAD` if available;
  - `source_dirty` (currently `None`; a future improvement should capture dirty status);
- `outcome` (`positive`, `negative`, `inconclusive`, or `error`);
- `created_unix_ms` (Unix timestamp in milliseconds);
- `observations` (named numeric values with units);
- `summary` (count, mean, unbiased sample variance, minimum, maximum when observations exist);
- `trials` (index, success flag, optional elapsed nanoseconds, optional note);
- `measurements` (named measurements with units);
- `limitations` (explicit caveats);
- `notes` (analyst interpretation).

Records are appended as single JSON lines by `ExperimentRecorder::append`.

## 3. Required experiment procedure

1. Choose the candidate and exact relation.
2. Fix the dimension, seed, and all parameters; record them.
3. Run the implemented operation or attack exactly once per trial or with a declared budget.
4. Record raw observations, trial outcomes, timing only as a measurement, and limitations.
5. Record the outcome as `Positive`, `Negative`, `Inconclusive`, or `Error` according to the
   stated success condition.
6. If an attack fails or a Newton iteration does not converge, record that outcome; do not retry
   silently with a better seed and report only success.
7. Store the JSONL artifact outside version-controlled results if it contains machine-specific
   timing, or label it clearly as a local smoke run.

## 4. Smoke experiment

The repository includes a reproducible example:

```bash
cargo run -p vector27-attacks --example batch02_smoke -- /tmp/aetheryx-smoke.jsonl
```

It runs:

- **C01:** generate a 4x4 full-rank instance, run the public solver, verify recovery, and record
  the expected negative-control result.
- **C02:** generate a 3-variable quadratic map, run Newton inversion for zero perturbation and a
  unit perturbation, run base linearization on zero perturbation, and run a bounded candidate
  list containing the root.
- **C03:** generate a 4x3 rank-2 factorization, verify the witness, and record the observed rank.

The example writes actual output only. It makes no security or performance claim. Toy dimensions
and shared-environment timing must not be cited as benchmark evidence.

The local script wrapper is:

```bash
bash scripts/run_smoke.sh /tmp/aetheryx-smoke.jsonl
```

## 5. Benchmark methodology

`BenchmarkMethodology` requires:

- `benchmark_id`;
- `research_only` label;
- exact `source_revision`;
- exact `rustc_version`;
- `environment` (`os`, `architecture`, Rust and source revision);
- exact `parameters`;
- `execution_method` (repetitions, warm-up, input generation, measurement method);
- `cpu_governor` and `power_management_disabled` if known.

`vector27-bench` compiles Criterion targets for:

- `Fp61` multiplication;
- degree-31 polynomial multiplication over `Fp61`;
- rank of a fixed 24x24 `Fp61` matrix.

**No results are published.** The code exposes:

`"NO BENCHMARK RESULTS ARE PUBLISHED IN THIS WORKSPACE; run and record them separately with complete methodology metadata."`

A valid benchmark report must include the full methodology, machine/toolchain details, variance,
sample count, and raw outputs. Do not compare VECTOR-27 to standardized schemes without matched
parameters and measurements.

## 6. Verification and audit commands

Run the local audit:

```bash
bash scripts/audit.sh
```

Equivalently:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
cargo bench -p vector27-bench --no-run
cargo run --quiet -p vector27-verify --bin vector27-verify
```

Expected audit properties:

- formatting is clean;
- clippy reports no warnings with `-D warnings`;
- all workspace tests pass;
- the benchmark target compiles (but does not run/publish);
- the workspace manifest verifies 3 candidates, 12 requirements, gated KEM/signature status;
- no `unsafe` blocks/functions/impls/traits are found by the scan.

## 7. Environment capture limitations

- `build.rs` captures `rustc --version` and `git rev-parse HEAD`.
- `source_dirty` is not currently captured. Experiments on a dirty tree must note this manually.
- Wall-clock timings depend on the shared mobile environment and are not stable benchmark data.
- Fuzz targets are present under `fuzz/`. The available environment for this batch did not have
  `cargo-fuzz` or a C++ compiler needed by `libfuzzer-sys`, so fuzzing was not executed. This is
  recorded as a limitation, not a passed fuzz campaign.

## 8. Negative-result recording

When an attack or legitimate operation fails, record:

- the exact seed and dimension;
- the failure mode (inconsistent linearization, non-convergence, singular Jacobian, verification
  failure);
- the iteration or resource budget;
- whether failure is expected (for example, C01 public recovery succeeding is a negative control
  for hardness, while a Newton perturbation not converging is expected to be possible).

Do not convert a failed attack into a hardness claim. Absence of a successful attack is not
evidence of hardness.

## 9. Test and experiment naming conventions

The repository distinguishes four kinds of verification evidence. They are not interchangeable
and must not be merged into a single pass/fail claim.

| Evidence class | Location / mechanism | Naming convention | Counts as a `cargo test` test? |
| --- | --- | --- | --- |
| Mathematical verification test | `#[test]` functions in `crates/*/src/*.rs` (and integration tests), checking hand-derived values, identities, or structural invariants | Descriptive `snake_case` sentence stating the property, e.g. `jacobian_satisfies_the_quadratic_taylor_identity`, `evaluates_quadratic_form`, `invertible_matrix_inverse_round_trips` | Yes |
| Property test | `proptest!` functions in `crates/vector27-math/tests/properties.rs` | Descriptive `snake_case` universal property, e.g. `fp61_is_distributive`, `polynomial_division_round_trips` | Yes |
| Regression test | `#[test]` function added for a specific diagnosed defect, usually under `src` beside the fixed code | Descriptive name stating the corrected/rejected behaviour. New regression tests should use the prefix `regression_<short-defect>`; existing regressions added in Batch 0–2 keep their descriptive names and are identified in the audit inventory (`docs/reports/BATCH0-2-AUDIT.md` §3) | Yes |
| Smoke experiment | Cargo example `crates/vector27-attacks/examples/batch02_smoke.rs`, run via `scripts/run_smoke.sh` | Experiment ID `SMOKE-<CANDIDATE>-<OPERATION>`, e.g. `SMOKE-V27-DSR-C01-PUBLIC-SOLVER`; output is JSON Lines, not a Rust test function | No; recorded separately as 3 JSONL experiment records |

### Regression seed data

Proptest persists failing generated inputs in the checked-in file:

`crates/vector27-math/tests/properties.proptest-regressions`

This is test fixture data, not an executable test. It is replayed automatically by Proptest when
the corresponding property test runs. It must not be deleted to hide a past failure; any new
persisted seed should be reviewed alongside the property and the fix that makes it pass.

### Naming rules for future work

- Rust test function names are `snake_case` and should describe the checked behaviour, not the
  ticket or milestone number.
- A property test name states the universal property under test; it is not called a "proof".
- A regression test must be traceable to the defect record in the audit report and should not be
  renamed without updating that record.
- A smoke experiment is evidence that a small end-to-end workflow runs and records output. It is
  never counted as a unit test, a security experiment, or benchmark evidence.
- A mathematical verification test checks a stated identity or reference value at tested
  instances. It is not formal verification and does not establish asymptotic hardness.
