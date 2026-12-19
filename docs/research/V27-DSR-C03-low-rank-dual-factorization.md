# `V27-DSR-C03` — Low-Rank Dual Factorization

**Status:** `UNKNOWN`, unresolved. Overlaps known matrix factorization and MinRank territory.  
**Label:** `RESEARCH ONLY`  
**Candidate identifier:** `V27-DSR-C03`

## 1. Relation

Over `GF(2^61 - 1)`, a public matrix `A` of shape `m x n` and public rank parameter `k` admit
factors `U` (`m x k`) and `V` (`n x k`) with

`A = U V^T`.

The verifier checks the relation directly. The witness is the factor pair `(U, V)`.

## 2. Public instance distribution (laboratory)

1. sample `U` uniformly as an `m x k` matrix;
2. sample `V` uniformly as an `n x k` matrix;
3. set `A = U V^T`.

The current distribution is a product of uniform factors. It is not a cryptographic distribution,
and the rank `k` is public in the hardness experiment. No hidden-rank variant is implemented.

## 3. Witness distribution and leakage

- The verifier accepts **any** factor pair `(U', V')` with `A = U' V'^T`; it does not require the
  generator's factors.
- `rank(A) <= k` is publicly computable by Gaussian elimination and typically equals `k` for the
  random factors.
- Standard rank-revealing factorization recovers some valid factors directly from `A`.
- There is no distinct hidden-witness distribution in the current formulation.

## 4. Legitimate operation

The generator can retain `U` and `V`, but no distinct secret-assisted operation with an
adversarial advantage has been defined. Verification is efficient matrix multiplication.

## 5. Known related problems and prior art

- Matrix factorization and low-rank matrix recovery (standard linear algebra).
- MinRank: find a low-rank linear combination/substitution; computationally studied by Buss,
  Frandsen, and Shallit (1999).
- Rank-revealing factorizations via Gaussian elimination.
- Eckart–Young low-rank approximation (continuous least-squares context; not a finite-field
  hardness claim).

**Claim status.** The relation is known matrix factorization. Any claim that `A = U V^T` is a
novel hardness relation is `DISPROVEN` by the existence of prior mathematics and polynomial-time
rank factorization for the public relation.

## 6. Potential reductions (identification, not hardness)

| From | To | Direction | Status | Limitation |
| --- | --- | --- | --- | --- |
| Matrix factorization | Low-rank dual witness recovery | Direct instance equivalence | `ESTABLISHED` | No distinct VECTOR-27 hardness claim survives this identification |
| MinRank-style algebraic attacks | Recovery of factors / hidden structure | Candidate attack direction | `UNKNOWN` | No candidate-specific reduction or implementation |

## 7. Attack approaches

| Attack | Status | Result / limitation |
| --- | --- | --- |
| Gaussian elimination / rank-revealing factorization | Implemented primitives in `vector27-math` | Recovers valid factors in polynomial time for the public relation |
| Rank analysis | Implemented | Public rank is observable; measured in smoke experiment |
| MinRank-style algebraic attacks | Analysis only | No implementation; applicability to a future hidden-rank variant unknown |
| Statistical distinguisher | Analysis only | No candidate-specific statistic or null model validated |
| Quantum attacks | Unspecified | No quantum-specific analysis performed |

## 8. Hardness experiment template (as currently defined)

- **Objective:** given `A` of rank `k`, output `U` and `V` with `k` columns such that
  `A = U V^T`.
- **Adversary receives:** public matrix `A`, public rank `k`.
- **Permitted queries:** finite-field arithmetic.
- **Success condition:** `A = U V^T`.
- **Instance distribution:** products of uniform rank-`k` factors (laboratory).
- **Case model:** mixed; no cryptographic dimension mapping exists.
- **Adversary model:** classical and quantum; classical Gaussian elimination already exists, and
  the question is whether a cryptographic formulation can avoid equivalent public recovery.
- **Advantage:** probability over the laboratory distribution; no mapping from a security
  parameter `lambda` to dimensions is claimed.

This template is **not** a hardness claim. The public relation is already solvable.

## 9. Unresolved questions

1. Can rank be hidden without introducing a stronger known assumption?
2. How can a witness be tied to a secret distribution rather than accepting any factor pair?
3. Does the candidate add anything beyond low-rank matrix recovery or MinRank?
4. Would a masked/hidden-rank variant be distinguishable from a public distribution?
5. Can a reduction to a standard assumption be constructed with a meaningful parameter family?

## 10. Evidence

- Implementation: `crates/vector27-problems/src/factorization.rs`
- Math primitives: `crates/vector27-math/src/matrix.rs`
- Tests: `generated_factorization_verifies`, matrix rank tests
- Experiment: `SMOKE-V27-DSR-C03-FACTORIZATION` (records observed rank and verification)
- Prior art: `docs/PRIOR_ART.md` §4

## 11. Decision

Keep C03 as `UNKNOWN`, documented as an overlap with known mathematics. It is not a hardness
candidate and must not be used in any construction. Any future hidden-rank variant must be
recorded as a new candidate with its own distribution, leakage analysis, and attack analysis.
