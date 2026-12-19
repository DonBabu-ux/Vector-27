# Batch 0–2 Verification and Audit Report

**Milestone:** `AE-V27-SPEC-001` Batch 0–2  
**Label:** `RESEARCH ONLY`  
**Status:** Research foundation implemented and locally audited; **no cryptographic construction or
security claim is approved.**

## 1. Audit finding

**No VECTOR-27 candidate has a hardness proof, a security reduction, a benchmark-backed advantage,
or a security claim.** Batch 0–2 succeeds only as a research foundation: it provides the charter,
mathematical laboratory, candidate/hardness/attack/baseline frameworks, reproducibility tooling,
negative-control evidence, and an explicit list of unresolved mathematics.

- `V27-DSR-C01`: `DISPROVEN` as a hardness hypothesis for the full-rank square family; retained as
  a negative control.
- `V27-DSR-C02`: `PROPOSED`, unresolved.
- `V27-DSR-C03`: `UNKNOWN`, unresolved; overlaps known matrix factorization / MinRank.
- `VECTOR27-KEM-EXP`: `NotInstantiated`; construction refuses.
- `VECTOR27-SIG-EXP`: `NotInstantiated`; construction refuses.
- Requirements: `V27-S01` `TESTED` only for implemented primitives; `V27-S02`…`V27-S12` `OPEN`.

## 2. Implemented workspace

All 11 required crates are present in the workspace:

`vector27-core`, `vector27-math`, `vector27-random`, `vector27-lab`, `vector27-problems`,
`vector27-attacks`, `vector27-baselines`, `vector27-kem-exp`, `vector27-sign-exp`,
`vector27-verify`, `vector27-bench`.

The excluded `fuzz` package contains two deserialization targets and a generated lockfile.

Key implementation scope:

- identity, claim/evidence types, 12-entry requirement register, domain-separated SHA-256 digest;
- `Fp61`, modular arithmetic, dense polynomials, vectors, dense matrices with RREF/rank/kernel/
  solve/inverse, linear transformations, sparse multivariate polynomials, quadratic forms;
- deterministic ChaCha20 `LabRng`, OS-seeded experiment seed, serialization, JSONL experiment
  records, statistics, environment metadata;
- candidate descriptors and hardness-experiment templates for C01, C02, C03;
- direct C01 solver, bounded preimage search, base degree-two linearization, idealized Grover
  query-order analysis, and 12 analysis-only attack templates covering the required attack
  families;
- versioned baseline metadata: FIPS 203/204/205, SP 800-208, Classic McEliece, HQC, UOV;
- gated KEM/signature namespaces;
- public-instance envelopes and workspace manifest binary;
- benchmark methodology metadata and Criterion targets;
- smoke experiment example and local audit scripts.

## 3. Verification commands and results

Environment: Rust `1.100.1` pinned by `rust-toolchain.toml` (the local `rustc --version` recorded
in experiment metadata was `rustc 1.100.1 (20ddd0171 2026-11-25)`), Linux aarch64.

| Check | Command | Result |
| --- | --- | --- |
| Formatting | `cargo fmt --all -- --check` | Pass |
| Static analysis | `cargo clippy --workspace --all-targets -- -D warnings` | Pass (no warnings) |
| Tests | `cargo test --workspace --no-fail-fast` | Pass: 57 passed, 0 failed |
| Benchmark compile | `cargo bench -p vector27-bench --no-run` | Pass: bench targets compiled; no results published |
| Manifest | `cargo run --quiet -p vector27-verify --bin vector27-verify` | Pass: manifest verified |
| Smoke experiment | `bash scripts/run_smoke.sh /tmp/aetheryx-smoke-final.jsonl` | Pass: 3 records written |
| Unsafe scan | `bash scripts/audit.sh` step 6 | Pass: no unsafe blocks/functions/impls/traits |
| Audit wrapper | `bash scripts/audit.sh` | Pass |

Test breakdown (57 total): attacks 4, baselines 2, bench 0, core 3, kem-exp 1, lab 6, math 19,
math property/integration 9, problems 7, random 2, sign-exp 1, verify 3.

Manifest values: `schema_version = 1`, `candidate_count = 3`, `baseline_count = 22`,
`attack_plan_count = 12`, `requirement_count = 12`, `kem_status = not_instantiated`,
`signature_status = not_instantiated`.

