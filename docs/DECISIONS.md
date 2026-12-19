# Research and Engineering Decisions

**Status:** Record of Batch 0–2 decisions. Each decision is dated by milestone rather than a
claimed external approval unless stated.

| ID | Decision | Rationale | Status / consequence |
| --- | --- | --- | --- |
| D-001 | The workspace is `RESEARCH ONLY` and makes no production-security claim. | Prevents research artifacts from being mistaken for deployable cryptography. | `ESTABLISHED` project rule; enforced by labels, refusal crates, and docs. |
| D-002 | Batch 0–2 builds the research apparatus, not a KEM or signature. | The hardness and formal-security gates are not satisfied. | `ESTABLISHED`; `vector27-kem-exp` and `vector27-sign-exp` remain `NotInstantiated`. |
| D-003 | `vector27-kem-exp` and `vector27-sign-exp` expose only status metadata and explicit refusal errors. | Makes the construction gate executable and testable. | `TESTED`; construction attempts return `ConstructionGateOpen`. |
| D-004 | Every claim must use `ESTABLISHED`, `PROPOSED`, `PROVEN`, `DISPROVEN`, or `UNKNOWN` and carry evidence. | Enforces the research protocol and prevents silent overclaiming. | `ESTABLISHED`; implemented in `vector27-core::claims` and used throughout docs. |
| D-005 | Requirements are tracked as `V27-S01`…`V27-S12`; a requirement stays `OPEN` without a proof or test obligation. | Makes gaps explicit and keeps statuses auditable. | `ESTABLISHED`; register in `vector27-core::requirements`. Only `V27-S01` has `TESTED` scope for implemented primitives. |
| D-006 | The laboratory field is `Fp61` with prime modulus `2^61 - 1`. | `u128` multiplication fits, arithmetic is simple to explain, and the prime is established. | `ESTABLISHED`; no novelty claim. |
| D-007 | Deterministic experiments use ChaCha20 with a recorded 32-byte seed; OS randomness is only for creating an experiment seed. | Reproducibility without conflating laboratory RNG with production key generation. | `ESTABLISHED`; `LabRng` labeled research-only. |
| D-008 | `C01` (`A X B = C`) is retained as a `DISPROVEN` negative control rather than deleted. | It demonstrates the research protocol's ability to reject a plausible-looking relation and gives a reproducible public-solver test. | `PROVEN` elementary public recovery; candidate status `DISPROVEN`. |
| D-009 | `C02` (local quadratic inverse relation) remains `PROPOSED`, unresolved. | The relation reduces to a restricted multivariate quadratic system; no reduction, parameter family, or hardness bound exists. | `PROPOSED`; attacks and leakage analysis incomplete. |
| D-010 | `C03` (low-rank dual factorization) is recorded as `UNKNOWN`, overlapping known matrix factorization and MinRank territory. | Public rank and any-factor verification prevent a distinct hardness claim in the current formulation. | `UNKNOWN`; no security claim. |
| D-011 | FIPS 203/204/205 and other PQC works are baseline metadata only, never VECTOR-27 inventions. | Standards and prior schemes must be cited accurately. | `ESTABLISHED`; sizes transcribed only where exact values were available from the cited standard. |
| D-012 | Missing baseline object sizes are left `None` or omitted rather than estimated. | Avoids fabricated or version-confused metadata. | `ESTABLISHED`; Classic McEliece, HQC, and UOV records are descriptive only. |
| D-013 | The attack framework records analysis-only templates separately from implemented attacks. | Prevents an unimplemented attack plan from being reported as an executed experiment. | `ESTABLISHED`; `AttackStatus::{Implemented, AnalysisOnly, PublishedReference}` and `AttackEvidence::NotRun`. |
| D-014 | The linearization attack is a base degree-two linearization, not full XL. | Keeps the implemented claim exact; no higher-degree relations or Gröbner solving is implemented. | `TESTED` on a linear map and toy generated instances; failure is recorded as a valid outcome. |
| D-015 | Grover analysis reports only idealized query-order scaling with explicit caveats. | Computing `sqrt(N)` is not a practical resource estimate. | `TESTED` scaling formula; no quantum-resistance claim. |
| D-016 | No benchmark results are published in Batch 0–2. | Results must include complete environment/methodology and be actually measured; a compile check is not a benchmark result. | `ESTABLISHED`; `no_published_results_statement()` states this. |
| D-017 | Benchmark and verification targets must compile, even without publishing results. | Reduces the risk of an untested benchmark or manifest harness. | Verified by `cargo bench -p vector27-bench --no-run` and manifest execution. |
| D-018 | Fuzz targets are provided for deserialization but fuzzing execution is not claimed. | The build environment lacked `cargo-fuzz` and a C++ compiler required by `libfuzzer-sys`. | Fuzz lockfile generated; target compile failed at `c++` lookup; recorded as environment limitation. |
| D-019 | The workspace pins Rust `1.100.1` and commits `Cargo.lock`. | Reproducible builds and explicit dependency versions. | `ESTABLISHED`; `rust-toolchain.toml`, `Cargo.lock`, and `fuzz/Cargo.lock`. |
| D-020 | The workspace forbids `unsafe` code and denies missing documentation. | Reduces implementation risk and keeps public APIs self-describing. | `TESTED` by `scripts/audit.sh` unsafe scan and crate attributes. |
| D-021 | Negative and inconclusive experiment outcomes are first-class record values. | Prevents selective reporting and preserves failed attacks or non-convergent Newton runs. | `ESTABLISHED`; `ExperimentOutcome` includes `Negative`, `Inconclusive`, and `Error`. |
| D-022 | The local-inversion map treats `quadratic[i]` as the quadratic form for output coordinate `i`, and the linearization attack moves the constant term to the right-hand side. | Correctness fix found during review: the earlier implementation aggregated all quadratic forms into every output and treated the constant as a free linear variable. | `TESTED` by hand-computed evaluation/Jacobian and offset-linear tests. |
| D-023 | Linear solving explicitly rejects inconsistent systems and never treats an augmented-column pivot as a coefficient pivot. | Prevents panic and wrong results on inconsistent systems. | `TESTED` by inconsistent-system tests. |
| D-024 | Candidate `U = F(x0)` and the public Jacobian are treated as public leakage for C02. | The secrecy model cannot assume `U` or the base target is hidden. | `ESTABLISHED` for the research model; attacks remain open. |

## Open decision items

- Whether any algebraic relation can support a hardness candidate distinct from known MQ, MinRank,
  or factorization problems (`UNKNOWN`).
- Whether a C02 parameter family and reduction can be formulated without leakage from the public
  base target and Jacobian (`OPEN`).
- Whether a future construction gate should ever be opened (`OPEN`; requires user approval).
- Whether the C03 hidden-witness distribution can be defined so that public rank does not leak the
  generator structure (`OPEN`).
