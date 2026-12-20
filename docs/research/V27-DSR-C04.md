# `V27-DSR-C04` — Candidate Discovery Record (Batch 3.2)

**Status:** `UNRESOLVED` (no C04 candidate selected). Individual tracks: see §8.  
**Label:** `RESEARCH ONLY`  
**Milestone:** `B3.2` (Candidate C04 discovery and definition)  
**Date context:** 2026-12-19 (repository working context).

## 0. Non-claim boundary (mandatory)

- This document is a research note. It **does not** claim a mathematical discovery, proof,
  security property, quantum resistance, production readiness, or benchmark-backed advantage.
- No C04 candidate is instantiated as `VECTOR27-KEM-EXP` or `VECTOR27-SIG-EXP` (both remain
  `NotInstantiated` in the workspace gates).
- C01 remains `DISPROVEN` (negative control), C02 remains `PROPOSED` (unresolved), C03 remains
  `UNKNOWN` (unresolved). No new evidence in this milestone justifies changing those
  classifications.
- Novelty/independence is **UNASSESSED** for all tracks below except where explicitly marked as
  overlap/rejected; B3.1 identified unverified prior-art leads that block novelty claims.

## 1. B3.1 gap follow-up (primary-source pass, bounded)

Before any novelty/independence claim, B3.2 performed a focused primary-source follow-up for the
B3.1 gaps named in `docs/research/C04_PRIOR_ART_REVIEW.md` §5. This pass is bounded and not a
complete literature survey.

| B3.1 gap / lead | Primary-source follow-up (verified metadata/pages) | What this closes | Remaining gap (blocks novelty claims) |
| --- | --- | --- | --- |
| Code-based syndrome decoding / ISD lineage | Berlekamp, McEliece, van Tilborg, “On the inherent intractability of certain coding problems”, *IEEE Trans. Inf. Theory* 24(3), 1978, pp. 384–386, DOI `10.1109/TIT.1978.1055873` (NP-completeness context for general decoding/coset-weights). Stern, “A method for finding codewords of small weight”, Coding Theory and Applications, LNCS 388, 1988, pp. 106–113, DOI `10.1007/BFb0019850`. Lee & Brickell, “An Observation on the Security of McEliece’s Public-Key Cryptosystem”, EUROCRYPT 1988, LNCS 330, pp. 275–280, DOI `10.1007/3-540-45961-8_25`. Finiasz & Sendrier, “Security Bounds for the Design of Code-Based Cryptosystems”, ASIACRYPT 2009, LNCS 5912, pp. 88–105, DOI `10.1007/978-3-642-10366-7_6`. Peters, “Information-Set Decoding for Linear Codes over F_q”, PQCrypto 2010, LNCS 6061, pp. 81–94, DOI `10.1007/978-3-642-12929-2_7`. | Confirms syndrome-decoding / codeword-finding / ISD is an established attack/complexity area with concrete primary sources; any C04 relation that exposes syndrome-like linear constraints must be compared against this class. | Prange (1962) original ISD, MMT/BJMM and modern ISD refinements, and code-equivalence/tensor-code attacks remain unverified leads in this workspace; no complete code-based hardness ledger. |
| Multivariate signature cryptanalysis beyond UOV | Kipnis & Shamir, “Cryptanalysis of the HFE Public Key Cryptosystem by Relinearization”, CRYPTO 1999, LNCS 1666, pp. 19–30, DOI `10.1007/3-540-48405-1_2`. (C02 record already covers MQ/XL/F4/F5 and UOV overlap context.) | Confirms algebraic relinearization/MinRank-style structural recovery is a primary risk for multivariate constructions; reinforces B3.1 warning for MQ-like C04 proposals. | HFE/ABC/modern UOV-signature cryptanalysis primary set remains incomplete; no parameter-level MQ signature comparison. |
| Noncommutative algebra cryptanalysis ledger | No primary noncommutative-cryptosystem cryptanalysis source fully verified in B3.2. | None. | **Unverified lead remains open.** No C04 noncommutative claim may be made. |
| Algebraic-variety-focused primary references | No dedicated algebraic-geometry/variety primary reference verified beyond polynomial-system solving context already in B3.1 (Courtois et al. 2000; Faugère 1999/2002). | Partial only (polynomial-ideal/solver context already verified). | **Unverified lead remains open** for variety-specific hardness/attack claims. |
| Tensor isomorphism / MCE-like definitions & attacks | Crossref keyword search returned irrelevant topology results and one non-primary ERC grant record; no primary tensor-isomorphism/MCE cryptographic definition/attack paper verified in B3.2. | None. | **Unverified lead remains open.** Any tensor/MCE-like C04 novelty claim is forbidden. |
| Average-case complexity (broader) | Ajtai (1996) and Regev (2009) remain the verified anchors (B3.1). No additional average-case framework primary source verified in B3.2. | None beyond B3.1. | **Unverified lead remains open** (Feigenbaum-Fortnow/Levin/random-self-reducibility scope not verified). |
| Multivariate signature cryptanalysis beyond recorded UOV baseline | Kipnis-Shamir verified (above); broader family not verified. | Partial. | **Unverified lead remains open.** |

