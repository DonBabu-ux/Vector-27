# Cryptographic Assumptions

**Status:** No cryptographic hardness assumption is adopted for VECTOR-27 in Batch 0–2.  
**Label:** `RESEARCH ONLY`

## 1. Bottom line

- VECTOR-27 currently has **no approved hardness assumption**.
- No candidate problem (`V27-DSR-C01`, `C02`, `C03`) has a reduction, a proved relation to a
  standard assumption, or a concrete security estimate.
- `C01` is `DISPROVEN` as a hardness hypothesis for its full-rank square family.
- `C02` is `PROPOSED` and `C03` is `UNKNOWN`; neither survives as a construction foundation.
- The experimental KEM and signature namespaces are gated and must refuse construction.

Consequently, any statement of the form "VECTOR-27 is secure under assumption X" would be
unsupported in this batch.

## 2. What would count as a cryptographic assumption

A usable assumption for a KEM or signature must specify:

1. a concrete family of instances indexed by a security parameter;
2. an exact sampling distribution (and whether average-case or worst-case hardness is needed);
3. a search or decision problem with a falsifiable success event;
4. a concrete adversary model, including classical and quantum resources;
5. a reduction from a precisely defined cryptographic game to that problem, with the reduction
   loss and all caveats;
6. an analysis of known attacks and public leakage at the proposed parameters.

None of these is complete for any VECTOR-27 candidate. The hardness-experiment records in
`vector27-problems` are templates that make the missing fields explicit.

## 3. Candidate problem status as assumptions

| Candidate | Would-be assumption | Current classification | Reason |
| --- | --- | --- | --- |
| `V27-DSR-C01` | Publicly intractable recovery of `X` from `A X B = C` | `DISPROVEN` | `X = A^{-1} C B^{-1}` is computable by Gaussian elimination for the generated full-rank square family. |
| `V27-DSR-C02` | Hardness of finding `z` with `F(z) = U + delta` for a public quadratic map near a hidden root | `PROPOSED` | Overlaps MQ solving; no reduction, parameter scaling, or attack lower bound exists. Hidden-root leakage and structural recovery are unresolved. |
| `V27-DSR-C03` | Hardness of finding factors `U, V` with `A = U V^T` | `UNKNOWN` | Overlaps known matrix factorization / MinRank; public rank and alternative witnesses undermine the current formulation. |

## 4. Related assumptions in the literature

These are `ESTABLISHED` research assumptions or standard security bases in the cited literature.
"Established" here means they are studied and standardized as assumptions, not that they are
unconditionally proved. They are **not** adopted as VECTOR-27 assumptions.

| Area | Assumption / problem | Evidence and status | Relevance to VECTOR-27 |
| --- | --- | --- | --- |
| Lattices | Module-LWE, Module-SIS and related module-lattice problems | FIPS 203, FIPS 204; active cryptanalysis literature | Baseline comparison only. C02/C03 have no proved reduction to these. |
| Codes | Decoding hardness for binary Goppa codes and structured quasi-cyclic codes | Classic McEliece and HQC specifications | Baseline comparison only; no VECTOR-27 coding relation. |
| Multivariate | Multivariate quadratic (MQ) solving and structured variants | Courtois et al. (XL), Faugère (F4/F5), UOV literature; MQ is NP-hard in the worst case over finite fields | C02 is a restricted quadratic system; a relation to MQ would still not establish average-case hardness or a secure construction. |
| Linear algebra rank problems | MinRank / matrix-rank completion problems | Buss, Frandsen, and Shallit (1999) | C03 overlaps this territory; no distinct hardness claim survives. |
| Hash functions | Preimage, second-preimage, collision resistance of specified hashes | FIPS 205, SP 800-208 | Hash-based baselines only. SHA-256 in this workspace is used for artifact digests, not as a signature assumption. |
| Generic search | Idealized unstructured search | Grover (1996) | Used only to show square-root query-order scaling in the ideal oracle model; not a practical attack estimate. |

## 5. Public leakage obligations for C02

Because C02 is the only candidate not already disproven, its assumption analysis must address at
least:

- `U = F(x0)` is a public image of the hidden root; the public map plus `U` may constrain `x0`.
- The public Jacobian `J_F(y)` is computable at any chosen `y`; in particular, structural
  information at `y = x0` may be inferred directly if `x0` can be recovered or approximated.
- The hidden witness is only required by the secret-assisted Newton path; the public relation
  accepts any preimage of `U + delta`, so distribution matching between the generator's witness
  and an arbitrary preimage must be analysed.
- For small `n`, quadratic systems can be attacked by direct algebra, linearization, and Gröbner
  methods; the parameter family must make these infeasible while preserving correctness.
- Over the finite field `F_q`, Newton iteration is not globally convergent, and even the
  secret-assisted operation may fail for a given perturbation. An asymptotic advantage must be
  stated with a success probability and failure model.

## 6. Proof obligations before any construction

Before an assumption can be used for a construction, the project requires:

1. a precise statement of the assumption and its instance distribution;
2. a documented hardness experiment and attack analysis (classical and quantum);
3. a proof or reduction from the target cryptographic game, or an explicit decision to remain a
   research conjecture with no construction claim;
4. a concrete parameter family with analysis of leakage and known attacks;
5. a side-channel and constant-time review for any secret-dependent operation;
6. canonical encodings and domain separation;
7. an independent review recorded in `docs/reports/CANDIDATE_APPROVAL.md`.

The current Batch 0–2 audit records all of these as open.
