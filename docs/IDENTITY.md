# Project Identity

| Field | Value | Status |
| --- | --- | --- |
| Programme | `AETHERYX` | ESTABLISHED (project identity) |
| Framework | `VECTOR-27` | ESTABLISHED (project identity) |
| Display name | `AETHERYX — VECTOR-27` | ESTABLISHED (project identity) |
| Research milestone | `AE-V27-SPEC-001`, Batch 0–2 | ESTABLISHED (project record) |
| Candidate direction | `V27-DSR` | ESTABLISHED (project record) |
| Experimental KEM identifier | `VECTOR27-KEM-EXP` | RESEARCH ONLY; `NotInstantiated` |
| Experimental signature identifier | `VECTOR27-SIG-EXP` | RESEARCH ONLY; `NotInstantiated` |
| Protocol label | `AETHERYX-VECTOR/0.1` | Research label only; no protocol implemented |
| Mandatory artifact label | `RESEARCH ONLY` | Mandatory |
| Baseline status line | `RESEARCH BASELINE INITIATED — BATCH 0–2` | Current status |

These identifiers are exposed by `vector27_core::identity` and by `vector27_core::identity()`.

## Candidate identity

| Identifier | Name | Current status |
| --- | --- | --- |
| `V27-DSR-C01` | Dual-Frame Equation (negative control) | `DISPROVEN` as a hardness hypothesis |
| `V27-DSR-C02` | Local Quadratic Inverse Relation | `PROPOSED`, unresolved |
| `V27-DSR-C03` | Low-Rank Dual Factorization | `UNKNOWN`, unresolved |

## Gate state

The experimental namespaces `VECTOR27-KEM-EXP` and `VECTOR27-SIG-EXP` are intentionally gated.
They expose metadata and refusal errors only. No production or experimental key encapsulation or
signature construction exists in this workspace.

## Provenance note

`Fp61`, ChaCha20, SHA-256, Gaussian elimination, Newton iteration, multivariate quadratic
solving, matrix factorization, and the cited standards are existing mathematics or technology.
The AETHERYX contribution in Batch 0–2 is the research organization, testable laboratory, and
honest negative/unknown audit of its own candidates. No novelty or security claim is made for the
identifiers or the laboratory code.