**B3.2 screening consequence:** because multiple B3.1 gaps remain open (especially noncommutative
cryptanalysis, tensor-isomorphism/MCE, and complete code-based/MQ signature ledgers), novelty and
independence for all C04 tracks are **UNASSESSED**. Overlap is recorded where visible; absence of
an identified overlap is **not** evidence of novelty.

## 2. Candidate-discovery method (bounded)

Tracks were evaluated against the B3.1 overlap-risk map (`docs/research/C04_PRIOR_ART_REVIEW.md` §3)
and the C01–C03 failure modes:

- C01 failure mode: public linear algebra gives direct recovery.
- C02 failure mode: shifted MQ structure exposed to linearization/Gröbner/MQ attack surface;
  public base target/Jacobian leakage; any-preimage verifier mismatch.
- C03 failure mode: standard rank factorization / public rank leakage; verifier accepts any factor
  pair.

A track is eligible for “C04 candidate definition” only if it has: exact objects/distribution,
verifier, adversary objective, visible overlap analysis, and a rejection path. No track met the
evidence bar for a novelty claim or for registry instantiation.

## 3. Track C04-A — Masked quadratic witness with public linear image (REJECTED / MERGED INTO C02-C03 OVERLAP)

### 3.1 Exact mathematical definition (toy)

Let `q = 2^61 - 1`, field `F = F_q`. Fix small integers `m,n,r` with `r <= min(m,n)`.

- **Secret/witness:** matrices `U in F^{m x r}`, `V in F^{n x r}`, and vector `x in F^n`.
- **Public instance:** `A = U V^T in F^{m x n}` and `b = A x in F^m`.
- **Relation (verifier):** accept `(U',V',x')` iff `rank(U')<=r, rank(V')<=r` not required
  explicitly and `U' (V'^T x') == b` (equivalently any factorization/product producing `b`).
- **Adversary objective:** given `(A,b,m,n,r)` output any `(U',V',x')` satisfying `U'V'^T x' = b`.

### 3.2 Worked example (small)

`q=2305843009213693951 (F_2^61-1)`, `m=n=2,r=1`.
Choose `U=[1,2]^T`, `V=[3,1]^T`, `x=[5,4]^T`.
Then `A = U V^T = [[3,1],[6,2]]`, `b = A x = [19,38]`.
A public solver ignores factorization: solve linear system `A z = b` (rank 1, underdetermined)
to get one solution `z=[6,1]^T` (since 3*6+1*1=19, 6*6+2*1=38). Then output `(U'=I_2, V'=A^T, x'=z)`
is not directly valid because shapes mismatch; but simpler: output `(U=[1,0]^T,V=[19,38]^T,x=[1,0]^T)`
gives `U V^T x = [19,38]^T = b`. The witness is trivially forgeable from public `b`.

### 3.3 Adversarial / preliminary findings

- **Direct algebraic/public recovery:** the relation only constrains `A x = b`-style image data;
  once `A` is public, the problem collapses to linear algebra / factorization (C01/C03 overlap).
  A public adversary can construct a valid witness without recovering the generator secret.
- **Structural leakage:** public `A` exposes rank structure exactly as C03.
- **Quantum:** no hidden subgroup/period structure identified; Grover is irrelevant because
  classical polynomial-time algebraic recovery exists.

### 3.4 Equivalence / overlap analysis

| Compared problem | Relationship | Evidence |
| --- | --- | --- |
| C01 (`A X B = C`) | Overlap in public linear recovery failure mode | C01 record; elementary inversion. |
| C03 (`A = U V^T`) | Direct overlap: same public low-rank factorization object | C03 record; Gaussian elimination / rank factorization. |
| MinRank / low-rank recovery | Overlap risk | Buss-Frandsen-Shallit 1999 (verified). |
| MQ / polynomial systems | Not primary | — |

**Assessment:** not an independent candidate. It is a composition of already-documented C01/C03
failure modes.

### 3.5 Limitations

Toy example only; no parameter family; no distributional hardness claim; no implementation.

### 3.6 Decision

**REJECTED** as C04 (merged into C01/C03 overlap). No registry entry. No novelty claim.

## 4. Track C04-B — Rank-constrained quadratic preimage (REJECTED / MQ + MINRANK OVERLAP)

### 4.1 Exact mathematical definition (toy)

Let `F=F_q`, `q=2^61-1`. Fix `n,m`.

