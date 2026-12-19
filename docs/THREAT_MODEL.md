# Threat Model

**Status:** Research threat model for Batch 0–2; there is no deployed system to defend.  
**Label:** `RESEARCH ONLY`

## 1. Scope

This threat model covers the AETHERYX research workspace and its candidate problem experiments. It
exists to guide attack analysis and security-model design. It does **not** describe a production
service, key management system, or protocol deployment.

## 2. Assets under study

| Asset | Meaning in the research problem | Public? |
| --- | --- | --- |
| Public instance | `(A, B, C)` for C01; `(F, U, delta)` for C02; `A` (and rank `k`) for C03 | Yes |
| Hidden witness | `X` for C01; a preimage `z` for C02; factors `(U, V)` for C03 | Supposedly secret in a hardness experiment, but C01 is publicly recoverable and C03 accepts any factor pair |
| Designated secret root | `x0` for C02 secret-assisted Newton path | Secret only in the experiment model; `U = F(x0)` is public |
| Experiment seed | 32-byte hex seed for `LabRng`, recorded alongside results | Public in the experiment record |
| OS-generated seed | Fresh seed from OS entropy for starting an experiment | May be recorded for reproducibility; never used for production keys |
| Artifact digest | SHA-256 digest in `PublicInstanceEnvelope` | Public integrity check, not a security proof |
| Documentation and status labels | Claims, evidence, requirement statuses, candidate decisions | Public |

There are **no production secrets** in this repository: no real private keys, no API keys, no
credentials, and no deployment configuration.

## 3. Adversary classes

### 3.1 Classical public-instance adversary

- **Capability:** polynomial-time (or explicitly bounded) classical computation; full public
  instance, public parameters, and public code; can evaluate maps and run linear algebra.
- **Goal:** produce a witness accepted by the public verifier, distinguish the public distribution
  from a null distribution, or recover hidden generator structure.
- **Batch 0–2 outcome:** succeeds completely against C01 by Gaussian elimination. Against C02/C03
  the attack effort is not characterised asymptotically.

### 3.2 Quantum adversary

- **Model:** fault-tolerant bounded-error quantum computation. Resource accounting must state
  logical qubits, gate depth, oracle construction/query model, and error-rate assumptions.
- **Analysis available in Batch 0–2:** an idealized Grover query-order calculation and
  analysis-only templates, including quantum algebraic and quantum decoding placeholders.
- **Goal:** recover a witness or distinguish distributions faster than classical bounds under the
  stated model.
- **Limitation:** no circuit-level or fault-tolerant resource estimate exists. An idealized
  square-root query count must not be presented as a practical attack or as evidence of resistance.

### 3.3 Side-channel and fault adversary

- **Scope:** any future secret-dependent implementation. The current laboratory primitives are
  **not** constant-time: field inversion uses exponentiation with data-dependent multiplication
  flow, matrix routines branch on values, and secret-dependent Newton iteration is not hardened.
- **Goal:** recover secret roots, witnesses, or intermediate values from timing, power,
  electromagnetic, cache, or fault behaviour.
- **Status:** `OPEN`; no side-channel analysis is included in Batch 0–2. See `V27-S09`.

### 3.4 Implementation and tooling adversary

- **Capability:** malformed serialized inputs, unexpected dimensions, non-finite statistics,
  tampered artifact envelopes, invalid experiment identifiers, or environment differences.
- **Goal:** crash, panic, mis-record, or mis-verify research artifacts.
- **Mitigations:** input validation, explicit error types, rejection tests, serialization
  round-trips, property tests, an unsafe-code ban, and fuzz targets (not yet run; see audit).

### 3.5 Protocol adversary

- **Capability:** replay, downgrade, transcript manipulation, message substitution, identity
  misbinding, and domain-separation confusion.
- **Status:** no protocol exists. `AETHERYX-VECTOR/0.1` is a research label only. See `V27-S10`.

## 4. Trust boundaries and assumptions

- The research environment, Rust toolchain, and dependency sources are trusted for experimental
  reproducibility. They are not a production supply chain.
- The recorded experiment seed is public; an adversary knows it and can reproduce all generated
  instances.
- `U = F(x0)` is intentionally public in C02. The hardness question is about finding a preimage,
  not hiding the base target.
- The verifier checks only the documented public relation. It does not enforce a hidden witness
  distribution.
- No key management, identity binding, or secure randomness boundary exists for production use.
- The OS random source is used only to create experiment seeds; if it fails, the error is
  returned (`SeedError::Os`).

## 5. What is out of scope

- production availability, backup, key recovery, and operational security;
- remote network services, TLS, or remote attestation;
- multi-tenant isolation and cloud deployment;
- regulatory compliance or certification;
- claims of security against adversaries with capabilities beyond the stated models;
- physical attacks outside the side-channel/fault discussion.

## 6. Candidate-specific threat views

### C01

The adversary knows `A`, `B`, `C` and computes `X = A^{-1} C B^{-1}`. There is no secret. This is
the disclosed negative control. Any use of C01 as a hardness assumption is invalid for the
full-rank square family.

### C02

The adversary knows `F`, `U`, and `delta` and can evaluate `F` and its Jacobian at chosen points.
The adversary seeks any `z` with `F(z) = U + delta`, not necessarily the designated root. Key
threats are public-root recovery from `(F, U)`, small-dimension algebraic attacks, structural
exploitation of the public Jacobian, and generic quantum search. None has been bounded for an
asymptotic parameter family.

### C03

The adversary knows `A` and its rank. The relation accepts any valid factors. Public rank and
standard rank-revealing factorization are direct threats; MinRank-style algebraic attacks are a
further analysis direction. No hidden-witness distribution has been established.

## 7. Security claim boundary

No threat model in this document is a security proof. The only claimed result of Batch 0–2 is a
transparent research apparatus and an honest account of open questions. See
[SECURITY_MODEL.md](SECURITY_MODEL.md) for the corresponding game templates and gates.
