# `V27-DSR-B3.5` — Candidate Elimination and Hardness Assessment

**Status:** `RESEARCH ONLY` — adversarial elimination of `V27-MF01`, `V27-MF02`, `V27-MF03`.
**Label:** `RESEARCH ONLY`  
**Milestone:** `B3.5` (candidate cryptanalysis and hardness assessment; stop before `B3.6`)  
**Checkpoint:** `41b6cdcf04856cabae65366cd516538c63c97320` (`research: add B3.4 mathematical foundation exploration`)  
**Branch:** `research/batch-3` (independent repository, `origin` = `git@github.com:DonBabu-ux/Vector-27.git`)  
**Companion script:** `docs/research/b35_adversarial_checks.py` (deterministic, stdlib-only; reproduces B3.4 `E1`–`E3` by import without overwriting `b34_small_scale_checks.py`)

## 0. Non-claim boundary (mandatory)

- This is a research note. It **does not** claim a mathematical discovery, proof of hardness,
  security property, post-quantum security, superiority over ML-KEM/HQC or any other standard,
  production readiness, benchmark-backed advantage, or deployable cryptographic primitive.
- **No candidate is promoted, selected, or instantiated.** `V27-MF01`, `V27-MF02`, and
  `V27-MF03` are all **REJECTED** as defensible VECTOR-27 computational-hardness foundations
  (§8, §13, §16). All three may be rejected; they are. No `V27-MF04` is generated: no
  genuinely distinct direction is justified by the evidence (§18).
- No KEM or signature scheme is constructed; `kem_status=not_instantiated` and
  `signature_status=not_instantiated` are preserved. No registry, manifest, attack-template,
  or requirement entry is changed. Rust sources are unchanged; no existing verification defect
  requiring a Rust change was found.
- Prior classifications are preserved unchanged: C01 `DISPROVEN`; C02 `PROPOSED`/UNRESOLVED
  (`UNKNOWN`); C03 `UNKNOWN`/UNRESOLVED; C04-A `REJECTED`; C04-B `REJECTED`; C04-C
  `UNRESOLVED`/NOT SELECTED. B3.2–B3.4 records are preserved untouched.
- Finite-field experiments are **algebraic checks at toy parameters**, not benchmarks. No
  small-instance timing, operation count, or sample statistic is converted into a security
  estimate or bit level. No complexity estimate is invented where evidence is absent.
- **B3.6 does not start.** This document is the terminal assessment of the B3.4 candidate set.

## 1. Verification, mandatory inspection, and baseline preservation

The B3.5 checkpoint was verified before any work:

| Item | Verified result |
|---|---|
| Repository | Independent `AETHERYX` repository; no parent superproject; `origin` = `git@github.com:DonBabu-ux/Vector-27.git` |
| Branch | `research/batch-3`, based on `origin/main` `05804e24648960394527e30d94df65bc8791f700`; linear history, no force-push |
| Checkpoint HEAD | `41b6cdcf04856cabae65366cd516538c63c97320`, local HEAD = `origin/research/batch-3`, clean tree |
| B3.4 commit | 3 files, 860 insertions (`V27-DSR-B3.4-MATHEMATICAL_FOUNDATION_EXPLORATION.md`, `b34_small_scale_checks.py`, `docs/PRIOR_ART.md`) |

Mandatory documents read in full before analysis:
`V27-DSR-B3.4-MATHEMATICAL_FOUNDATION_EXPLORATION.md`,
`V27-DSR-B3.3-PRIOR_ART_CLOSURE.md`, `V27-DSR-C04.md`, `docs/PRIOR_ART.md`,
`docs/research/b34_small_scale_checks.py`, `docs/research/C04_PRIOR_ART_REVIEW.md`,
`V27-DSR-C01-dual-frame-negative-control.md`, `V27-DSR-C02-local-quadratic-inverse.md`,
`V27-DSR-C03-low-rank-dual-factorization.md`, `crates/vector27-problems/src/registry.rs`,
`crates/vector27-verify/src/lib.rs`, `crates/vector27-attacks/src/templates.rs`.

Baseline workspace state: `candidate_count=3`, `baseline_count=22`, `attack_plan_count=12`,
`requirement_count=12`, KEM/SIG `not_instantiated`, 57 workspace tests passing.

## 2. Adversarial methodology and normalized computational model

**Priority order applied throughout:** Security → mathematical correctness → resistance to
structural attacks → originality → efficiency. Every candidate was treated as broken until an
adversary failed; failure of an adversary at toy scale was never treated as hardness evidence.

**Five distinctions kept separate for each candidate:**

1. *Valid mathematical problem:* well-posed instance/witness/verifier relation (all three pass).
2. *Computational difficulty:* worst-case complexity of the relation; for all three, no
   NP-hardness theorem is established in this workspace, and TI/ATFE and GI are not known
   NP-hard.
3. *Average-case hardness over a specified sampler:* for all three, either no compliant
   sampler exists (MF01, MF02, MF03-orc) or the accessible sampled regime has an explicit
   structural break (F1–F4 below); literature average-case results further erode MF01 and
   MF02.
4. *Post-quantum prospects:* **no quantum-resistance claim** for any candidate. Absence of a
   known Shor-style hidden-subgroup algorithm is not evidence of quantum hardness; Grover
   applies to exhaustive components and C5 reports quantum cubic variants of invariant
   algorithms.