- **Secret/witness:** `x in F^n`.
- **Public instance:** quadratic map `F_qmap(x)_i = c_i + L_i(x) + x^T Q_i x` as in C02, plus a
  public matrix `M(x)=\sum_i x_i B_i` constrained to `rank(M(x)) <= r` for public `B_i`.
- **Relation:** accept `x` if `F_qmap(x)=t` and `rank(M(x))<=r`.
- **Adversary objective:** find any `x` satisfying both constraints.

### 4.2 Worked example (small)

`n=2,m=2,r=1,q=2^61-1`. Let `F_qmap` be identity-like linear map `F_qmap(x)=x` (degenerate quadratic
with zero Q/c), target `t=[1,2]`. Let `B_1=I_2`, `B_2=I_2`, so `M(x)=(x1+x2)I_2`. Constraint
`rank(M(x))<=1` forces `x1+x2=0`. Combined with `x=t` gives contradiction `[1,2]` infeasible.
A feasible toy: `t=[1,1]`, then unique solution `[1,1]` has `M=[2,0;0,2]` rank 2 (bad) — showing
constraints interact unsafely. This toy demonstrates structural inconsistency risk, not hardness.

### 4.3 Adversarial / preliminary findings

- **Algebraic attacks:** the quadratic-map component inherits C02's MQ/linearization/Gröbner
  surface (Courtois et al. 2000; Faugère 1999/2002; Kipnis-Shamir 1999 relinearization context).
- **Rank component:** rank/min-rank constraints are a known hard/problematic class depending on
  formulation (Buss-Frandsen-Shallit 1999) and are also a common cryptanalysis lever (Kipnis-Shamir).
- **Composition risk:** combining two constrained algebraic objects can make instances easier
  (overconstrained) or reduce to known MQ/MinRank systems; no evidence of independent hardness.
- **Quantum:** no structure justifying non-Grover claim; algebraic solvers/classical attacks
  dominate analysis.

### 4.4 Equivalence / overlap analysis

| Compared problem | Relationship | Evidence |
| --- | --- | --- |
| C02 local quadratic inversion | Direct overlap (quadratic-map inversion component) | C02 record; XL/F4/F5 prior art. |
| MQ / polynomial system solving | Direct overlap | Courtois 2000, Faugère 1999/2002 (verified). |
| MinRank/rank problems | Direct overlap | Buss-Frandsen-Shallit 1999; Kipnis-Shamir 1999 (verified). |
| C03 factorization | Partial overlap (rank structure) | C03 record. |

**Assessment:** not independent; combines known hard/attack-surfaced families without a
distinguishing reduction or average-case hardness argument.

### 4.5 Limitations

Toy only; no secure parameterization; no proof; no implementation; no evidence constraints are
satisfiable for useful distributions.

### 4.6 Decision

**REJECTED** as C04. No registry entry. No novelty claim.

## 5. Track C04-C — Syndrome-weighted quadratic consistency (UNRESOLVED / HIGH OVERLAP RISK)

### 5.1 Exact mathematical definition (toy)

Let `F=F_q`, `q=2^61-1`. Fix integers `n,m,k` and weight bound `w`.

- **Secret/witness:** `e in F^n` with low Hamming weight `wt(e) <= w` (or small-norm proxy) and
  auxiliary `z in F^k`.
- **Public instance:** matrix `H in F^{m x n}`, syndrome `s = H e in F^m`, and quadratic check
  `G(e,z)=0 in F^m` where `G` is a public quadratic map.
- **Relation:** accept `(e,z)` iff `H e == s`, `wt(e) <= w`, and `G(e,z)==0`.
- **Adversary objective:** recover any valid `(e,z)`.

### 5.2 Worked example (small)

`q=2^61-1, n=4,m=2,w=1,k=1`.
`H=[[1,0,1,1],[0,1,1,2]]`, secret `e=[0,0,3,0]`, `s=H e=[3,3]`.
Let `G(e,z)=e_0^2 + z - 0` (toy). A valid witness is `e=[0,0,3,0], z=0`.
An attacker sees syndrome equation `H e=s` (underdetermined linear) plus weight constraint and
quadratic check. For this toy, enumerating weight<=1 vectors over F_q is trivial in structure but
large by field size; over small field it would be standard syndrome decoding.

### 5.3 Adversarial / preliminary findings

- **Code-based overlap:** the `(H,s,wt(e)<=w)` component is syndrome-decoding-shaped. Established
  decoding/ISD foundations: Berlekamp-McEliece-van Tilborg 1978; Stern 1988; Lee-Brickell 1988;
  Finiasz-Sendrier 2009; Peters 2010 (all verified above). This is a major overlap risk.
- **MQ overlap:** `G(e,z)=0` adds MQ equations (C02/MQ surface; Courtois 2000; Faugère 1999/2002).
- **Weight over large field ambiguity:** Hamming weight over large prime fields is not the same as
  binary code weight; definition requires careful choice. A bad choice can trivialize or
  ill-pose the problem.
