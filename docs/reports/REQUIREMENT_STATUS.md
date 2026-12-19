# Requirement Status Matrix (`V27-S01`…`V27-S12`)

**Status:** Batch 0–2 audit record. A requirement is `OPEN` unless a concrete proof or test
obligation discharges it.  
**Label:** `RESEARCH ONLY`

| ID | Requirement | Obligation | Current status | Evidence / remaining gap |
| --- | --- | --- | --- | --- |
| `V27-S01` | Mathematical correctness | Unit, boundary, property, and reference tests for every adopted operation | `TESTED` (implemented primitives only) | Field, modular, polynomial, matrix, linear-transformation, multivariate, quadratic-form, random, lab, candidate, attack, baseline, and verification tests pass. Candidate-level correctness and formal verification remain open. Tests are not formal proofs. |
| `V27-S02` | Efficient legitimate operation | Measured, reproducible secret-assisted operation | `OPEN` | C02 Newton inversion exists only as a toy experiment with checked convergence; no efficiency or success-probability analysis. C01 has no secret advantage; C03 has no distinct legitimate operation. |
| `V27-S03` | Public-instance resistance | Leakage analysis and attacks recovering hidden structure from public data | `OPEN` | C01 fails (public Gaussian elimination). C02 public target/Jacobian leakage unresolved. C03 public rank and any-factor verification unresolved. |
| `V27-S04` | Classical attack resistance | Classical attack analysis with reproducible results and parameter dependence | `OPEN` | Only C01 direct solver and base degree-two linearization are implemented. No asymptotic attack bound or parameter family for C02/C03. |
| `V27-S05` | Quantum attack resistance | Quantum resource analysis and bounds under an explicit model | `OPEN` | Only idealized Grover query-order scaling and analysis-only templates. No fault-tolerant resource accounting or quantum algebraic analysis. |
| `V27-S06` | Formal KEM security target | Reduction from a precisely stated KEM game to a candidate assumption | `OPEN` | No KEM. `vector27-kem-exp` is `NotInstantiated` and refuses construction. |
| `V27-S07` | Formal signature security target | Reduction from EUF-CMA or a scoped target to a candidate assumption | `OPEN` | No signature. `vector27-sign-exp` is `NotInstantiated` and refuses construction. |
| `V27-S08` | Hybrid composition security | Reviewed combiner and proof under a hybrid adversarial model | `OPEN` | Not attempted. |
| `V27-S09` | Side-channel resistance | Constant-time review and leakage measurements | `OPEN` | Laboratory code is explicitly not constant-time; no measurements. |
| `V27-S10` | Protocol security | Analysed transcript with downgrade and replay resistance | `OPEN` | No protocol. `AETHERYX-VECTOR/0.1` is a label only. |
| `V27-S11` | Interoperability | Stable encodings, test vectors, and compatibility specification | `OPEN` | Only research JSON envelopes and a digest; no cryptographic wire format or test-vector suite. |
| `V27-S12` | Practical performance | Benchmarks with complete environment, versions, parameters, methodology | `OPEN` | Criterion targets compile; no benchmark results are published. |

## Summary

- `TESTED`: 1 of 12 (`V27-S01`, limited to implemented laboratory primitives).
- `OPEN`: 11 of 12.
- `PROVEN`: 0 cryptographic requirements.
- `DISPROVEN`: no requirement is marked disproven overall; candidate C01's hardness hypothesis is
  `DISPROVEN`.
- `NOT_APPLICABLE`: 0.

## Notes on `V27-S01` scope

`TESTED` means the repository's tests exercise the adopted operations and pass. It does not mean:

- formal verification of the implementation;
- correctness of an asymptotic parameter family;
- hardness of any candidate;
- security of any construction.

The implementation defects found during Batch 0–2 review (quadratic-map coordinate indexing,
constant handling in linearization, inconsistent-system handling in `solve_vector`) were fixed
and covered by regression tests before final verification.
