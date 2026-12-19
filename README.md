# AETHERYX — VECTOR-27

**Research status:** Batch 0–2 research baseline  
**Canonical label:** `RESEARCH ONLY`  
**Research identifier:** `AE-V27-SPEC-001`  
**Protocol label:** `AETHERYX-VECTOR/0.1` (research label only; no protocol is implemented)

AETHERYX is a research workspace for testing whether a proposed algebraic relation can support a
post-quantum cryptographic assumption. Batch 0–2 builds the research charter, mathematical
laboratory, candidate problem records, hardness-game descriptions, attack-analysis framework,
baseline metadata, reproducible experiment tooling, and an explicit audit of unresolved
mathematics.

## What this workspace does not claim

- It does **not** implement a production cryptographic algorithm.
- It does **not** implement a KEM or signature scheme. `vector27-kem-exp` and
  `vector27-sign-exp` expose only `NotInstantiated` status and explicit refusal paths.
- It does **not** claim security, novelty, quantum resistance, efficiency, or side-channel
  resistance for any candidate.
- It does **not** publish benchmark results or concrete security levels.
- It does **not** contain a proof or reduction establishing hardness for any current candidate.

The Batch 0–2 success criterion is a **credible research foundation and an honest audit**, not a
secure construction.

## Current candidate findings

| Candidate | Relation | Status | Finding |
| --- | --- | --- | --- |
| `V27-DSR-C01` Dual-Frame Equation | `A X B = C` | `DISPROVEN` as a hardness hypothesis | Public Gaussian elimination recovers `X` for the full-rank square family; retained as a reproducible negative control. |
| `V27-DSR-C02` Local Quadratic Inverse Relation | `F(z) = U + delta` for a quadratic map over `GF(2^61-1)` | `PROPOSED`, unresolved | Overlaps multivariate quadratic (MQ) solving; no reduction, parameter family, or advantage proof exists. |
| `V27-DSR-C03` Low-Rank Dual Factorization | `A = U V^T` | `UNKNOWN`, unresolved | Overlaps known matrix factorization / MinRank territory; rank is public in the laboratory instances and no distinct hardness claim survives. |

No candidate has passed the construction gate. The experimental KEM and signature namespaces are
therefore intentionally inert.

## Workspace layout

| Path | Purpose |
| --- | --- |
| `crates/vector27-core` | Identity, claim statuses, evidence records, requirement register `V27-S01`…`V27-S12`, SHA-256 domain-separated digests. |
| `crates/vector27-math` | `Fp61` (`GF(2^61-1)`), modular arithmetic, dense polynomials, vectors, dense matrices, linear transformations, sparse multivariate polynomials, quadratic forms. |
| `crates/vector27-random` | Deterministic `LabRng` (ChaCha20) for experiments and OS-seeded experiment seeds. Research use only. |
| `crates/vector27-lab` | Fixtures, environment metadata, experiment records, JSONL recorder, statistical summaries. |
| `crates/vector27-problems` | Candidate descriptors, hardness experiment templates, and implementations of C01, C02, and C03. |
| `crates/vector27-attacks` | Direct dual-frame solver, bounded preimage search, base degree-two linearization, Grover query-order model, and analysis-only attack templates. |
| `crates/vector27-baselines` | Versioned comparison metadata for FIPS 203/204/205 and other established PQC/code/hash/multivariate foundations. Metadata only, never VECTOR-27 inventions. |
| `crates/vector27-kem-exp` | Gated KEM namespace; returns `NotInstantiated` and refuses construction. |
| `crates/vector27-sign-exp` | Gated signature namespace; returns `NotInstantiated` and refuses construction. |
| `crates/vector27-verify` | Public-instance envelopes, workspace invariant checks, and the `vector27-verify` manifest binary. |
| `crates/vector27-bench` | Benchmark methodology metadata and Criterion targets. No results are published. |
| `fuzz` | Excluded fuzz package with JSON deserialization targets. |
| `docs` | Charter, mathematical foundations, assumptions, threat/security models, prior art, decisions, protocols, candidate records, and audit reports. |
| `scripts` | Local audit and smoke-experiment scripts. |

## Quick start

Rust is pinned by `rust-toolchain.toml` to `1.100.1`.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
cargo bench -p vector27-bench --no-run
cargo run -p vector27-verify --bin vector27-verify
```

Run the reproducible smoke experiment (writes JSON Lines, not published benchmark data):

```bash
cargo run -p vector27-attacks --example batch02_smoke -- results/batch02-smoke.jsonl
```

Run the local audit wrapper:

```bash
bash scripts/audit.sh
```

## Documentation index

- [Research charter](docs/RESEARCH_SPEC.md)
- [Identity](docs/IDENTITY.md)
- [Mathematical foundations](docs/MATHEMATICAL_FOUNDATIONS.md)
- [Cryptographic assumptions](docs/CRYPTOGRAPHIC_ASSUMPTIONS.md)
- [Threat model](docs/THREAT_MODEL.md)
- [Security model](docs/SECURITY_MODEL.md)
- [Prior art and provenance](docs/PRIOR_ART.md)
- [Decisions](docs/DECISIONS.md)
- [Experiment protocol](docs/EXPERIMENT_PROTOCOL.md)
- Candidate records:
  - [C01 negative control](docs/research/V27-DSR-C01-dual-frame-negative-control.md)
  - [C02 local quadratic inverse](docs/research/V27-DSR-C02-local-quadratic-inverse.md)
  - [C03 low-rank dual factorization](docs/research/V27-DSR-C03-low-rank-dual-factorization.md)
- Reports:
  - [Requirement status matrix](docs/reports/REQUIREMENT_STATUS.md)
  - [Candidate approval and gate report](docs/reports/CANDIDATE_APPROVAL.md)
  - [Batch 0–2 verification and audit report](docs/reports/BATCH0-2-AUDIT.md)

## Claim classification

Every research claim in this workspace uses one of the required statuses:

- `ESTABLISHED` — supported by cited existing research or standard mathematics.
- `PROPOSED` — a candidate conjecture that still requires investigation.
- `PROVEN` — demonstrated with a documented derivation or proof artifact in this repository.
- `DISPROVEN` — contradicted by a counterexample or reproducible attack.
- `UNKNOWN` — evidence is insufficient to classify the claim.

Implementation tests check code behavior; they are not formal proofs of cryptographic security.

## Safety boundary

All code, documents, and artifacts here are `RESEARCH ONLY`. Do not use them to protect data,
credentials, or communications. See [SECURITY.md](SECURITY.md).