- **Quantum:** Grover affects brute-force search components at most quadratically; no evidence of
  quantum resistance. Structural algebraic/ISD attacks may dominate.
- **No advantage demonstrated:** no honest secret-assisted operation defined; no average-case
  distribution; no reduction.

### 5.4 Equivalence / overlap analysis

| Compared problem | Relationship | Evidence |
| --- | --- | --- |
| Syndrome decoding / codeword finding | High overlap risk | Berlekamp-McEliece-van Tilborg 1978; Stern 1988; Lee-Brickell 1988; Finiasz-Sendrier 2009; Peters 2010. |
| MQ / quadratic consistency | Direct overlap | Courtois 2000; Faugère 1999/2002. |
| C02 | Overlap via quadratic map | C02 record. |
| LWE/LPN-like noisy linear relations | Potential overlap risk (unverified for this exact form) | Regev 2009 gives LWE context; LPN/code equivalence not fully ledgered. |

**Assessment:** unresolved but currently unsuitable as a C04 candidate. Overlap risk is high and
novelty is UNASSESSED.

### 5.5 Limitations

No formal problem statement beyond toy; no field/weight model justified; no average-case
distribution; no honest algorithm; no reduction; no attack implementation; code-based ledger
incomplete.

### 5.6 Decision

**UNRESOLVED / NOT SELECTED**. No registry entry. No novelty claim.

## 6. Cross-track preliminary findings (adversarial)

- No track produced a candidate with a clear advantage over known problem families.
- All tracks intersect at least one verified overlap class (linear recovery, factorization,
  MQ/MinRank, or syndrome decoding).
- The dominant failure pattern is "composition of known structures" rather than a new primitive.
- Because B3.1 gaps remain open, a track with no identified attack in this note is still
  **UNASSESSED**, not safe.

## 7. Equivalence / overlap summary

| Track | Closest existing problems | Overlap assessment | Novelty |
| --- | --- | --- | --- |
| C04-A | C01 linear recovery, C03 low-rank factorization, MinRank | Direct overlap / merge | **No novelty claim; rejected** |
| C04-B | C02 MQ inversion, MQ/XL/F4/F5, MinRank/relinearization | Direct overlap | **No novelty claim; rejected** |
| C04-C | Syndrome decoding/ISD, MQ quadratic consistency, C02 | High overlap risk | **UNASSESSED; not selected** |

## 8. Classification table

| ID | Track | Status | Hardness | Novelty | Proof status | Construction status |
| --- | --- | --- | --- | --- | --- | --- |
| V27-DSR-C04 (record) | C04 discovery record | UNRESOLVED | UNKNOWN | UNASSESSED | No proof | Not instantiated |
| C04-A | Masked quadratic witness with public linear image | REJECTED | Not applicable (publicly/structurally collapses to known forms) | No novelty claim | No proof | Not instantiated |
| C04-B | Rank-constrained quadratic preimage | REJECTED | UNKNOWN / overlap-dominated | No novelty claim | No proof | Not instantiated |
| C04-C | Syndrome-weighted quadratic consistency | UNRESOLVED | UNKNOWN | UNASSESSED | No proof | Not instantiated |

## 9. B3.2 decision

- **No C04 candidate is selected.** No candidate is added to `crates/vector27-problems` or the
  candidate manifest/registry.
- B3.3 should not begin without a separate instruction. If B3.3 is later authorized, it must start
  by closing the remaining B3.1 gaps relevant to any surviving track (code-based ISD ledger,
  noncommutative cryptanalysis, tensor-isomorphism/MCE primary sources, average-case complexity
  scope, multivariate signature cryptanalysis beyond UOV/Kipnis-Shamir baseline) before any
  novelty claim.

## 10. Evidence / artifacts

- This record: `docs/research/V27-DSR-C04.md`
- Prior-art screen: `docs/research/C04_PRIOR_ART_REVIEW.md`
- Baseline prior art: `docs/PRIOR_ART.md`
- Candidate records unchanged: `docs/research/V27-DSR-C01-dual-frame-negative-control.md`,
  `docs/research/V27-DSR-C02-local-quadratic-inverse.md`,
  `docs/research/V27-DSR-C03-low-rank-dual-factorization.md`
- No code/registry/manifest changes were required for this B3.2 record.

## 11. Limitations

- This is a bounded desk analysis plus primary-source metadata verification via Crossref/publisher
  DOI records; no full-text cryptanalysis proofs were completed.
- No experiments were run because no new candidate implementation or measurable hypothesis was
  justified; existing workspace checks are run separately for milestone hygiene.
- The remaining unverified leads mean overlap may exist even where not identified here.