### Smoke experiment observations

The smoke experiment is a reproducibility check at toy dimensions, not a security experiment or a
benchmark publication.

- C01 (dimension 4): public solver recovered the witness; outcome `Positive` (negative control for
  hardness).
- C02 (dimension 3, seed `0x22…`): zero-perturbation Newton inversion succeeded; unit-perturbation
  Newton inversion did **not** converge within 8 iterations; base degree-two linearization did
  **not** recover a verified preimage; bounded candidate list containing the root succeeded.
  Outcome `Inconclusive`.
- C03 (4x3 rank-2): factorization verified and observed rank matched; outcome `Positive`
  (relation check only; no hardness evidence).

The failed C02 trials are retained deliberately as negative/inconclusive observations.

### Fuzzing limitation

`fuzz/Cargo.lock` was generated. `cargo-fuzz` is not installed in this environment, and
`cargo check --manifest-path fuzz/Cargo.toml --bins` failed while building `libfuzzer-sys` because
no C++ compiler (`c++`) is available (`cc-rs` error). No fuzzing campaign was run. The fuzz
targets are present but this is recorded as an **environment limitation**, not a passed check.

### Disk/environment note

The shared root filesystem was near capacity during the batch (99% used; disk and inode pressure
from unrelated node_modules on the device). To avoid harming the environment, the local
`AETHERYX/target` build directory was removed after the final audit. The results above are from
the completed runs before cleanup; rebuilding with `cargo test --workspace` reproduces them.

### Post-audit-correction re-verification (current source state)

After applying the three Batch 0–2 audit-correction documentation edits (exact proptest
regression-seed path in the inventory, F5 page range `75–83`, and the test/experiment naming
convention in `docs/EXPERIMENT_PROTOCOL.md` §9 / `CONTRIBUTING.md`), the required checks were
re-run on the current source state before B3.0 publication. No Rust source files changed in this
correction; only documentation files changed.

- Source-file SHA-256 manifest (Cargo manifests/lockfiles and all `crates/` + `fuzz/` Rust
  sources): captured as `/tmp/opencode/aetheryx-source-files.sha256` for this re-verification run.
- `cargo fmt --all -- --check`: PASS.
- `cargo clippy --workspace --all-targets -- -D warnings`: PASS (no warnings).
- `cargo test --workspace --no-fail-fast`: PASS — **57 passed, 0 failed** (same breakdown as §3).
- `cargo run --quiet -p vector27-verify --bin vector27-verify`: PASS — manifest
  `schema_version=1, candidate_count=3, baseline_count=22, attack_plan_count=12, requirement_count=12, kem_status=not_instantiated, signature_status=not_instantiated`.

These results are not carried forward silently from an earlier source state; they were produced by
this re-verification run.

## 4. Defects found and fixed during review

The audit/testing process found and fixed real implementation and metadata defects rather than
reporting the first compile as sufficient:

1. **Quadratic-map coordinate indexing (`vector27-problems`).** `evaluate` and `jacobian`
   aggregated every quadratic form into every output coordinate. They now use `quadratic[output]`
   only. Added a hand-computed map test and a quadratic Taylor identity test.
2. **Linearization constant handling (`vector27-attacks`).** The base linearization treated the
   constant term as a free linear variable and ignored `map.constant`. It now moves the constant
   to the right-hand side and removes the spurious constant variable. Added an offset-linear test.
3. **Inconsistent linear systems (`vector27-math`).** `Matrix::solve_vector` could treat an
   augmented-column pivot as a coefficient pivot, causing a panic or wrong result on inconsistent
   systems. It now scans for zero coefficient rows with nonzero right-hand side and rejects them;
   added singular/inconsistent/underdetermined tests.
4. **Matrix inverse assembly (`vector27-math`).** Inverse columns were initially assembled as rows;
   fixed and covered by round-trip tests.
5. **Modular inverse (`vector27-math`).** Extended-Euclidean coefficient tracking used the wrong
   coefficient; fixed and tested (with zero/composite non-invertible cases still handled).
6. **Polynomial division (`vector27-math`).** Quotient allocation and zero-polynomial cases were
   corrected; round-trip property tests added.