5. *Primitive suitability:* requires a sampler, honest trapdoor/one-way operation, security
   reduction or well-studied hardness assumption, and verified decryption/signing failure
   behavior. **None of the three has any of these.**

**Normalized model for complexity statements:** unit-cost arithmetic over `F_q` (one field
addition/multiplication = 1; inversion = `O(log q)` bit operations), unit memory per field
element, sequential execution unless stated, and black-box oracle queries counted separately
from field operations for `P3-orc`. Asymptotic expressions below are algebraic operation
counts for *identified algorithms*, not runtime measurements and not security estimates.
Where an enumeration factor is exponential in a parameter (e.g. `|O_J(Q)| ≈ q^{r(r-1)/2}`),
this is stated explicitly; it is not presented as an attack at cryptographic scale.

**Evidence-tier labels used in the relationship diagram (§17):**
`PROVEN REDUCTION` (explicit constructive map with algebraic verification),
`TOY VERIFICATION` (finite-field check of a stated identity at fixed small parameters),
`CONJECTURE` (unproven hardness or sampler property), `INFORMAL SIMILARITY` (shared attack
surface or object class without a reduction). Literature anchors are labeled by verification
depth: **full-text** (C2, C7) vs **abstract/metadata only** (C4, C5, C6, D2, F1, F2), the
latter because ePrint PDFs were blocked by a Cloudflare challenge in this environment.

**Experiment record convention:** every experiment below and in the companion script records
hypothesis, model, parameters, procedure, expected vs actual result, seed(s), sample counts,
and limitations.

## 3. Reproduction of B3.4 checks

`docs/research/b35_adversarial_checks.py` imports `b34_small_scale_checks.py` unchanged and
calls `e1()`, `e2()`, `e3()`; `b34_small_scale_checks.py` was not modified. Exact output:

| Check | Hypothesis / question | Model, parameters, seed, samples | Procedure | Expected / actual | Limitations |
|---|---|---|---|---|---|
| E1 | Linear intertwiner space is 1D proportional to `S`, and algebra closure exposes reducible invariant blocks | Unit-cost `F_1009`, `n=3, t=4`, seed `270401`; reducible `n=4` | Build `B_i=S A_i S^{-1}`, solve linear intertwiner equations; iterate associative algebra closure | Expected dim 1 / dim `n^2`; **actual** closure dim `9=3^2` in 1 round, intertwiner dim 1 proportional to `S`; reducible closure dim `8=2^2+2^2` in 2 rounds, center dim 2 | Toy `n`; no difficulty inference |
| E2 | Nondegenerate-moment affine congruence reduces to orthogonal 3-TI; collinear case whitening fails | `F_101`, `n=2, m=7`, seed `270402`, 1 instance per case | Whiten `M2` to `diag(1,2)`, enumerate orthogonal group, check whitened third-moment tensor equality | Expected unique congruence solution; **actual** `nu=2, |O_J|=204`, 1 third-moment solution recovering `T(V')=True`; degenerate case `det M2=0` | Toy `n=2`; enumeration factor `O(q)` |
| E3 | Canonical contraction-rank distribution separates weak from random alternating trilinear forms and is GL-invariant | `F_101`, `n=7`, seed `270403`, 400 samples per form, 400 invariance samples | Compute `rank(iota_x phi)` for canonical block-sum form vs random form; verify `rank(iota_{Sx} phi) = rank(iota_x (phi o S))` | Expected separation and exact invariance; **actual** canonical rank always 4 (rank-6 fraction `0.000`), random rank-6 fraction `0.985`, invariance `True` on 400/400 | Toy `n, q`; distributional check only |

**Reproduction note (implementation defect in B3.4 helper, not a verifier defect):** B3.4's
`ortho_group_2d(J,p)` enumerates 204 candidates for `J=2` but only 104 of them satisfy
`A diag(2,1) A^T = diag(2,1)`; the remaining 100 satisfy a different sign convention. E2 still
returned the unique valid congruence solution because the true candidate was present and was
filtered by exact third-moment tensor equality. B3.5 uses a corrected generator restricted to
`A diag(J,1) A^T = diag(J,1)` with `|O_J|=204` over `F_101` (§10). B3.4's script is **not**
modified, preserving the exact reproduction.

## 4. MF01 campaign A — linear structure recovery

**Target:** `V27-MF01`, strong-key alternating trilinear form orbit inversion in `Λ^3 F_q^n`
under `GL_n(F_q)`, `(g·phi)(x,y,z)=phi(gx,gy,gz)`, contraction `iota_x phi` skew-symmetric.

**F1a — submaximal Pfaffian covariant (`n=5`, `q=101`, seed `3501`, 200 samples).**
Define the signed submaximal Pfaffian vector
`pf_s(phi,x)_i = (-1)^i Pf((iota_x phi)_{\hat i})` (delete row/column `i`, `n` odd). From the
classical adjugate identity `adj(A) = pf_s(A) pf_s(A)^T` for skew-symmetric `A`, one obtains
the exact covariance
`pf_s(g·phi, x) = det(g) g^{-1} pf_s(phi, g x)` for all `g ∈ GL_n(F_q)`, `x ∈ F_q^n`.
*Model:* unit-cost `F_q` arithmetic; *procedure:* sample random `phi`, random `g`, compute
`phi' = g·phi`, compare `pf_s(phi',x)` against `det(g) g^{-1} pf_s(phi,gx)` on 200 random `x`,
recording componentwise ratios whenever the right-hand side is nonzero.
*Expected/actual:* ratio vector `(1,1,1,1,1)` on all nonzero samples; **actual** exact on
186 nonzero samples, 14 zero-vector samples also matched; ratio set `{(1,1,1,1,1)}`.
*Limitations:* verified at `n=5, q=101`; the identity is invariant theory (classical, not a
new mathematical result) and does not by itself solve ATFE at large `n`.

