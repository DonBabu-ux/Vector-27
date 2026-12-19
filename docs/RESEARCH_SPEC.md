# AETHERYX — VECTOR-27 Research Specification (Batch 0–2)

**Status:** `ESTABLISHED` research charter for Batch 0–2  
**Label:** `RESEARCH ONLY`  
**Identifier:** `AE-V27-SPEC-001`  
**Date of record:** Batch 0–2 baseline

## 1. Purpose

AETHERYX investigates whether a public algebraic relation with a hidden witness can define a
plausible post-quantum hardness assumption and, only much later, support a research KEM or
signature construction. VECTOR-27 is the mathematical framework for these investigations.

Batch 0–2 exists to build the research apparatus before any cryptographic construction:

1. state the research rules and claim classifications;
2. implement a transparent mathematical laboratory;
3. define candidate problems and hardness games explicitly;
4. implement attack tools and honest analysis-only attack plans;
5. record established baselines and prior art;
6. make experiments reproducible and retain negative results; and
7. audit what is actually established, what is merely proposed, and what remains unknown.

## 2. Non-goals for Batch 0–2

The following are explicitly **out of scope**:

- a production cryptosystem;
- a KEM, signature, key exchange, or protocol implementation;
- security, novelty, quantum-resistance, performance, or side-channel claims;
- concrete parameter recommendations or security-level estimates;
- formal machine-checked proofs;
- fabricated benchmarks, citations, or reductions.

## 3. Claim and evidence protocol

Every claim must carry exactly one status:

| Status | Meaning |
| --- | --- |
| `ESTABLISHED` | Standard mathematics, a cited published result, or a project identity fact. |
| `PROPOSED` | A conjecture or research direction that has not been proved or disproved. |
| `PROVEN` | Demonstrated by a documented derivation or proof artifact in this repository. |
| `DISPROVEN` | Contradicted by a documented counterexample, attack, or logical argument. |
| `UNKNOWN` | Available evidence is insufficient to classify the claim. |

Evidence kinds are `Publication`, `Proof`, `Experiment`, `Counterexample`, `Attack`, `Analysis`,
and `NegativeResult` (`vector27_core::claims`).

Tests demonstrate implementation behaviour. They are not substitutes for proofs, reductions, or
cryptographic security arguments.

## 4. Requirements register

The complete register is `V27-S01`…`V27-S12`. A requirement remains `OPEN` unless there is a
proof or test obligation that discharges it. Current statuses are recorded in
`crates/vector27-core/src/requirements.rs` and `docs/reports/REQUIREMENT_STATUS.md`.

| ID | Requirement | Concrete obligation | Batch 0–2 status |
| --- | --- | --- | --- |
| `V27-S01` | Mathematical correctness | Unit, boundary, property, and reference tests for every adopted operation. | `TESTED` for implemented primitives; candidate-level mathematical correctness remains open. |
| `V27-S02` | Efficient legitimate operation | A measured, reproducible implementation of the proposed secret-assisted operation. | `OPEN` — Newton iteration exists only as a toy experiment; no efficiency claim. |
| `V27-S03` | Public-instance resistance | Leakage analysis and attacks that recover hidden structure from public data. | `OPEN` — C01 fails; C02/C03 unresolved. |
| `V27-S04` | Classical attack resistance | Classical analysis with reproducible results and explicit parameter dependence. | `OPEN` — no candidate analysis is complete. |
| `V27-S05` | Quantum attack resistance | Quantum resource analysis under an explicit computational model. | `OPEN` — only idealized Grover scaling and analysis templates exist. |
| `V27-S06` | Formal KEM security target | Reduction from a precisely stated KEM game to a candidate assumption. | `OPEN` — no KEM exists; construction gate closed. |
| `V27-S07` | Formal signature security target | Reduction from EUF-CMA or an explicitly scoped target to a candidate assumption. | `OPEN` — no signature exists; construction gate closed. |
| `V27-S08` | Hybrid composition security | Reviewed combiner and proof under the stated hybrid model. | `OPEN` — not attempted. |
| `V27-S09` | Side-channel resistance | Constant-time review and leakage measurements for secret-dependent operations. | `OPEN` — laboratory primitives are not constant-time. |
| `V27-S10` | Protocol security | Analysed transcript with downgrade and replay resistance. | `OPEN` — no protocol implemented. |
| `V27-S11` | Interoperability | Stable encodings, test vectors, and compatibility specification. | `OPEN` — only laboratory JSON envelopes exist. |
| `V27-S12` | Practical performance | Benchmarks with complete environment, versions, parameters, and methodology. | `OPEN` — benchmark targets compile; no results are published. |

