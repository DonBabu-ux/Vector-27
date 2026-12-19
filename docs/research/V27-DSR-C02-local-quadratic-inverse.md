# `V27-DSR-C02` — Local Quadratic Inverse Relation

**Status:** `PROPOSED`, unresolved. Hardness is `UNKNOWN`.  
**Label:** `RESEARCH ONLY`  
**Candidate identifier:** `V27-DSR-C02`

## 1. Relation

Let `q = 2^61 - 1`. A public quadratic map `F: F_q^n -> F_q^n` is given by

`F_i(x) = c_i + sum_j L_{i,j} x_j + sum_{a,b} (Q_i)_{a,b} x_a x_b`,

with one `n x n` matrix `Q_i` per output coordinate `i`. A hidden root `x0` is chosen such that
the Jacobian `J_F(x0)` is nonsingular. The public base target is `U = F(x0)`, and a public
perturbation `delta` defines the target `U + delta`.

The public relation is

`F(z) = U + delta`.

The witness is any `z` satisfying that relation. The secret key is the designated root `x0`,
used to start Newton iteration for the perturbed target.

## 2. Public instance distribution (laboratory)

For a stated dimension `n`:

1. sample `L`, all `Q_i`, and `c` uniformly over `F_q`;
2. sample `x0` uniformly, conditioned on `det J_F(x0) != 0`;
3. set `U = F(x0)`;
4. sample `delta` uniformly over `F_q^n` (the smoke experiment also uses explicit `0` and `e_0`).

The map is generated freely, so the candidate is a shifted/restricted multivariate quadratic
system. No cryptographic parameter family or scaling is defined.

## 3. Witness distribution

The verifier accepts **any** preimage of `U + delta`. The secret-assisted path uses the
designated root `x0`, but the public problem does not require the output preimage to be `x0`.
This mismatch must be analysed before any reduction.

## 4. Legitimate secret-assisted operation

Starting from `x = x0`, iterate the Newton step

`x <- x - J_F(x)^{-1} (F(x) - (U + delta))`

until the residual is zero or an iteration limit is reached. The implementation returns an error
if the Jacobian is singular or if the limit is reached. Zero perturbation returns `x0` on the
first iteration. For nonzero perturbations, convergence over a finite field is not guaranteed by
real Newton theory and is checked empirically. The operation is a toy experiment; no efficiency
or success-probability claim is established.

## 5. Public leakage

- `U = F(x0)` is public. Any structure connecting `U` to `x0` is available to the adversary.
- The public Jacobian `J_F(y)` can be evaluated at any chosen point. Its structure at `y = x0`
  is not hidden if `x0` can be recovered or if the map family makes it visible.
- The public relation accepts any preimage, not necessarily `x0`.
- For small `n`, direct algebraic attacks, degree-two linearization, and Gröbner methods apply.

## 6. Known related problems

- Multivariate quadratic (MQ) equation solving.
- Random polynomial-map inversion / preimage search.
- Shifted polynomial-system solving.
- Algebraic cryptanalysis of quadratic maps and Gröbner-basis methods.

The relation is `PROPOSED` as a candidate, not `PROVEN` to be as hard as MQ. A candidate-to-
candidate relation does not establish average-case hardness or a cryptographic reduction.

## 7. Potential reductions (all unresolved)

| From | To | Direction | Status | Limitation |
| --- | --- | --- | --- | --- |
| Random multivariate quadratic solving | Local quadratic-map inversion | Restricted shifted MQ instance | `PROPOSED` | No reduction written or proved; dimension, loss, and conditioning unresolved |

## 8. Attacks implemented or planned

| Attack | Status | Evidence / limitation |
| --- | --- | --- |
| Direct algebraic solving | Analysis only | No candidate-specific solver beyond small linearization |
| Degree-two linearization / base XL | Implemented (base only) | Moves constant to RHS, solves underdetermined linear system with free variables zero, verifies candidate; no higher-degree XL relations |
| Gröbner-basis computation | Analysis only | No implementation or experiment in Batch 0–2 |
| Bounded candidate-list preimage search | Implemented | Explicit bounded list only; not exhaustive search over `F_q^n` |
| Structural recovery at `U` | Analysis only | Public `U` and Jacobian leakage not analysed asymptotically |
| Classical brute force | Analysis only | Search space is `q^n`; not benchmarked |
| Ideal Grover search | Analysis only | Idealized `O(sqrt(|space|))` queries; oracle and fault-tolerant costs excluded |
| Quantum algebraic / decoding | Analysis only | No quantum algorithm selected or justified; no decoding problem defined |

## 9. Hardness experiment template

- **Objective:** given `F`, `U`, and `delta`, output `z` with `F(z) = U + delta`.
- **Adversary receives:** public map, base target `U = F(x0)`, public perturbation `delta`.
- **Permitted queries:** evaluation of `F` (and public arithmetic such as Jacobian evaluation).
- **Success condition:** `F(z) = U + delta`.
- **Instance distribution:** uniform coefficients, `x0` conditioned on nonsingular Jacobian,
  uniform `delta`.
- **Case model:** average case.
- **Adversary model:** classical and quantum, with resources left open.
- **Advantage:** probability of outputting a verified preimage over the instance distribution.

## 10. Current experimental observations

The smoke experiment `SMOKE-V27-DSR-C02-LOCAL-INVERSION` records:

- zero-delta Newton inversion succeeds (it returns `x0` immediately);
- unit perturbation inversion may or may not converge within the iteration limit; the outcome is
  retained honestly;
- base linearization may succeed or fail and is verified directly if it returns a candidate;
- a bounded candidate list containing `x0` succeeds, demonstrating only that the bounded helper
  works.

These are toy observations and **not** hardness evidence.

## 11. Unresolved mathematical questions

1. Does a secret root provide an asymptotic advantage, or only a constant-factor one?
2. What parameter family supports a worst-to-average-case argument?
3. Can `x0` be recovered or constrained efficiently from `(F, U)`?
4. Do public Jacobian invariants or coefficient symmetries break the relation?
5. Can classical linearization/Gröbner methods or quantum preimage/algebraic algorithms be bounded
   for any candidate parameter family?
6. Does a reduction to MQ (or another standard problem) exist with acceptable loss?
7. How can the verifier enforce a witness distribution compatible with the secret-assisted path?

## 12. Evidence

- Implementation: `crates/vector27-problems/src/local_inversion.rs`
- Attack: `crates/vector27-attacks/src/linearization.rs`
- Tests: evaluation/Jacobian hand test, Taylor identity test, serialization test, linearization
  offset test, dimension rejection test
- Experiment: `SMOKE-V27-DSR-C02-LOCAL-INVERSION`
- Prior art: `docs/PRIOR_ART.md` §3 and §6

## 13. Decision

Keep C02 as a `PROPOSED` research direction. Do not use it in a KEM or signature construction.
No security, hardness, or quantum-resistance claim is made.