**F1b — rank-locus identity (`n=5`, `q=101`, seed `3511`, 400 samples).**
*Hypothesis:* `pf_s(phi,x)=0` iff `rank(iota_x phi) <= n-3` for odd `n`.
*Expected/actual:* **400/400** agreement; rank histogram `{2: 3, 4: 397}`.
*Limitations:* toy parameters; the zero set of `pf_s` is a polynomial-time computable
canonical algebraic invariant of the orbit (degree `(n-1)/2` in `x`), giving a direct
linear/algebraic handle on the low-rank contraction locus that C5/A6 attack.

**F1c — `n=3` total collapse (`q=101`, seeds `3502..3511`, 10 instances).**
`Λ^3 F_q^3` is 1-dimensional, so an orbit is determined by one scalar `phi_{012}`;
`h = diag(phi_{012}/phi0_{012}, 1, 1)` solves orbit inversion in `O(n^3)` field operations.
*Expected/actual:* **10/10** recovered by exact coefficient equality. *Limitations:* dimension
3 only; excludes any cryptographic parameter.

**E3 weak-key filter (reproduced, §3):** `rank(iota_x phi)` is exactly GL-equivariant because
`iota_x (g·phi)` is congruent to `iota_{gx} phi`; therefore *any* sampler whose key has a
detectable contraction-rank distribution is distinguishable in polynomial time. The B3.4
canonical block-sum form is separated from random forms with rank-6 fraction `0.000` vs
`0.985` at `n=7, q=101`. F1a/b add a second explicit covariant exposing the low-rank locus.

**Campaign A verdict:** MF01's sampled distribution has no demonstrated defense against
polynomial-time linear/covariant structure detection; the strong-key sampler requirement
(B3.4 §4.1) is unmet, and C5/A6 provide further low-rank/corank-1 geometric attacks
(abstract/metadata only). No linear-algebraic hardness foundation survives.

## 5. MF01 campaign B — algebraic decomposition

*Attack surface:* degree-3 syzygies and algebraic decomposition of trilinear forms. C4
(ePrint `2024/364`, abstract/metadata only) reports invariant/algebraic attacks lowering ALTEQ
security by **>20 bits at NIST level I**; C6 (ePrint `2025/708`, abstract/metadata only)
reports strong-key and hyperdeterminant analyses; C5 (ePrint `2024/368`, abstract/metadata
only) reports corank-1/rank-locus invariants. C2 (full-text, Thm 1.2) establishes ATFE is
TI-complete, so algebraic decomposition methods for TI transfer directly.

F1a/b show an additional polynomial-time algebraic object attached to every odd-`n` form:
the covariant `pf_s(phi, ·)` and its vanishing ideal, which is preserved equivariantly under
the orbit. Any structured key whose `pf_s` map has lower rank, reducible fibers, or an
unusual zero-set size is algebraically decomposable without solving TI. No algebraic
decomposition theorem for *generic* ATFE is claimed here; instead, the burden is on the
strong-key sampler to exclude all such covariant structure, and no such sampler exists.

**Campaign B verdict:** no defensible algebraic decomposition hardness; generic TI algorithms
(C2 Thm 1.1 `q^{O(n)}` on all but `1/q^{Ω(n)}` fraction, full-text) dominate, and the
required strong-key distribution is undefined.

## 6. MF01 campaign C — isomorphism/equivalence and prior-art collapse

*Proven equivalence:* C2 Thm 1.2 (Grochow–Qiao–Tang 2022, full-text, DOI
`10.46298/jgcc.2022.14.1.9431`): ATFE is polynomial-time equivalent to symmetric trilinear
form equivalence and TI-complete. B3.4 additionally records R1: nondegenerate-moment affine
congruence reduces to orthogonal 3-TI (§12), so MF01's ambient problem contains that regime.
*Average-case landscape (C7, Li–Li–Qiao–Tao–Wang, arXiv `2604.00591v2`, full-text):*
poly(`n, log q`) randomized algorithms on `1/Θ(q)` fraction for algebra isomorphism and
matrix-code conjugacy, on `1/poly(q)` fraction for 4-TI, and on `1-1/poly(n)` fraction for
orthogonal 3-TI; C7 §1.3 states `1/Θ(q)`-fraction polynomial-time cases for `U⊗V⊗W` and
`U∧U∧U` remain **open**. That open case is the sole residual research question in this
territory, and it is a *question about an established problem*, not a VECTOR-27 foundation.

**Campaign C verdict:** MF01 is established prior art (ATFE/TI/MCE/ALTEQ). Novelty = none;
average-case hardness on a specified samplable distribution = unestablished.

## 7. MF01 campaign D — quantum

No hidden-subgroup/period structure supporting a Shor-style quantum attack or a quantum
hardness theorem was identified in this workspace. Generic Grover search applies to exhaustive
components (`O(q^{n/2})` queries for a single orbit witness in a space of `≈ q^{n^2}` maps,
i.e. only a quadratic factor over brute force), and C5 (abstract/metadata only) reports
*cubic* quantum-time variants of invariant algorithms for TI. Because the classical
structural attacks of §4–§6 already break the accessible regimes, quantum analysis cannot
rescue MF01. **No post-quantum security claim is made.**

