# Security Model and Claim Boundaries

**Status:** Target definitions only. No VECTOR-27 construction satisfies any game in this
document.  
**Label:** `RESEARCH ONLY`

## 1. Security claim

In Batch 0–2, AETHERYX makes **no cryptographic security claim**. The workspace provides:

- requirement obligations `V27-S01`…`V27-S12`;
- hardness-experiment templates for candidate problems;
- attack-analysis records and an attack framework;
- verification checks for research-artifact invariants; and
- an explicit construction gate.

Passing the workspace verification or laboratory tests means only that the research tooling and
documented invariants are consistent. It does not mean any candidate is hard or any scheme is
secure.

## 2. Hard problem game template

For a candidate relation `R`, define a game `Hard(b, A)`:

1. A challenger samples an instance `x` and, when the relation uses a hidden witness, a witness `w`
   according to the candidate distribution.
2. The adversary receives the public instance `x` (and any stated public auxiliary values).
3. The adversary may perform the permitted queries and outputs a candidate witness `w'`.
4. The game returns `1` iff `R(x, w')` verifies.

The advantage is

`Adv^hard_A(b) = Pr[Hard(b, A) = 1]`,

with probability over instance sampling and the adversary's coins (for randomized adversaries).
Whether the quantification is average-case or worst-case must be stated. The current candidate
records are templates: none supplies an asymptotic family, parameter mapping, or concrete
adversary bound.

For a decision/distinguishing variant, the game would sample either the real instance distribution
or a stated null distribution and ask the adversary to guess the source with advantage
`|Pr[guess = real] - 1/2|`. No validated distinguisher exists yet.

## 3. KEM security target (not instantiated)

`VECTOR27-KEM-EXP` is `NotInstantiated`. If a future experimental KEM is approved, its target must
specify at least:

- syntax: `KeyGen`, `Encaps`, `Decaps` with explicit randomness and decapsulation failure
  behaviour;
- correctness with a stated failure probability;
- an indistinguishability game (for example IND-CPA or IND-CCA with explicit decapsulation oracles
  and challenge rules);
- the exact reduction to a candidate assumption, including reduction loss and query bounds;
- canonical encodings, key validation, domain separation, and implicit-rejection handling;
- a side-channel and fault model.

No such construction or reduction exists. The current crate exposes only status metadata and
`KemUnavailableError::ConstructionGateOpen`.

## 4. Signature security target (not instantiated)

`VECTOR27-SIG-EXP` is `NotInstantiated`. A future experimental signature target must specify:

- syntax: `KeyGen`, `Sign`, `Verify` with message and context/domain handling;
- correctness and canonical encoding;
- an unforgeability game such as EUF-CMA with an explicit oracle model and accepted forgery
  definition;
- a reduction to a candidate assumption with loss and limitations;
- randomization, nonce, and fault/leakage assumptions;
- side-channel and fault considerations.

No such construction or reduction exists. The current crate exposes only status metadata and
`SignatureUnavailableError::ConstructionGateOpen`.

## 5. Hybrid composition target

`V27-S08` requires a reviewed combiner and a proof under the stated hybrid adversarial model. A
hybrid design needs:

- a precise statement of the component schemes and their assumptions;
- the combiner's key derivation, transcript binding, and domain separation;
- security games covering simultaneous classical and quantum adversaries;
- a proof or explicit argument showing the combiner does not weaken components;
- implementation and encoding compatibility analysis.

None of this has been attempted in Batch 0–2 (`OPEN`).

## 6. Side-channel and implementation model

`V27-S09` requires a constant-time review and leakage measurements for every secret-dependent
operation. The current `vector27-math` and candidate code explicitly are not constant-time:

- field inversion uses exponentiation with secret-dependent operations and is not constant-time;
- polynomial and matrix algorithms branch on field values;
- Newton iteration is data-dependent in the number of steps and linear-algebra branches;
- secret roots and witnesses are stored in ordinary serializable structs without zeroization.

No side-channel measurements have been made. Any future construction must treat the current
laboratory code as unsuitable for secret use.

## 7. Protocol model

`V27-S10` requires an analysed transcript with downgrade and replay resistance. There is no
protocol. The label `AETHERYX-VECTOR/0.1` is an identifier only. A future protocol must define
message encodings, transcript hashing, identity binding, freshness, error handling, and
transcript-security goals. All are `OPEN`.

## 8. Interoperability and encoding model

`V27-S11` requires stable encodings, test vectors, and a compatibility specification. Batch 0–2
provides only:

- JSON encodings for laboratory structures;
- `PublicInstanceEnvelope<T>` with schema version, `RESEARCH ONLY` label, candidate identifier,
  and SHA-256 payload digest;
- verification that the envelope schema, label, candidate registration, and digest are valid.

These are research artifact encodings, not cryptographic wire formats. Byte-level canonical
serialization and versioned test vectors for a construction are `OPEN`.

## 9. Performance model

`V27-S12` requires benchmarks with complete environment, versions, parameters, and methodology.
`vector27-bench` defines methodology metadata and compiles Criterion benchmark targets for field
multiplication, polynomial multiplication, and 24x24 matrix rank. No benchmark results are
published in this repository (`no_published_results_statement()`).

## 10. Requirement-to-model map

| Requirement | Model/obligation | Current status |
| --- | --- | --- |
| `V27-S01` | Correctness tests for adopted operations | `TESTED` for implemented primitives; candidate proofs absent |
| `V27-S02` | Legitimate secret-assisted operation | `OPEN` |
| `V27-S03` | Public-instance resistance / leakage | `OPEN` |
| `V27-S04` | Classical attack resistance | `OPEN` |
| `V27-S05` | Quantum attack resistance | `OPEN` |
| `V27-S06` | KEM game and reduction | `OPEN`; namespace `NotInstantiated` |
| `V27-S07` | Signature game and reduction | `OPEN`; namespace `NotInstantiated` |
| `V27-S08` | Hybrid composition proof | `OPEN` |
| `V27-S09` | Side-channel review | `OPEN` |
| `V27-S10` | Protocol analysis | `OPEN` |
| `V27-S11` | Interoperability and encodings | `OPEN` |
| `V27-S12` | Practical performance | `OPEN` |

## 11. Construction gate

The gate is closed. `vector27-kem-exp` and `vector27-sign-exp` both report
`NotInstantiated` and return a refusal error on attempted construction. A future gate transition
requires all items in `docs/RESEARCH_SPEC.md` §10 and explicit user approval. Until then, adding a
KEM or signature construction would violate the research protocol and the project non-goals.
