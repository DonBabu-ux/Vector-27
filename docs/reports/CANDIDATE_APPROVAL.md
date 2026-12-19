# Candidate Approval and Gate Report

**Status:** No candidate is approved for cryptographic construction.  
**Label:** `RESEARCH ONLY`  
**Milestone:** Batch 0–2 (`AE-V27-SPEC-001`)

## 1. Gate checklist

A candidate may proceed toward a KEM/signature experiment only after all gates pass and the user
explicitly approves the transition.

| Gate | Requirement | C01 | C02 | C03 |
| --- | --- | --- | --- | --- |
| Hardness candidate survives analysis | `V27-S03`, `V27-S04`, `V27-S05` | FAIL — public solver | OPEN — no analysis complete | OPEN — public rank / equivalence |
| Formal assumption stated | `V27-S06`/`V27-S07` foundations | FAIL — no hardness | OPEN — no reduction or parameter family | OPEN — no distinct assumption |
| Legitimate operation | `V27-S02` | FAIL — no secret advantage | OPEN — toy Newton only | OPEN — no distinct operation |
| Public leakage analysed | `V27-S03` | FAIL — witness public | OPEN — `U` and Jacobian leakage unresolved | OPEN — rank public, any factors accepted |
| Classical attack analysis | `V27-S04` | FAIL — trivial recovery | OPEN | OPEN |
| Quantum analysis | `V27-S05` | FAIL — classical suffices | OPEN | OPEN |
| Side-channel review | `V27-S09` | N/A for construction | OPEN | OPEN |
| Encoding / interoperability | `V27-S11` | N/A | OPEN | OPEN |
| Protocol target | `V27-S10` | N/A | OPEN | OPEN |

## 2. Candidate decisions

### `V27-DSR-C01` — Dual-Frame Equation

- **Classification:** `DISPROVEN` as a hardness hypothesis.
- **Decision:** Rejected as a cryptographic candidate; retained as a reproducible negative
  control and test of the research protocol.
- **Reason:** For full-rank square `A` and `B`, `X = A^{-1} C B^{-1}` is public and computable in
  `O(n^3)` field operations.

### `V27-DSR-C02` — Local Quadratic Inverse Relation

- **Classification:** `PROPOSED`, unresolved.
- **Decision:** Not approved for construction; keep as a research direction.
- **Reason:** Overlaps MQ solving; no reduction, parameter family, leakage analysis, or hardness
  evidence. Public base target and Jacobian leakage are unresolved. The secret-assisted Newton
  case is a toy experiment.

### `V27-DSR-C03` — Low-Rank Dual Factorization

- **Classification:** `UNKNOWN`, unresolved.
- **Decision:** Not approved for construction; record as known-mathematics overlap.
- **Reason:** Standard rank factorization, public rank, and any-factor verification prevent a
  distinct hardness claim in the current formulation.

## 3. Experimental namespace status

| Namespace | Status | Behaviour |
| --- | --- | --- |
| `VECTOR27-KEM-EXP` (`vector27-kem-exp`) | `NotInstantiated` | `refuse_construction()` returns `ConstructionGateOpen`; test asserts this. |
| `VECTOR27-SIG-EXP` (`vector27-sign-exp`) | `NotInstantiated` | `refuse_construction()` returns `ConstructionGateOpen`; test asserts this. |

## 4. Conditions for reconsidering the gate

Before any gate is reopened:

1. a candidate must survive a current primary-source prior-art and attack review;
2. the assumption and its distribution must be stated precisely;
3. a reduction or explicit proof obligation must be documented with honest limitations;
4. the legitimate operation must be efficient, reproducible, and analysed for side channels;
5. exact KEM/signature games, encodings, and protocols must be specified;
6. the user must explicitly approve leaving the research gate.

No condition is satisfied in Batch 0–2.