## 8. MF01 classification and rejection evidence

**Classification: `REJECTED`** (valid mathematical problem; not average-case hard on any
specified compliant sampler; established prior art; no primitive suitability).

| Criterion | Evidence |
|---|---|
| Valid problem | Exact orbit/search/decision relation in `Λ^3 F_q^n`; verifier by coefficient equality |
| Computational difficulty | Worst-case TI/ATFE NP-hardness not established; C2 Thm 1.2 TI-completeness |
| Structural attacks | F1a/b covariant + rank locus (proven identity, toy-verified); F1c `n=3` collapse; E3 rank distinguisher; C4/C5/C6 (abstract/metadata) |
| Average-case | C2 Thm 1.1 `q^{O(n)}` for all but `1/q^{Ω(n)}`; C7 large polynomial-time fractions; strong-key sampler nonexistent |
| Originality | **None** — ATFE/TI/MCE/ALTEQ prior art (C2 full-text; C4–C6 abstract/metadata) |
| Quantum | No resistance claim; C5 quantum invariant variants |
| Primitive suitability | No sampler, no trapdoor/one-way operation, no reduction, no KEM/SIG |

## 9. MF02 campaign A — distributional attacks

**Target:** `V27-MF02`, affine congruence of finite point sets / zero-dimensional varieties in
the degenerate-moment regime `rank M2(V) = r < n`, `p ∤ m = |V|`.