## 5. Candidate problem protocol

A candidate record must specify:

1. **Algebraic domain** (field, dimensions, distributions).
2. **Public instance distribution** and exact sampling procedure.
3. **Witness distribution** and whether the relation accepts any witness or requires a designated
   hidden witness.
4. **Verified relation** that the verifier checks efficiently.
5. **Legitimate secret-assisted operation** and its actual complexity.
6. **Public-instance leakage** and structural invariants visible to the adversary.
7. **Known related problems** and prior art.
8. **Potential reductions** with direction, status, and limitations.
9. **Known attack approaches** and whether they are implemented, analysis-only, or published.
10. **Unresolved mathematical questions**.

The Batch 0–2 registry contains:

### `V27-DSR-C01` — Dual-Frame Equation (negative control)

- Relation: `A X B = C` over `GF(2^61 - 1)`.
- Current family: square matrices `A`, `B`, `C`, with `A` and `B` full rank.
- Status: **`DISPROVEN` as a hardness hypothesis.** Public Gaussian elimination recovers
  `X = A^{-1} C B^{-1}`. The candidate is retained deliberately as a negative control.
- Hardness objective: recover `X` satisfying `A X B = C`.

### `V27-DSR-C02` — Local Quadratic Inverse Relation

- Map: `F: GF(q)^n -> GF(q)^n`, `F(x) = Q(x) + L x + c`, `q = 2^61 - 1`.
- Public data: coefficients of `F`, base target `U = F(x0)`, and a perturbation `delta`.
- Hidden witness: a preimage `z` of `U + delta`; the secret-assisted path starts Newton iteration
  at the designated root `x0`.
- Status: **`PROPOSED`**, unresolved. The candidate overlaps random multivariate quadratic (MQ)
  solving. No reduction, parameter scaling, or hardness evidence exists.
- Leakage note: `U` is a public image of `x0`, and the Jacobian at `x0` is computable from public
  data and `U`; this must be analysed for structural recovery.

### `V27-DSR-C03` — Low-Rank Dual Factorization

- Relation: `A = U V^T` over `GF(2^61 - 1)`.
- Public data: `A` and the rank parameter `k` in the laboratory family.
- Status: **`UNKNOWN`**, unresolved. The relation is known matrix factorization / low-rank
  recovery and overlaps MinRank-style algebraic problems. The public instance rank is visible,
  and the verifier accepts any valid factor pair, so no distinct hidden-witness distribution or
  hardness claim has been defined.

## 6. Hardness-game template

Each candidate must eventually define an experiment with the following fields (implemented in
`vector27_problems::descriptor::HardnessExperiment`):

- `experiment_id` and `candidate_id`;
- exact `objective`;
- data and oracles the adversary receives;
- permitted queries;
- success condition and verification procedure;
- instance distribution and average-case/worst-case model;
- adversary model (classical, quantum, or both) with explicit resources;
- advantage definition;
- related problems and potential reductions with claim status.

A hardness game is not a security proof. A pass at a toy dimension is not evidence of asymptotic
hardness.

## 7. Attack-analysis framework

The attack framework must cover at least these families:

- direct algebraic substitution;
- degree-two linearization / XL-style elimination;
- Gröbner-basis computation;
- rank/kernel computation;
- structural recovery of hidden generator data;
- statistical distinguishers;
- meet-in-the-middle;
- combinatorial search;
- collision search;
- preimage search;
- classical brute force;
- Grover-style quantum search;
- quantum algebraic attacks;
- quantum decoding attacks.

For every attack, record: target, required input, algorithm, classical/quantum computation model,
time and memory complexity, success probability, parameter dependence, evidence state
(`Experiment`, `Counterexample`, `Literature`, `NotRun`), limitations, and the claim status it
affects.

Implemented in Batch 0–2:

- direct dual-frame public solver;
- bounded candidate-list preimage search;
- base degree-two linearization for C02 (no higher-degree XL relations);
- idealized Grover query-order calculation.

Analysis-only templates exist for the remaining families. An analysis-only template is **not** an
executed attack. Quantum models must never be presented as practical resource estimates without
gate, memory, oracle, and error-correction accounting.

## 8. Baseline framework

Comparison baselines are metadata records, not VECTOR-27 constructions and not implementations.
They must include family, status, mathematical foundation, assumption and its classification,
known attacks, security model, standard category where applicable, exact cited object sizes,
performance statement, implementation risks, and versioned citations.

Batch 0–2 records include FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA), NIST SP 800-208
(LMS/XMSS), and descriptive records for Classic McEliece, HQC, and UOV. Sizes are populated only
for standardized schemes where exact values were transcribed from the cited standard. Missing
sizes remain `None` rather than guessed.

## 9. Reproducibility and testing

- Every experiment records seed, parameters, environment, observations, summary, outcome,
  limitations, and notes (`vector27_lab`).
- Negative and inconclusive outcomes are retained (`ExperimentOutcome::Negative`,
  `Inconclusive`, `Error`).
- Deterministic laboratory randomness uses ChaCha20 seeded with a 32-byte hex seed. OS seeding is
  used only to create a seed that must still be recorded.
- Required checks: `cargo fmt`, `cargo clippy -- -D warnings`, workspace tests, benchmark target
  compilation, manifest verification, smoke experiment, and an unsafe-code scan.
- Fuzz targets exist for deserializing experiment records and local-inversion instances. The
  environment available for this batch lacked `cargo-fuzz` and a C++ compiler; this is recorded as
  an environment limitation rather than reported as a completed fuzzing run.

## 10. Gate criteria before any KEM or signature experiment

The following gates must be satisfied and explicitly approved by the user:

1. **Hardness gate:** a candidate survives public-leakage, structural, classical, and quantum
   analysis with a precise assumption and parameter family.
2. **Reduction gate:** a formal reduction or proof obligation is stated and either proved or
   explicitly scoped as open without overclaiming.
3. **Legitimate-operation gate:** secret-assisted operation is efficient and reproducible.
4. **Security-target gate:** exact KEM/signature game, adversary model, and advantage are defined.
5. **Implementation-safety gate:** constant-time and side-channel obligations are reviewed.
6. **Encoding/protocol gate:** canonical encodings, validation, domain separation, and test
   vectors are specified.

Batch 0–2 leaves every gate open or unsatisfied. `vector27-kem-exp` and `vector27-sign-exp` must
continue to refuse construction.

## 11. Batch 0–2 acceptance criteria and outcome

A successful Batch 0–2 delivers:

- the research charter and required documentation;
- a tested mathematical laboratory and deterministic experiment tooling;
- explicit candidate, hardness-game, attack, and baseline frameworks;
- a reproducible verification manifest and smoke experiment;
- an honest audit listing proofs, reductions, benchmarks, and security claims that are absent.

**Outcome:** the apparatus is in place and tested at the laboratory level. **No candidate has a
hardness proof, security reduction, benchmark-backed advantage, or security claim. The Batch 0–2
result is a research foundation, not a cryptographic construction.** See
`docs/reports/BATCH0-2-AUDIT.md` for the full audit.
