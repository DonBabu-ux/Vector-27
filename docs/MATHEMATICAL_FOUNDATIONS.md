# Mathematical Foundations

**Status:** Standard mathematics and implemented laboratory primitives; no candidate hardness
claim is established by this document.  
**Label:** `RESEARCH ONLY`

This document records the mathematics actually used in `vector27-math` and the candidate
relations. Statements about code are implementation descriptions backed by tests, not formal
verification.

## 1. Prime field `Fp61`

- Modulus: `p = 2^61 - 1 = 2305843009213693951`.
- Status of primality: `ESTABLISHED`; `p` is the Mersenne prime `M61`.
- Canonical representation: integers in `[0, p - 1]` stored in `u64`.
- Construction rejects non-canonical inputs (`Fp61::new(value)` returns `None` for `value >= p`).

### Operations

- Addition: `a + b`, reduced modulo `p`. Since `a, b < 2^61`, `a + b < 2^62`, so `u64` does not
  overflow.
- Subtraction: `a - b` modulo `p`.
- Negation: `-0 = 0`, otherwise `p - a`.
- Multiplication: computed in `u128` and reduced modulo `p`. Since `p < 2^61`, the product is less
  than `2^122`, which fits in `u128`.
- Inversion: `a^{-1} = a^{p-2}` for nonzero `a`, computed by square-and-multiply (Fermat's little
  theorem), in `O(log p)` multiplications.
- `from_u64(value)` reduces `value` modulo `p` and is used to embed formal integer coefficients
  such as polynomial derivative indices.

Tests: field unit tests, associativity/distributivity/inverse property tests in
`crates/vector27-math/tests/properties.rs`.

## 2. Arbitrary-modulus integer arithmetic

`Modular` provides residue arithmetic modulo an arbitrary `u64` modulus `m >= 2`. Addition and
multiplication reduce through `u128`; subtraction normalizes operands first. Inversion uses the
extended Euclidean algorithm and returns `NonInvertible` when `gcd(value, m) != 1` (including zero
for `m >= 2`). It is a reference utility, not a claim about prime moduli in general.

## 3. Dense univariate polynomials

`Polynomial<F>` stores coefficients from lowest to highest degree, normalizing trailing zeros so
that the zero polynomial has degree `None`.

- Addition/subtraction: `O(max(n, m))`.
- Multiplication: `O(nm)` time and `O(n + m)` output coefficients.
- Evaluation: Horner's method in `O(degree)`.
- Formal derivative: coefficient `i` is multiplied by `F::from_u64(i)`.
- Division with remainder: returns `None` when the divisor is zero; otherwise computes factor,
  subtracts, and normalizes repeatedly. The documented implementation is `O(nm)` for dividend
  degree `n` and divisor degree `m`.
- `monic()` scales by the inverse leading coefficient when one exists.

Property tests check that `(p + q)(x) = p(x) + q(x)`, `(p q)(x) = p(x) q(x)`, and that
`quotient * divisor + remainder = dividend` whenever division is defined.

## 4. Vectors, matrices, and linear algebra

`Matrix<F>` stores row-major entries with explicit `rows` and `columns`.

- Matrix multiplication: `O(m k n)` for `m x k` times `k x n`.
- Matrix-vector multiplication: `O(m n)`.
- Row reduction: Gauss-Jordan elimination producing reduced row-echelon form, pivot columns, and
  rank. The implementation is `O(r c min(r, c))` field operations; field inversions cost
  `O(log p)` multiplications in `Fp61`.
- Rank: number of pivots.
- Kernel (right nullspace): one basis vector per free column, computed from the reduced
  row-echelon form. If `A v = 0`, each returned basis vector satisfies the relation by
  construction.
- Column space: the original matrix columns at pivot positions.
- `solve_vector`: solves `A x = b`, setting free variables to zero. Inconsistent systems are
  detected by scanning reduced rows for `[0 ... 0 | nonzero]`; an inconsistent system returns
  `None` and does not treat the augmented column as a coefficient pivot.
- `inverse`: solves one unit-vector system per column and assembles the inverse. It returns
  `None` for non-square or singular matrices.

Property tests check kernel annihilation and two-sided inverse round trips; unit tests cover
singular, inconsistent, and underdetermined systems.

## 5. Linear transformations

`LinearTransformation` wraps a matrix, applies it to vectors, composes transformations by matrix
multiplication, and exposes rank. Composition order is `self ∘ other`, i.e. the matrix product
`self.matrix * other.matrix`.

## 6. Sparse multivariate polynomials and quadratic forms

`MultivariatePolynomial` stores a constant plus sparse monomials, each with a coefficient and
non-negative `u32` exponents. Evaluation multiplies each variable by itself according to its
exponent and sums the terms. A point shorter than the number of variables is rejected.

`QuadraticForm` represents `x^T A x` for a square matrix `A` over a field:

- Evaluation: `x^T A x = sum_{i,j} A_{i,j} x_i x_j`.
- Gradient: `((A + A^T) x)_i`.
- Hessian: `A + A^T`.

The implementation now rejects non-square matrices in `evaluate`, `gradient`, and `hessian`.
Unit and property tests check `x^T A x` against the explicit double sum and check gradient and
Hessian values.

## 7. Candidate C01: dual-frame equation

Let `A` and `B` be invertible `n x n` matrices over `Fp61`, and let `C` be public.

**Claim (status `PROVEN`, elementary algebra).** For the full-rank square family, every instance
has the unique public witness `X = A^{-1} C B^{-1}`, and it can be computed in `O(n^3)` field
operations.

**Derivation.** Substitution gives

`A X B = A (A^{-1} C B^{-1}) B = C`.

Uniqueness follows from invertibility of `A` and `B`: if `A X B = A Y B`, left-multiplying by
`A^{-1}` and right-multiplying by `B^{-1}` yields `X = Y`.