**Canonical invariant leakage (F3a/b, `n=3, r=2, q=101, m=7`, seed `3531`).**
For centered second moment `M2(V)`, whiten to the canonical diagonal
`J_V = diag(1,...,1, ν,...,ν, 0,...,0)` with `ν` a nonsquare and `s = n-r` zeros; the number
of `1`s and `ν`s is uniquely determined by `rank M2` and the discriminant class of its
nondegenerate quotient (Sylvester's law over `F_p`). Under `V' = T(V)+b`,
`M2(V') = T M2(V) T^T`, so `J_{V'} = J_V` and `rad(M2(V')) = T^{-T} rad(M2(V))`.
*Hypothesis/model/procedure:* verify canonical `J` invariance, radical equivariance, and
parabolic form of `C = W' T W^{-1}` from public `M2(V), M2(V')` only; compare `rank M2` of a
degenerate instance vs a generic 7-point set.
*Expected/actual:* `J=[2,1,0]` invariant; `rad(M2(Vp)) = T^{-T} rad(M2(V))` exact;
`C[2][:2]=[0,0]`; degenerate rank 2 vs generic rank 3 — a **zero-error `O(n^3)` structural
distinguisher** separating the degenerate regime from generic instances.
*Limitations:* toy `n=3, r=2`; the invariants generalize to all `r<n` by canonical forms of
symmetric bilinear forms over `F_p`.

**Campaign A verdict:** the degenerate-moment condition is not a hidden structural trap but a
publicly computable, AGL-invariant spectral signature leaking a canonical invariant flag.

## 10. MF02 campaign B — moment/invariant generalization beyond toy

**General parabolic reduction lemma (proven linear algebra).** For `rank M2 = r < n`, the
radical `R = rad(M2)` is canonical, and whitening produces coordinates in which every affine
congruence `C = W' T W^{-1}` lies in the parabolic subgroup preserving the flag
`{0} ⊂ R ⊂ F_q^n`, i.e. `C = [[A, B], [0, E]]` with `A ∈ O_{J_0}(F_q)` on the
`r`-dimensional nondegenerate quotient (`J_0` canonical), `E ∈ GL_s(F_q)` on the `s=n-r`
radical, and `B ∈ F_q^{r×s}`. Search complexity drops from `|GL_n| ≈ q^{n^2}` to
`|O_{J_0}| · |GL_s| · q^{rs}`, with `|O_{J_0}| ≈ q^{r(r-1)/2}` for fixed `r` and
`|GL_s| ≈ q^{s^2}`. Third moments further constrain `A, E, B`: `Np[r..][r..][r..] = E·N[r..]`,
and when `N[rad,rad,rad]` is nondegenerate as an `s×s` bilinear family, `B` is *linearly
determined* by `A, E` in `O(n^3)`.

**F2 — exact recovery at `n=3, r=2, s=1, q=101, m=7`, seed `3521`** (generalized whitening
for singular `M2`, canonical `J=[2,1,0]`, corrected `|O_{diag(2,1)}|=204`).
*Hypothesis:* whiten symmetric `M2` of rank `r<n` to canonical `diag`, recover `(A,E,B)` from
public `V, V', M2, M3` alone and verify `T'(V)=V'`.
*Model/procedure:* extend `rad` to a complement with nonsingular Gram; diagonalize by
congruence; scale rows to `1/ν`; reduce `(ν,ν)` pairs to `(1,1)`; enumerate `A ∈ O_{diag(2,1)}`
(204 elements), `E ∈` cube roots of `Np[222]/N[222]` (1 root), solve `B` from
`Np[i22] = E^2(Σ_j A_{ij}N[j22] + B_i N[222])`, then verify the full third-moment tensor
equality and set equality `T'(V)=V'`.
*Expected/actual:* parabolic stabilizer size `204 · 100 · 101^2 = 208100400`, but only
**1 exact `(A,E,B)` third-moment solution**, `true B recovered=True`, `all map V onto V'=True`.
*Limitations:* `s=1, r=2` toy; enumeration of `O_{J_0}` is `O(q^{r(r-1)/2})`, polynomial in
`q` only for fixed `r`; if `N[rad,rad,rad]` degenerates, `B` is not uniquely determined by
moments alone (residual GI-like freedom, not hardness evidence).

**Campaign B verdict:** the claim that degenerate moments evade the R1 reduction is false:
they do not evade whitening, they *force* a canonical radical flag that strictly shrinks the
congruence group. This is a proven structural reduction verified at toy scale; it is not a
cryptographic attack at cryptographic dimensions, and none is claimed.

## 11. MF02 campaign C — statistical distinguishers and rank-drop projection

**F3c — rank-drop projection (`n=4`, affine span `r=2`, `q=101, m=6`, seed `3541`).**
*Hypothesis:* if `V` lies in an affine `r`-subspace (B3.4 §4.2 defect (a)), the adversary
recovers the span by RREF on point differences in `O(n^3)`, projects both `V` and `V'` to
`F_q^r`, and recurses in dimension `r`, where R1/E2 reduces to orthogonal 3-TI.
*Model/expected/actual:* span dimension `r=2` recovered from public points for both sets;
whitened projected canonical `J=[2,1]` matched; `rank M2_1 = 2`. *Limitations:* toy
parameters; recursion depth depends on the hidden affine rank, which is publicly detectable.

Additional distinguishers: `rank M2` and canonical `J` (F3a/b); affine-incidence color
refinement / Weisfeiler–Leman and practical GI canonization (standard GI attack surface);
Gröbner point extraction from `I(V)` (D1, full reference metadata verified in B3.4) and
singular-locus cryptanalysis if presented as a polynomial-map zero locus (D2, ePrint
`2024/219`, abstract/metadata only, reporting UOV/VOX security reductions).

**Campaign C verdict:** every accessible sampler regime has a polynomial-time distinguisher
or a reduced-dimension recursion; the nondegenerate recursion lands in orthogonal 3-TI,
which C7 Thm 1.4 breaks on `1-1/poly(n)` fraction (full-text).

## 12. MF02 campaign D — known-problem equivalence

**Proven reduction:** affine congruence of finite point sets `V, V' ⊂ F_q^n` reduces in
polynomial time to **colored graph isomorphism** by encoding points as vertices with
affine-incidence/colored relational structure (colors by second/third-moment invariants,
edges by affine collinearity or $k$-point affine dependencies). Any GI canonization algorithm
solves the decision/congruence problem; conversely the point-set problem is a *special case*
of colored GI, not known to be GI-complete or NP-hard. Since GI is not known NP-hard and has
a quasi-polynomial worst-case algorithm plus highly effective average-case solvers, GI
overlap is weak hardness evidence, not a foundation.

**Proven reduction (B3.4 R1, verified by E2):** nondegenerate-moment affine congruence →
orthogonal 3-TI → TI/ATFE by C2 Thm 1.2. Degenerate-moment congruence further reduces to
the parabolic/GI structure of §10. No new reduction from a standard hard problem *to* MF02
is established; all proven arrows point **out of** MF02 into better-studied problems.

## 13. MF02 classification and rejection evidence

**Classification: `REJECTED`** (valid problem; no average-case hardness on a compliant
sampler; direct GI/TI overlap; unresolved sampler and trapdoor defects).

| Criterion | Evidence |
|---|---|
| Valid problem | Exact finite-set/vanishing-ideal congruence relation |
| Computational difficulty | No NP-hardness theorem; reduces to colored GI and (nondegenerate) orthogonal 3-TI |
| Structural attacks | F3a/b canonical `J`, radical flag, zero-error distinguisher; F2 parabolic recovery; F3c rank-drop projection; D1/D2 surface |
| Average-case | C7 Thm 1.4 breaks orthogonal 3-TI on `1-1/poly(n)`; no sampler avoiding rank-drop without leaving `r<n`; no trapdoor operation |
| Originality | **None** — GI/variety isomorphism/singular-locus prior art |
| Quantum | No resistance claim |
| Primitive suitability | No honest operation, no trapdoor, no reduction |

## 14. MF03 campaign A — oracle leakage

**Target:** `V27-MF03`, hidden-grading sparse polynomial map inversion; `P3-orc` gives oracle
access to `F: F_q^n → F_q^m` with `q > d`, weighted degree `w·α ≤ d`, sparsity `s` monomials
per output, support size bound `t`.

**F4a — Prony/Berlekamp–Massey sparse interpolation (`q=101, n=3, d=3, s=3, m=3`, seed `3551`).**
*Hypothesis:* with `q>d`, polynomially bounded `s`, and superincreasing weights
`λ_i = (d+1)^i` satisfying `Σ d·λ_i < q-1`, the univariate pullback
`g_i(z) = F_i(β_1 z^{λ_1},...,β_n z^{λ_n})` is a sparse univariate polynomial with `≤ s`
distinct exponents `< q-1`; `2s` oracle queries per output plus Berlekamp–Massey and root
extraction recover the exact support and coefficients.
*Model/procedure:* normalize by `β^α`, run BM on `2s` evaluations at `α^j` (`α` primitive),
find reciprocal roots by scanning `F_q^*`, solve the `s×s` Vandermonde system.
*Expected/actual:* recovered all 9 monomials/coefficients exactly with **6 queries/output
(18 total)**, BM order `L=3`. *Limitations:* toy `n=3, s=3`; root extraction by field scan
is `O(q)` (replaceable by standard `poly(log q)` algorithms); requires `Σ d·λ_i < q-1`, i.e.
`q` large relative to `d^n` under mixed-radix weighting, satisfied when `q > d` and `n`
small or `λ` chosen via discrete-log collision-free encoding.

**F4b — no-sparsity dense grid interpolation (`q=101, n=3, d=3`).**
*Hypothesis:* over `q>d`, a polynomial of per-variable degree `≤ d` is uniquely determined by
its values on `{0,...,d}^n` (no sparsity assumption needed).
*Expected/actual:* exact recovery of `F_0` in `(d+1)^n = 64` oracle queries.
*Limitations:* exponential in `n`, polynomial in `q` for fixed `d`; decisive only at small `n`.

**Campaign A verdict:** oracle access to a low-degree sparse polynomial *is* coefficient
disclosure under standard sparse-interpolation assumptions (Ben-Or/Tiwari classical theory,
verified at toy scale). A support-hiding straight-line representation would have to prevent
evaluation-based interpolation, but public map evaluation is precisely the oracle. B3.4's
blocking generation defect is therefore not a minor engineering gap — it is intrinsic to
publishing `F` as an oracle.

## 15. MF03 campaign B/C/D — invariants, algebraic recovery, parameter attacks

**Campaign B (structural invariants + B3.4 contraction-rank universality reproduction):**
E3 was reproduced exactly (§3): contraction rank `rank(iota_x phi)` is GL-equivariant
(`rank(iota_{Sx} phi) = rank(iota_x (phi∘S))`), and canonical vs random contraction-rank
distributions separate at `n=7, q=101` (rank-6 fraction `0.000` vs `0.985`). This invariant
is an **MF01/ATFE** invariant, not an MF03 invariant; its inclusion here confirms the
cross-candidate tensor/algebraic surface and reproduces the B3.4 check required for B3.5.
MF03 itself has no comparable hidden-grading invariant: the grading is not observable in `F`,
but neither is it a usable secret (F4c).

**Campaign C (algebraic recovery):** B3.4 R2 already rejects `P3-pub`: public exponents give
linear inequalities `w·α ≤ d`, a feasible grading is computable in polynomial time, and the
resulting map is an ordinary sparse polynomial system exposed to XL/F4/F5/MQ (C02/C04-B
surface). F4a/b show `P3-orc` collapses to `P3-pub` by interpolation, completing the chain
`P3-orc → P3-pub → MQ`.
**F4d toy preimage (`q=31, n=2, d=3`, seed `3552`):** after interpolation, direct enumeration
found all 30 preimages of `t` including `x0=[30,13]`. *Limitations:* toy enumeration only;
not a security estimate at any larger `n, q`.

**Campaign D (parameter attacks, F4c, `q=101, n=3, d=3, W=3`, seed `3551`):**
*Hypothesis:* the secret grading `w` is not identifiable from the recovered supports.
*Expected/actual:* `w=(1,1,2)` is one of **2** feasible gradings in `{1,2,3}^3` satisfying all
support inequalities; at `d=2` every linear/quadratic monomial forces every weight to 1 (R2
collapse to MQ). *Limitations:* toy parameter count; non-uniqueness grows with `n, W`.

**Campaign D parameter leakage:** `q > d` enables interpolation; `s` polynomial enables
Prony in `O(s)` queries; `d=2` forces MQ; large `d` or `n` makes dense grid `(d+1)^n`
infeasible but also makes the grading constraint weak (many feasible gradings) and the sparse
system no longer a protected object. There is no parameter window with both a hard interpolation
problem and an informative hidden grading established here.

## 16. MF03 classification and rejection evidence

**Classification: `REJECTED`** (`P3-pub` already REJECTED by R2 in B3.4; `P3-orc` REJECTED by
interpolation collapse and intrinsic generation/representation defect).

| Criterion | Evidence |
|---|---|
| Valid problem | Well-posed preimage relation `F(x)=t`; `P3-orc` lacks a demonstrated efficient honest generator |
| Computational difficulty | Generic `O(q^n)` classical / `O(q^{n/2})` Grover search only; no lower bound; sparse low-degree structure reduces to interpolation + MQ |
| Structural attacks | F4a Prony `2s` queries/output; F4b grid `(d+1)^n`; F4c grading non-identifiability; F4d toy preimage; B3.4 R2 |
| Average-case | No sampler or distribution withstanding interpolation; no average-case hardness theorem |
| Originality | **None** — sparse interpolation (Ben-Or/Tiwari), MQ/XL/Gröbner, polynomial isomorphism prior art |
| Quantum | No resistance claim; Grover quadratic speedup on exhaustive component |
| Primitive suitability | No support-hiding representation, no trapdoor, no reduction |

## 17. Cross-candidate analysis and relationship diagram

Labels: `PROVEN` = proven reduction; `TOY` = finite-field verification of a stated identity;
`CONJ` = conjecture; `INFORMAL` = shared surface without reduction. Direction `A → B` means
an algorithm/solver for `B` yields one for `A` (or `A` is a special case of `B`).

```
                       ┌──────────────────────────────────────────┐
                       │  TI / ATFE (C2 Thm 1.2: TI-complete)    │
                       │  C2 Thm 1.1: q^{O(n)} on 1-1/q^{Ω(n)}   │
                       │  C7: poly(n,log q) on large fractions    │
                       └───────▲──────────────────────▲───────────┘
                               │ [PROVEN] R1          │ [PROVEN] C2 Thm 1.2
                               │ (E2 TOY verified)    │ (ATFE ≡ TI)
                       ┌───────┴──────────────┐       │
                       │ V27-MF02             │       │   ┌────────────────────────┐
                       │ degenerate-moment    │       └───┤ V27-MF01               │
                       │ variety congruence   │  [CONJ]   │ strong-key ATFE orbit   │
                       └───┬──────────┬───────┘  strong-  │ inversion               │
                           │          │          key       └───┬──────────────┬─────┘
         [PROVEN]          │          │ [PROVEN]   sampler     │              │
         AGL congruence    │          │ radical-  nonexistent  │ [TOY] F1a/b  │ [INFORMAL]
         ≤ colored GI      │          │ flag →    (§4–§6)      │ Pfaffian     │ shared MQ/
         (E3-style GI      │          │ parabolic │            │ covariant +  │ tensor/
         surface; GI not   │          │ stabilizer│            │ rank locus   │ algebraic
         known NP-hard)    │          │ (F2 TOY)  │            │ [PROVEN id.] │ surface
                           ▼          ▼           │            ▼              ▼
                 ┌────────────────────────┐       │   ┌──────────────┐   ┌─────────────┐
                 │ Colored GI / O_J(Q)    │◄──────┼───┤ Low-rank     │   │ MQ / XL /   │
                 │ + rank-drop recursion  │       │   │ contraction  │   │ Gröbner     │
                 │ (F3 TOY; C7 Thm 1.4    │       │   │ locus (C5/A6)│   │ (C02/C04-B) │
                 │  orthogonal 3-TI)      │       │   └──────────────┘   └──▲──────────┘
                 └────────────────────────┘       │                         │
                                                  │  [PROVEN] R2 (B3.4)     │ [PROVEN]
                                                  │  + [PROVEN] F4a/b       │ sparse
                                                  │  Ben-Or/Tiwari inverse  │ interpolation
                                                  │  (F4 TOY)               │ + MQ
                                          ┌───────┴─────────────────────────┴──────┐
                                          │ V27-MF03 (P3-orc)                      │
                                          │ hidden-grading sparse map inversion    │
                                          │ [CONJ] support-hiding oracle exists:    │
                                          │        NO (intrinsic to evaluation)     │
                                          └─────────────────────────────────────────┘
```

**Reduction status ledger:**

| Edge | Status | Basis |
|---|---|---|
| MF02 nondegenerate → orthogonal 3-TI → ATFE/TI | **PROVEN REDUCTION** (R1, C2 Thm 1.2); **TOY VERIFICATION** (E2) | B3.4 R1; C2 full-text |
| MF01 ↔ TI/ATFE/MCE/ALTEQ | **PROVEN EQUIVALENCE/OVERLAP** (C2 full-text); TOY checks (E3, F1) | C2 Thm 1.2; C4–C6 abstract/metadata |
| MF02 → colored GI | **PROVEN REDUCTION** (affine-incidence encoding); no reverse reduction claimed | elementary; GI not known NP-hard |
| MF02 degenerate rank `r<n` → parabolic stabilizer + radical flag | **PROVEN STRUCTURAL LEMMA**; **TOY VERIFICATION** (F2, F3) | canonical symmetric form over `F_p` |
| MF03 `P3-orc` → `P3-pub` | **PROVEN ALGORITHMIC COLLAPSE** under `q>d`, bounded `s`; **TOY VERIFICATION** (F4a/b) | Ben-Or/Tiwari sparse interpolation |
| MF03 `P3-pub` → MQ | **PROVEN REDUCTION** (R2, B3.4) | linear inequalities on `w·α ≤ d` |
| MF01 → MF02, MF01 → MF03, MF02 → MF03 | **INFORMAL SIMILARITY ONLY** (shared tensor/MQ/algebraic surface); no proven reduction in either direction | — |
| Strong-key sampler for MF01; GI-hard/congruence-hard degenerate sampler for MF02; support-hiding oracle for MF03 | **CONJECTURES / UNMET REQUIREMENTS** | B3.4 §4; F1–F4 |

**Cross-candidate conclusion:** the three candidates are not independent hardness bets. MF02's
nondegenerate regime is literally a subcase of MF01's ambient ATFE/TI family; all three share
the MQ/Gröbner and tensor-algebra attack surfaces; every proven arrow leads *out* of the
candidates into established, better-studied problems with large average-case polynomial-time
algorithm classes. No candidate supplies a reduction *from* a standard hard problem.

## 18. Adversarial complexity assessment, final disposition, and B3.6 boundary

**Complexity table (normalized unit-cost `F_q` model; algebraic operation counts, NOT security
estimates):**

| Identified algorithm / attack | Complexity expression | Dominant parameter | Classical/Quantum | Evidence |
|---|---|---|---|---|
| F1a/b Pfaffian covariant + rank-locus filter | `O(n^4)` field ops (naive Pfaffian expansion) | `n` | Classical | Proven identity, TOY (`n=5`, 200/400 samples) |
| F1c `n=3` orbit inversion | `O(n^3)` | `n=3` only | Classical | TOY (10/10) |
| E3 contraction-rank distinguisher | `O(n^3)` per sample | `n`, samples | Classical | TOY (`n=7`, 400 samples); exact GL-invariance |
| F3a/b canonical `J`, radical flag, rank distinguisher | `O(n^3)` | `n` | Classical | Proven linear algebra, TOY |
| F2 whitening + `(A,E,B)` recovery | `O(n^3) + O(|O_{J_0}| · (q-1) · q^{rs} · n^3)`; `|O_{J_0}| ≈ q^{r(r-1)/2}` | `q, r, s` | Classical | Proven lemma, TOY (`r=2, s=1`, 1 solution) |
| F3c rank-drop projection | `O(n^3)` + recursion in affine rank `r` | `n, r` | Classical | TOY (`n=4, r=2`) |
| F4a Prony/BM sparse interpolation | `2s+O(1)` oracle queries/output; `O(s^2)` field ops + root extraction `O(q)` naive / `poly(log q)` standard | `s, q` | Classical | Proven algorithm, TOY (`s=3`, exact) |
| F4b dense grid interpolation | `(d+1)^n` oracle queries; `O((d+1)^{3n})` naive linear solve | `n, d` | Classical | TOY (`4^3=64`) |
| Generic MF03 preimage search | `O(q^n)` classical; `O(q^{n/2})` Grover queries | `n, q` | Classical / Quantum lower-bound-free | Standard; no better lower bound established |
| C2 Thm 1.1 (generic polynomial isomorphism) | `q^{O(n)}` on all but `1/q^{Ω(n)}` fraction | `n, q` | Classical | FULL-TEXT |
| C7 average-case TI-class algorithms | `poly(n, log q)` on `1/Θ(q)`–`1-1/poly(n)` fractions depending on variant | fraction, variant | Classical | FULL-TEXT |

No entry above is a cryptanalytic complexity estimate at a cryptographic parameter set, and no
timing measurement was used to produce a security level. No quantum advantage beyond Grover
and the C5 abstract-reported cubic invariant variants is claimed.

**Final disposition:**

| ID | Classification | Decisive evidence |
|---|---|---|
| `V27-MF01` | **REJECTED** | Established ATFE/TI prior art (C2 full-text); no compliant strong-key sampler; F1 covariant/rank-locus + E3 weak-key distinguisher; C2/C7 average-case algorithms; C4–C6 reported concrete attacks |
| `V27-MF02` | **REJECTED** | Proven reduction to colored GI and (nondegenerate) orthogonal 3-TI (R1, C7); F2/F3 canonical radical flag + parabolic stabilizer + zero-error distinguisher + rank-drop projection; no sampler/trapdoor |
| `V27-MF03` | **REJECTED** | `P3-pub` rejected by R2; `P3-orc` collapses by F4 Prony/grid interpolation to `P3-pub`; grading not identifiable; no support-hiding representation compatible with oracle evaluation |
| `V27-MF04` | **NOT CREATED** | No genuinely distinct direction justified: all three failures are reductions into established problem families with explicit structural leaks, not fixable parameter choices within the same algebraic-object template |

**Evidence ledger (B3.5 additions):**

1. Checkpoint verified: independent repo, `research/batch-3`, HEAD `41b6cdcf...`, clean tree.
2. Mandatory prior records and Rust registry/verifier/templates inspected; no defect found.
3. B3.4 `E1`/`E2`/`E3` reproduced exactly; `b34_small_scale_checks.py` unchanged.
4. Documented B3.4 `ortho_group_2d` sign-convention defect (E2 solution unaffected).
5. F1a proved/verified signed submaximal Pfaffian covariance at `n=5, q=101` (200 samples).
6. F1b verified `pf_s(x)=0 ⇔ rank(iota_x phi) ≤ n-3` (400/400).
7. F1c verified `n=3` orbit inversion collapse (10/10).
8. F2 generalized whitening for singular `M2` and exact parabolic recovery (`|O_J|=204`, 1 solution).
9. F3a/b verified canonical `J` invariance, radical equivariance, and zero-error rank distinguisher.
10. F3c verified rank-drop projection and recursion in dimension `r`.
11. F4a verified Prony/BM recovery of hidden-grading sparse map in `2s` queries/output.
12. F4b verified dense grid interpolation without sparsity in `(d+1)^n` queries.
13. F4c verified grading non-identifiability (2 feasible gradings) and `d=2` R2 collapse.
14. F4d verified toy preimage recovery after interpolation.
15. Cross-candidate relationship diagram with proven/toy/conjecture/informal edge labels (§17).
16. Normalized adversarial complexity table with no timing-to-security extrapolation (§18).
17. Classification `REJECTED` for all three with criterion-by-criterion evidence (§8, §13, §16).
18. No `MF04`, no registry/manifest/Rust change, no KEM/SIG instantiation.
19. `docs/PRIOR_ART.md` §15 added; prior §§1–14 and C01–C04 classifications preserved.
20. Four required cargo checks executed and reported; **B3.6 not started**.

**Limitations:** toy finite-field checks only; ePrint full texts were unavailable (Cloudflare
challenge), so C4/C5/C6/D2/F1/F2 findings are abstract/metadata-verified only; no systematic
literature survey, no cryptographic parameter selection, no attack implementation at scale,
no proof of worst-case NP-hardness or of quantum hardness for any candidate. Absence of an
identified attack on generic ATFE at large `n` is **not** evidence of security.