7. **Quadratic-form validation (`vector27-math`).** Non-square matrices are now rejected by
   evaluate/gradient/hessian instead of indexing out of bounds.
8. **Baseline factual corrections (`vector27-baselines`).** ML-KEM security model corrected to
   IND-CCA2 with implicit rejection; Classic McEliece and HQC mathematical summaries corrected to
   remove erroneous quasi-cyclic/convolutional descriptions; version-specific citations retained.
9. **Test corrections.** A mistaken polynomial evaluation property and hand-arithmetic expected
   values were corrected so tests assert mathematical truths, not implementation quirks.

## 5. Unresolved mathematics and open work

1. **C02 hardness:** no reduction to MQ or any standard assumption; no parameter family or
   security-level mapping; no classical or quantum attack bound.
2. **C02 leakage:** `U = F(x0)` and public Jacobian structure may leak `x0`; witness distribution
   does not match the verifier's any-preimage acceptance; nonzero-perturbation Newton convergence
   is not guaranteed.
3. **C03 hardness:** public rank reveals generator structure; any valid factorization is
   accepted; overlap with MinRank/low-rank recovery is unresolved. A hidden-rank variant would be
   a new candidate and is not implemented.
4. **Quantum analysis:** only idealized Grover query-order scaling exists; no fault-tolerant
   resource accounting, quantum algebraic analysis, or quantum decoding definition for VECTOR-27.
5. **Construction gates:** no KEM, signature, hybrid combiner, or protocol exists; all formal
   game reductions are absent.
6. **Side channels:** laboratory code is not constant-time; no leakage measurements exist.
7. **Interoperability:** no cryptographic wire encodings or test-vector suite.
8. **Performance:** benchmark targets compile, but no benchmark results are published.
9. **Fuzzing:** targets exist but no campaign ran due to missing `cargo-fuzz`/C++ compiler.
10. **Formal verification:** none. Tests check behaviour on small/toy instances; they are not
    proofs.
11. **Prior art:** the review is bounded and not an exhaustive survey; a fresh current review is
    required before any gate reconsideration.
12. **Experiment metadata:** `source_dirty` is captured as `None`; dirty-tree status is not
    automatically detected.

## 6. Files created or changed in `AETHERYX`

All files under `AETHERYX/` are new relative to the parent repository (80 files total, excluding
ignored build artifacts). The complete file list is:

- Root: `.gitignore`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `README.md`,
  `SECURITY.md`, `CONTRIBUTING.md`
- CI/scripts: `.github/workflows/ci.yml`, `scripts/audit.sh`, `scripts/run_smoke.sh`
- Docs: `docs/IDENTITY.md`, `docs/RESEARCH_SPEC.md`, `docs/MATHEMATICAL_FOUNDATIONS.md`,
  `docs/CRYPTOGRAPHIC_ASSUMPTIONS.md`, `docs/THREAT_MODEL.md`, `docs/SECURITY_MODEL.md`,
  `docs/PRIOR_ART.md`, `docs/DECISIONS.md`, `docs/EXPERIMENT_PROTOCOL.md`
- Candidate records: `docs/research/V27-DSR-C01-dual-frame-negative-control.md`,
  `docs/research/V27-DSR-C02-local-quadratic-inverse.md`,
  `docs/research/V27-DSR-C03-low-rank-dual-factorization.md`
- Reports: `docs/reports/REQUIREMENT_STATUS.md`, `docs/reports/CANDIDATE_APPROVAL.md`,
  `docs/reports/BATCH0-2-AUDIT.md`
- Crates: all `crates/vector27-*/Cargo.toml` and source files under `crates/vector27-*/src/`;
  `crates/vector27-math/tests/properties.rs`;
  `crates/vector27-math/tests/properties.proptest-regressions`;
  `crates/vector27-attacks/examples/batch02_smoke.rs`; `crates/vector27-lab/build.rs`
- Fuzz: `fuzz/Cargo.toml`, `fuzz/Cargo.lock`, `fuzz/fuzz_targets/experiment_record.rs`,
  `fuzz/fuzz_targets/local_inversion_instance.rs`

No unrelated project files were modified. `AETHERYX/target` and generated local smoke results are
ignored/cleaned; no VCS commit or remote push was performed.