`DualFrameEquation::public_solver` computes `X` by inverting `A` and `B` and multiplying. The
unit test `public_solver_recovers_generated_witness` reproduces the generator's witness.

**Consequence.** C01 is `DISPROVEN` as a hardness candidate for this family. It remains in the
registry as a negative control.

## 8. Candidate C02: quadratic map and local inversion

Let `q = 2^61 - 1` and `n >= 1`. Public data is a quadratic map `F: F_q^n -> F_q^n` with
coordinate functions

`F_i(x) = c_i + sum_j L_{i,j} x_j + sum_{a,b} (Q_i)_{a,b} x_a x_b`,

where `L` is an `n x n` matrix, each `Q_i` is an `n x n` matrix (one per output coordinate), and
`c` is a constant vector. The public target is `U = F(x0)` for a hidden root `x0` with nonsingular
Jacobian, and the public perturbation is `delta`. The relation is

`F(z) = U + delta`.

### Jacobian

Differentiating coordinate `i` with respect to `x_j` gives

`J_{i,j}(x) = L_{i,j} + sum_k ((Q_i)_{j,k} + (Q_i)_{k,j}) x_k`.

This formula is implemented in `QuadraticMap::jacobian`. A unit test checks a hand-computed map
and another test checks the second-order Taylor identity

`F(x + h) = F(x) + J(x) h + Q(h)`,

where `Q` is the homogeneous quadratic part.

### Secret-assisted Newton step

Starting at `x = x0`, for target `T = U + delta`, iterate

`x <- x - J(x)^{-1} (T - F(x))`.

The implementation evaluates the residual, stops when it is zero, solves the linear system for
the step, and errors if the Jacobian is singular or the iteration limit is reached. Over a finite
field (and for general nonlinear maps) convergence is not guaranteed by real Newton theory; the
implementation therefore treats convergence as an empirical, checked condition. The zero-delta
base case returns `x0` immediately. Nonzero perturbations may fail or cycle and are recorded as
such.

### Degree-two linearization (base attack only)

Introduce variables for `x_i^2` and for `x_i x_j` with `i < j`. The map equations become `n`
linear equations in `n + n + n(n-1)/2` monomial variables. The implementation moves the constant
term to the right-hand side, solves for one particular solution with free variables set to zero,
extracts the `x_i` coordinates, and directly checks `F(x) = U + delta`. It adds no higher-degree
relations and does not claim to be full XL. Failure is a valid reproducible outcome.

### Status

The relation is `PROPOSED`; its hardness is `UNKNOWN`. The map is a restricted, shifted
multivariate quadratic system in the sense relevant to MQ solving. No reduction, parameter family,
or attack-complexity theorem has been established.

## 9. Candidate C03: low-rank dual factorization

Public data is a matrix `A` over `Fp61` with a public rank parameter `k`. A witness is a pair
`(U, V)` with `U` of shape `m x k`, `V` of shape `n x k`, and `A = U V^T`.

**Established linear algebra.** If `rank(A) = k`, Gaussian elimination yields a rank factorization
`A = U V^T` in polynomial time; over any field, column/row space bases provide such factors. The
laboratory generator samples `U` and `V` and sets `A = U V^T`, so a generator witness always
exists. Public rank is visible from `A` by elimination.

**Status.** `UNKNOWN`. The relation overlaps standard matrix factorization and MinRank-style
problems. Because the verifier accepts any valid factors and the rank is public, the current
instance family does not isolate a hidden-witness distribution. No hardness claim is made.

## 10. Randomness, digests, and statistics

- `LabRng` wraps ChaCha20 with a 32-byte seed. `next_field` uses rejection sampling over
  `[0, p)` via `rand::Rng::gen_range` to avoid modulo bias. It is deterministic and research-only.
- `generate_os_seed` uses `rand_core::OsRng` and returns a 32-byte seed that must be recorded.
- `Sha256Digest::of_parts` applies SHA-256 to a fixed domain prefix, domain length, domain bytes,
  and length-prefixed parts. It is used for artifact payload digests, not as a cryptographic
  construction.
- `StatisticalSummary` computes count, mean, unbiased sample variance, minimum, and maximum, and
  rejects empty or non-finite observations.

## 11. Complexity summary

| Operation | Time | Memory |
| --- | --- | --- |
| `Fp61` add/sub/mul | `O(1)` | `O(1)` |
| `Fp61` inverse | `O(log p)` mul | `O(1)` |
| Polynomial add/sub | `O(max(n,m))` | `O(max(n,m))` |
| Polynomial multiply | `O(nm)` | `O(n+m)` |
| Matrix multiply (`m x k`, `k x n`) | `O(mkn)` | `O(mn)` |
| Row reduction (`r x c`) | `O(r c min(r,c))` field ops | `O(rc)` |
| C01 public solver (`n x n`) | `O(n^3)` field ops | `O(n^2)` |
| Quadratic map evaluation | `O(n^3)` field ops | `O(n)` output |
| Quadratic map Jacobian | `O(n^3)` field ops | `O(n^2)` |
| Newton iteration | `O(iterations * n^3)` field ops | `O(n^2)` |
| Base linearization | `O(n * n^2)` equation build + solve cost | `O(n^3)` coefficients |

These are laboratory operation counts. No benchmark claim is made here; see
`docs/EXPERIMENT_PROTOCOL.md`.

## 12. What is not proved

- No candidate hardness statement is proved.
- No reduction between a candidate and MQ, MinRank, or any standard assumption is proved.
- No concrete security level or parameter mapping exists.
- The laboratory algorithms are tested on small instances, not formally verified.
- The finite-field Newton operation is not proved to converge for any nonzero perturbation
  distribution.
