# V27-DSR-B3.4 — Mathematical Foundation Exploration

**Status:** B3.4 research record (targeted prior-art closure, five-territory mathematical
exploration, and three candidate foundation definitions).  
**Label:** `RESEARCH ONLY`  
**Milestone:** `B3.4` (Mathematical foundation exploration)  
**Branch:** `research/batch-3`  
**B3.3 checkpoint (verified before changes):** local HEAD = remote `origin/research/batch-3` =
`509da6e241567b49b3b28ed77230844dad40e4a1` (`research: add B3.3 prior-art closure assessment`).  
**Date context:** 2026-12-24 (repository working context).

## 0. Non-claim boundary (mandatory)

- This document is a research note. It **does not** claim a mathematical discovery, proof,
  security property, quantum resistance, production readiness, benchmark-backed advantage,
  advantage over ML-KEM, or a deployable cryptographic primitive.
- `VECTOR27-KEM-EXP` and `VECTOR27-SIG-EXP` remain `NotInstantiated`. No candidate is added to
  `crates/vector27-problems`, the registry, the manifest, or `vector27-verify`.
- Existing classifications are preserved without new mathematical justification for change:
  C01 `DISPROVEN`, C02 `PROPOSED`/unresolved, C03 `UNKNOWN`/unresolved, C04-A `REJECTED`,
  C04-B `REJECTED`, C04-C `UNRESOLVED`/NOT SELECTED.
- The three foundation problems `V27-MF01`, `V27-MF02`, `V27-MF03` defined in §4 are
  **definitions for evaluation**, not established hardness assumptions. None is claimed to be
  novel, independent of prior art, hard, or quantum-resistant. All three carry explicit
  high-overlap or generation-defect warnings; none is promoted or instantiated.
- No established problem is renamed: tensor isomorphism (TI), alternating trilinear form
  equivalence (ATFE), matrix code equivalence (MCE), graph isomorphism (GI), multivariate
  quadratic systems (MQ), MinRank, syndrome decoding, lattice/SIS/LWE, and code equivalence
  are named as such throughout.
- Small-scale experiments (§5) answer three precise mathematical questions. Unsuccessful or
  successful toy attacks are **not** hardness evidence.

## 1. Verification and mandatory inspection

| Check | Result |
|---|---|
| Repository | `/root/projects/AETHERYX` (independent repo) |
| Branch | `research/batch-3` |
| Local HEAD / remote SHA at B3.4 start | `509da6e241567b49b3b28ed77230844dad40e4a1` (match), clean working tree |
| Records read in full | `docs/research/C04_PRIOR_ART_REVIEW.md`, `docs/research/V27-DSR-C04.md`, `docs/research/V27-DSR-B3.3-PRIOR_ART_CLOSURE.md`, `docs/research/V27-DSR-C01-dual-frame-negative-control.md`, `docs/research/V27-DSR-C02-local-quadratic-inverse.md`, `docs/research/V27-DSR-C03-low-rank-dual-factorization.md`, `docs/PRIOR_ART.md` |
| Code/config inspected | `crates/vector27-problems/src/registry.rs`, `crates/vector27-verify/src/lib.rs`, `crates/vector27-attacks/src/templates.rs`, `Cargo.toml` |
| Baseline invariants | `candidate_count=3`, `baseline_count=22`, `attack_plan_count=12`, `requirement_count=12`, KEM/SIG `not_instantiated` |

Inspection confirmed that no B3.3 evidence changes C01–C04 classifications and that no
registry/manifest schema change is justified by this B3.4 record.

## 2. Targeted prior-art gap closure A–F

Verification levels are stated explicitly: **full-text** = theorem/statement read in the source
PDF; **abstract/meta** = primary publisher/ePrint/arXiv abstract and bibliographic record
inspected; **meta** = DOI/Crossref bibliographic record only. Metadata/abstract verification is
not a proof-level audit.

### Workstream A — Code-based / ISD and code equivalence

| # | Source | Verification level | B3.4 relevance |
|---|---|---|---|
| A1 | E. Sendrier, "Finding the permutation between equivalent linear codes: the support splitting algorithm", *IEEE Trans. Inf. Theory* 46(4), 2000, pp. 1193–1203, DOI `10.1109/18.850662` | meta | Closes the named B3.2 Sendrier code-equivalence lead at primary-record level; support splitting is the classical structural attack for permutation code equivalence. |
| A2 | W. Beullens, "Not enough LESS: An improved algorithm for solving Code Equivalence Problems over F_q", ePrint `2020/801` | abstract/meta | Concrete attack on LESS-I/LESS-III over large fields (reported ~25 s and ~2 s on a laptop); blocks naive "large field fixes code equivalence" assumptions. |
| A3 | J.-F. Biasse, G. Micheli, "A Search-to-Decision Reduction for the Permutation Code Equivalence Problem", ISIT 2023, pp. 602–607, DOI `10.1109/isit54713.2023.10206940` | meta | Closes part of the B3.3 search-vs-decision gap for permutation CE specifically (does not transfer automatically to other actions). |
| A4 | A. Couvreur, C. Levrat, "Highway to Hull: An Algorithm for Solving the General Matrix Code Equivalence Problem", ePrint `2025/596` | abstract/meta | Reduces general MCE to matrix code conjugacy via the Hull invariant; $\widetilde O(q^{k/2})$ in the cubic case; broad parameter coverage. |
| A5 | G. D'Alconzo, "Monomial Isomorphism for Tensors and Applications to Code Equivalence Problems", ePrint `2023/396` | abstract/meta | $d$-TI$^*$ is TI-complete; reduction from sum-rank metric CE to rank-metric CE. |
| A6 | V. Gilchrist, L. Marco, C. Petit, G. Tang, "Solving the Tensor Isomorphism Problem for special orbits with low rank points…", ePrint `2024/337` | abstract/meta | Polynomial-time algorithms for special TI orbits with low-rank points and nontrivial stabilizers; direct weak-key criterion. |

**Closed at bounded level:** code-equivalence structural attack lineage (Sendrier, Beullens,
Couvreur-Levrat, D'Alconzo, Gilchrist et al.) and permutation-CE search-to-decision. B3.3 S1–S11
cover the ISD lineage (Prange through May-Ozerov and F_q ISD).  
**Still open:** full-text proof/parameter audit of modern F_q ISD cost formulas and exhaustive
ISD successors; full-text audit of A1–A6. C04-C overlap remains high.

### Workstream B — Noncommutative algebra and cryptanalysis

| # | Source | Verification level | B3.4 relevance |
|---|---|---|---|
| B1 | K. H. Ko, S. J. Lee, J. H. Cheon, "New Public-Key Cryptosystem Using Braid Groups", CRYPTO 2000, LNCS 1807, pp. 166–183, DOI `10.1007/3-540-44598-6_10` | meta | Primary design anchor for noncommutative conjugacy schemes. |
| B2 | J. H. Cheon, B. Jun, "A Polynomial Time Algorithm for the Braid Diffie-Hellman Conjugacy Problem", CRYPTO 2003, LNCS 2729, pp. 212–225, DOI `10.1007/978-3-540-45146-4_13` | meta | Concrete polynomial-time break of braid DH conjugacy for the stated formulation. |
| B3 | J. Hughes, A. Tannenbaum, "Length-Based Attacks for Certain Group Based Encryption Rewriting Systems", ePrint `2003/102` | abstract/meta | Length-based heuristic attack family on word/conjugacy cryptosystems. |
| B4 | V. Shpilrain, "Assessing security of some group based cryptosystems", ePrint `2003/123` | abstract/meta | Explicit average-case/expected-time critique; concludes braid groups are unlikely to be a good platform. |
| B5 | B. Tsaban, "On an authentication scheme based on the Root Problem in the braid group", ePrint `2005/264` | abstract/meta | Deterministic linear-time break of one scheme; reduction of another to conjugacy-search heuristics. |
| B6 | M. Kotov, A. Menshov, A. Myasnikov, D. Panteleev, A. Ushakov, "Conjugacy Separation Problem in Braids: an Attack on the Original Colored Burau Key Agreement Protocol", ePrint `2018/491` | abstract/meta | 100% success on tested instances at doubled lengths relative to original 120-bit proposal. |
| B7 | C. Tobias, "Security Analysis of the MOR Cryptosystem", PKC 2003, LNCS 2567, pp. 175–186, DOI `10.1007/3-540-36288-6_13`; and I.-S. Lee et al., "On the Security of MOR Public Key Cryptosystem", DOI `10.1007/978-3-540-30539-2_27`, pp. 387–400 | meta | Two primary MOR security analyses. **Metadata correction:** Crossref gives ASIACRYPT 2004 for the latter DOI, whereas B3.3 S25 wrote "CT-RSA 2004"; the B3.3 record is left unchanged and the corrected venue is recorded here. |

**Closed at bounded level:** the B3.1/B3.2 "noncommutative cryptanalysis unverified lead" now has
primary design and attack anchors (B1–B7). **Still open:** full-text proof audit and a complete
modern noncommutative-platform ledger. No noncommutative foundation is proposed; §3 T1 gives
an independent elementary rejection for finite-dimensional matrix representations.

### Workstream C — Tensor isomorphism, MCE, and ATFE

| # | Source | Verification level | B3.4 relevance |
|---|---|---|---|
| C1 | J. A. Grochow, Y. Qiao, "Isomorphism problems for tensors, groups, and cubic forms: completeness and reductions", arXiv `1907.00309` | abstract/meta | Defines the TI-complete equivalence class; $d$-TI reduces to 3-TI. |
| C2 | J. A. Grochow, Y. Qiao, G. Tang, "Average-Case Algorithms for Testing Isomorphism of Polynomials, Algebras, and Multilinear Forms", *J. Groups, Complexity, Cryptology* 14(1), 2022, pp. 1:1–1:22, DOI `10.46298/jgcc.2022.14.1.9431` (arXiv `2012.01085`) | **full-text** | Theorem 1.1 (p. 1:3): for constant degree $d \ge 3$, $q^{O(n)}$-time algorithm deciding polynomial isomorphism for all but $1/q^{\Omega(n)}$ fraction of inputs, also recovering the isomorphism; Theorem 1.2 (p. 1:5): ATFE is polynomial-time equivalent to symmetric trilinear form equivalence (via TI), hence TI-complete. |
| C3 | Z. Ji, Y. Qiao, F. Song, A. Yun, "General Linear Group Action on Tensors: A Candidate for Post-Quantum Cryptography", ePrint `2019/687` | abstract/meta | One-way and pseudorandom group-action framework; quantum-security discussion under stated assumptions. |
| C4 | L. Ran, S. Samardjiska, M. Trimoska, "Algebraic Algorithm for the Alternating Trilinear Form Equivalence Problem", ePrint `2024/364` | abstract/meta | Degree-3 syzygies modeling; concrete non-asymptotic estimate puts algebraic attack >20 bits below ALTEQ NIST level I claim (semi-regularity assumption). |
| C5 | A. K. Narayanan, Y. Qiao, G. Tang, "Algorithms for Matrix Code and Alternating Trilinear Form Equivalences via New Isomorphism Invariants", ePrint `2024/368` | abstract/meta | Distinguishing invariants at corank-1/lower-rank points; birthday-type algorithm for MCE; quantum variants with cubic runtime improvement (abstract claim). |
| C6 | A. K. Narayanan, "Strong keys for tensor isomorphism cryptography", ePrint `2025/708` | abstract/meta | Non-degenerate boundary-format tensors $(2k+1)\times(k+1)\times(k+1)$; weak keys arise from geometric structures ("triangles") and tensor-rank deficiency; hyperdeterminant testing is conjecturally hard. |
| C7 | T. Li, Y. Li, Y. Qiao, D. Tao, Y. Wang, "On the average-case complexity landscape for Tensor-Isomorphism-complete problems over finite fields", arXiv `2604.00591v2` (Nov 2026) | **full-text** | §1.3, Theorems 1.1–1.4 (PDF pp. 7–8): randomized poly($n,\log q$) average-case algorithms for algebra isomorphism and matrix code conjugacy on $1/\Theta(q)$ fraction; poly($n,q$) for 4-TI on $1/\mathrm{poly}(q)$ fraction; **poly($n,\log q$) for orthogonal 3-TI on $1-1/\mathrm{poly}(n)$ fraction of $n\times n\times n$ tensors** (odd $q$). §1.3 explicitly states that $1/\Theta(q)$-fraction polynomial-time algorithms for $U\otimes V\otimes W$ and $U\wedge U\wedge U$ remain open, and that these formats are preferred cryptographically. |

**Closed at bounded level:** the B3.3 "tensor-isomorphism/MCE unverified" gap now has primary
definitions, completeness, weak-key criteria, concrete attacks, and full-text average-case
theorems. **Still open:** full-text verification of C3–C6 proofs; the stated open average-case
problems for $U\otimes V\otimes W$ and $U\wedge U\wedge U$; efficient sampling with provably
negligible weak-key rate.

### Workstream D — Algebraic varieties and polynomial systems

| # | Source | Verification level | B3.4 relevance |
|---|---|---|---|
| D1 | D. A. Cox, J. Little, D. O'Shea, *Ideals, Varieties, and Algorithms*, Springer Undergraduate Texts in Mathematics (2025), DOI `10.1007/978-3-031-91841-4` | meta | Standard reference for zero-dimensional ideals, vanishing ideals, and Gröbner-basis point extraction. |
| D2 | P. Pébereau, "Singular points of UOV and VOX", ePrint `2024/219` | abstract/meta | Variety-geometric (singular-locus) key recovery lowers reported security of VOX/UOV$\hat+$ by factors $2^2,2^{18},2^{37}$ at levels I/III/V; shows variety geometry is an attack surface, not merely a representation. |
| D3 | B3.3 S12–S17 (XL, F4, F5, Kipnis-Shamir, Ding-Schmidt, Chen-Hashimoto-Miura-Takagi) | meta (prior records) | Baseline algebraic solving and structured-MQ cautions. |

**Closed at bounded level:** a dedicated variety-geometric cryptographic attack anchor (D2) and a
primary computational-algebra reference (D1) now exist. **Still open:** a general theory of
zero-dimensional variety congruence under hidden affine/nonlinear coordinate changes with
efficient honest sampling.

### Workstream E — Average-case complexity and distributional discipline

| # | Source | Verification level | B3.4 relevance |
|---|---|---|---|
| E1 | L. A. Levin, "Average Case Complete Problems", *SIAM J. Comput.* 15(1), 1986, pp. 285–286, DOI `10.1137/0215020` | meta | Foundational average-case completeness framing. |
| E2 | R. Impagliazzo, L. A. Levin, "No better ways to generate hard NP instances than picking uniformly at random", FOCS 1990, pp. 812–821 vol. 2, DOI `10.1109/fscs.1990.89604` | meta | Benchmark for uniform random sampling vs planted-hardness generation. |
| E3 | J. Feigenbaum, L. Fortnow, "Random-Self-Reducibility of Complete Sets", *SIAM J. Comput.* 22(5), 1993, pp. 994–1005, DOI `10.1137/0222061` | meta | Random self-reducibility scope; not automatic for orbit-action distributions. |
| E4 | A. Bogdanov, L. Trevisan, "On Worst-Case to Average-Case Reductions for NP Problems", *SIAM J. Comput.* 35(5), 2006, pp. 1119–1159, DOI `10.1137/s0097539705446974` | meta | Limits and conditions for worst-to-average-case reductions. |
| E5 | M. Ajtai (1996) `10.1145/237814.237838`; O. Regev (2009) `10.1145/1568318.1568324` | meta (prior records) | Lattice worst-case/average-case discipline benchmarks. |
| E6 | C2 (full-text), C7 (full-text), A3 (meta) | full-text / meta | Concrete average-case TI landscape and a problem-specific search-to-decision reduction. |

**Closed at bounded level:** primary average-case framework anchors (E1–E4) plus the concrete
TI average-case theorems (C2, C7). **Still open:** general random self-reducibility and
worst-to-average-case reductions for any VECTOR-27-related distribution; no such reduction is
claimed here.

### Workstream F — Modern multivariate signature cryptanalysis

| # | Source | Verification level | B3.4 relevance |
|---|---|---|---|
| F1 | W. Beullens, "Breaking Rainbow Takes a Weekend on a Laptop", ePrint `2022/214` | abstract/meta | Practical key recovery on Rainbow SL1 parameters (~53 h on a laptop); concrete warning on structured MQ key recovery. |
| F2 | P. Pébereau, "Singular points of UOV and VOX", ePrint `2024/219` | abstract/meta | Singular-locus key recovery and polynomial-time key recovery from one vector for VOX (15 s at level V). |
| F3 | B3.3 S15–S17 (Kipnis-Shamir 1999, Ding-Schmidt 2005, Chen et al. 2014) | meta (prior records) | Relinearization, OV construction baseline, underdetermined odd-characteristic MQ collapse. |

**Closed at bounded level:** the B3.3 "modern multivariate signature cryptanalysis" gap now has
post-2020 practical and variety-geometric anchors (F1, F2). **Still open:** parameter-level
coverage of all current NIST additional-round multivariate candidates.

**A–F closure conclusion:** the six workstreams are closed at primary-record and (where listed)
full-text level, sufficient to perform B3.4 territory screening with honest overlap statements.
They are **not** a complete proof-level or exhaustive literature audit, and they do not establish
novelty for any direction below.

## 3. Independent exploration of five mathematical territories

### T1 — Noncommutative / module-action algebra (generators, invariant subspaces, intertwining)

**Question.** Can hiding a reducible algebra or a simultaneous-conjugacy witness inside a
finite-dimensional noncommutative matrix representation avoid polynomial-time structural
recovery?

**Analysis (elementary, verifiable).** Let `A_1,...,A_t ∈ M_n(F_q)` generate an associative
subalgebra `𝒜 ≤ M_n(F_q)`, and let `B_i = S A_i S^{-1}` with unknown `S ∈ GL_n(F_q)`.

1. **Full-algebra case (`𝒜 = M_n(F_q)`).** Define the intertwiner space
   `I(A,B) = { X ∈ M_n(F_q) : B_i X = X A_i for all i }`. Since `M_n(F_q)` is central simple
   with the natural module `F_q^n` as its unique irreducible module and commutant `F_q·I`,
   `dim_Fq I(A,B) = 1` and every nonzero `X ∈ I(A,B)` is invertible with `X = λ S`. Solving
   the `t n^2` linear equations in `n^2` unknowns recovers `S` up to scalar by Gaussian
   elimination.
2. **Reducible hidden-block case.** For `A_i ∈ M_{d_1}(F_q) ⊕ M_{d_2}(F_q)` with `d_1+d_2=n`,
   iterative linear closure `𝒜 ← span(𝒜 ∪ 𝒜·𝒜)` strictly increases dimension until
   stabilization, hence terminates in at most `n^2 - dim(𝒜_0)` rounds, each a polynomial-time
   linear-algebra step. The recovered algebra `S(M_{d_1}⊕M_{d_2})S^{-1}` has a 2-dimensional
   center over `F_q`; any non-scalar `Z` in the center has two distinct eigenvalues
   `λ_1, λ_2 ∈ F_q` (one per simple component), and `P = Z - λ_1 I` (or `Z - λ_2 I`) has rank
   `d_2` (resp. `d_1`) with `im(P)` and `ker(P)` invariant under every `B_i`. This exposes the
   hidden invariant-subspace decomposition in polynomial time.
3. **Non-linear platforms.** Braid/group-based platforms are not covered by this matrix lemma,
   but B1–B7 document a strong history of length-based, linear-decomposition, and
   conjugacy/average-case attacks; noncommutativity alone is not a hardness foundation.

**Outcome:** **REJECTED as a foundation territory.** Experiment E1 confirms both the
intertwiner collapse and the central-idempotent block recovery at toy scale. No candidate
defined from T1.

### T2 — Multilinear / tensor orbit actions (TI, ATFE, MCE, strong keys)

**Question.** Among TI-complete orbit problems, do any formats and key distributions survive
current average-case algorithms and weak-key attacks as an open foundation research target?

**Analysis.** C2 (full-text, Thm 1.2) shows ATFE is TI-complete, placing it in the same
worst-case class as cubic-form isomorphism, algebra isomorphism, and MCE. C7 (full-text,
Thms 1.1–1.4) shows that worst-case TI-equivalence hides sharply different average-case
landscapes: polynomial-time average-case algorithms already exist for algebra isomorphism and
matrix code conjugacy on `1/Θ(q)` fraction, and for orthogonal 3-TI on `1-1/poly(n)` fraction;
but C7 §1.3 explicitly leaves `1/Θ(q)`-fraction polynomial-time algorithms for
`U⊗V⊗W` and `U∧U∧U` as open problems. Meanwhile C4, C5, A4, and A6 show concrete practical
attacks on weak keys and on ALTEQ/MEDS-style parameters, and C6 explains why non-degenerate
sampling is the central unresolved distribution problem (hyperdeterminant testing is
conjecturally hard in dimension > 2, precluding rejection sampling).

**Outcome:** **V27-MF01 defined** (§4.1) as an evaluation target on strong-key alternating
trilinear forms, with explicit high prior-art overlap, weak-key rejection criteria, and no
originality or hardness claim.

### T3 — Algebraic varieties: affine congruence of zero-dimensional ideals

**Question.** Does representing a problem as a finite affine variety (point set / vanishing
ideal) under a hidden affine coordinate change evade MQ/XL/Gröbner-style equation solving?

**Analysis — reduction R1 (moment whitening).** Let `V = {v_1,...,v_m} ⊂ F_q^n`, `q` odd,
`p ∤ m`, with mean `μ`, second central moment
`M_2(V) = Σ_j (v_j-μ)(v_j-μ)^T`, and third central moment
`M_3(V)_{abc} = Σ_j (v_j-μ)_a (v_j-μ)_b (v_j-μ)_c`. For an affine map `x ↦ T x + b`,
`M_2(TV+b) = T M_2(V) T^T` and `M_3(TV+b) = T^{⊗3} M_3(V)`. If `M_2(V)` is nonsingular,
choose canonical representatives `J ∈ {diag(1,1), diag(1,ν)}` (ν a nonsquare) and whitening
matrices `W, W'` with `W M_2(V) W^T = W' M_2(V') W'^T = J`. Then
`C = W' T W^{-1} ∈ O_J(F_q)` and, writing `\tilde M_3(V) = W^{⊗3} M_3(V)`,

> `C^{⊗3} \tilde M_3(V) = \tilde M_3(V')`,  `T = W'^{-1} C W`.

Thus the nondegenerate-moment affine point-set congruence problem reduces (up to stabilizers
of the moments) to **orthogonal 3-tensor isomorphism** over `O_J(F_q)`, plus an
isotropy/correspondence search when points are unlabeled. For `J = I`, C7 Theorem 1.4 gives a
randomized poly(`n, log q`) average-case algorithm succeeding on `1-1/poly(n)` fraction of
`n×n×n` tensors; for the nonsquare class `J = diag(1,ν)`, the reduction lands in the
corresponding twisted orthogonal group, for which this bounded pass found no theorem transfer.
Variety geometry is also an attack surface in its own right (D2: singular-locus recovery).

**Outcome:** the nondegenerate-moment regime is **REJECTED as an independent foundation**
by reduction R1 (experiment E2 validates the identity and unique recovery at `n=2, q=101`).
The **degenerate-moment regime** (`M_2(V)` singular, where whitening is unavailable) is
**V27-MF02** (§4.2), defined with explicit GI overlap and no hardness claim.

### T4 — Average-case distributional foundations (sampling, self-reducibility, search vs decision)

**Question.** Can worst-case TI/MQ/variety hardness be transported to an efficiently samplable,
random-self-reducible average-case distribution with negligible weak-key rate?

**Analysis.** E1–E5 supply the theoretical discipline; C2, C6, C7, and A3 supply concrete
instances of the same phenomenon: (i) worst-case TI-completeness does not imply uniform
average-case hardness (C2 Thm 1.1 breaks most cubic forms in $q^{O(n)}$; C7 gives polynomial-time
algorithms on `1/Θ(q)` or `1-1/poly(n)` fractions for several TI-complete problems);
(ii) planted orbit distributions can be dominated by weak keys unless the base object is
sampled with care (C6; E3); (iii) random self-reducibility and search-to-decision reductions
must be proved per group action (A3 for permutation CE; C1 §3 gives a search-to-decision
reduction for class-2 exponent-$p$ $p$-groups), not assumed from worst-case equivalence.

**Outcome:** T4 is a **mandatory distributional gate** applied to V27-MF01–03, not a standalone
candidate. It supplies the rejection triggers "non-negligible weak-key rate" and
"no efficient honest sampler with distributional reduction".

### T5 — Structured polynomial maps beyond dense MQ (hidden grading, sparsity, support leakage)

**Question.** Can a hidden grading and sparse monomial support make a polynomial-map inversion
problem structurally distinct from dense MQ while preserving efficient honest generation?

**Analysis — reduction R2 (support collapse, coefficient-public variant).** Suppose
`F_i(x) = Σ_{α ∈ S_i} c_{i,α} x^α` with secret positive-integer grading `w` and public
coefficient/support list, where every published exponent satisfies `w·α ≤ d`, `w_j ≥ 1`.
Each α yields a linear inequality on `w`; feasibility is polynomial-time. For `d = 2`, any
published quadratic monomial `x_i x_j` forces `w_i = w_j = 1`, so all variables occurring in
nonlinear terms have weight 1 and the family collapses to ordinary quadratic (MQ) maps,
directly overlapping C02 and B3.1–B3.3 MQ prior art. For `d ≥ 3`, solving the support
inequalities yields a feasible grading and a sparse polynomial system of known support, exposed
to XL/Gröbner and sparse solving. If the support is instead hidden behind an evaluation oracle,
standard sparse interpolation over finite fields becomes the primary attack surface; moreover,
no support-hiding efficient representation is constructed here.

**Outcome:** coefficient-public variant **REJECTED** by R2; the evaluation-oracle variant is
**V27-MF03** (§4.3), defined with an explicit honest-generation defect and high collapse risk.

## 4. Candidate mathematical foundation definitions (research-only)

All three are independently defined problems with explicit domains, generators, verifiers,
security interpretations, prior-art comparisons, and preliminary attack analyses. **None is
promoted, selected, or instantiated.**

### 4.1 `V27-MF01` — Strong-key alternating trilinear form orbit inversion (T2)

| Required field | Definition |
|---|---|
| **Mathematical domain** | `Λ^3 F_q^n`, alternating trilinear forms `φ: (F_q^n)^3 → F_q`, `q` odd, dimension `n` a parameter; group `G = GL_n(F_q)` acting by `(g·φ)(x,y,z) = φ(gx,gy,gz)`. Contraction `ι_x φ` is the skew-symmetric bilinear form `(y,z) ↦ φ(x,y,z)`. |
| **Instance generation** | Sample a base form `φ_0` from a *strong-key sampler*: structured non-degenerate tensor/orbit scrambled by random invertible maps (C6 boundary-format recipe), additionally filtered so that the fraction of `x ≠ 0` with `rank(ι_x φ_0)` below the generic value is negligible and no low-rank/triangle geometric structure is detectable at the chosen sample budget (C5, A6, E3). Sample `g ← GL_n(F_q)` uniformly; set `φ = g·φ_0`. Public: `(φ_0, φ, q, n)`. Secret: `g`. **Open defect:** no sampler with a proven negligible weak-key rate and efficient non-degeneracy test is known (C6); this is an explicit condition, not an achieved property. |
| **Exact computational problem** | Search: given `(φ_0, φ)` promised in the same `G`-orbit, output `h ∈ GL_n(F_q)` with `h·φ_0 = φ`, verified by coefficient equality (equivalently recover `g` up to `Stab(φ_0)`). Decision: decide whether arbitrary `(φ_0, φ)` lie in the same orbit. |
| **Security interpretation** | Could serve as a one-way / pseudorandom group-action foundation in the sense of C3 only **if** the strong-key sampler and average-case separation are established. No reduction, no one-wayness proof, no quantum-resistance claim, and no KEM/signature construction. Existing ALTEQ security estimates must not be reused (C4 reports >20-bit reductions at NIST level I). |
| **Known-problem comparison** | Direct overlap with **ATFE** and **TI**: ATFE is TI-complete (C2 Thm 1.2, full-text); related to MCE/MEDS and ALTEQ (C4–C6, A4, A6). Distinct from C01 (linear matrix equation), C02 (dense quadratic preimage), C03 (rank factorization), C04-C (syndrome+weight+MQ). **No novelty claim: the problem is established prior art.** |
| **Preliminary attack analysis** | (i) Weak-key filter via contraction rank distribution (E3: canonical block-sum form has rank 4 for 100% of sampled `x` at `n=7`, random form rank 6 for 98.5%); (ii) distinguishing invariants at lower-rank/corank-1 points (C5); (iii) algebraic modeling with degree-3 syzygies and semi-regularity assumptions (C4); (iv) hull/list-collision attacks on related MCE formats (A4); (v) general worst-case TI algorithm $q^{\widetilde O(L^{1.5})}$ and average-case $q^{O(n)}$ for most cubic forms (C7 §1.1, C2 Thm 1.1); (vi) quantum cubic-runtime variants of invariant algorithms reported in C5 — no quantum-resistance claim. **Rejection triggers:** non-negligible low-rank-point rate for the sampler, or any polynomial-time average-case solver for the sampled distribution. |
| **Disposition** | `DEFINED FOR EVALUATION / UNRESOLVED / HIGH PRIOR-ART OVERLAP`. No novelty, hardness, or security claim. Not promoted. |

### 4.2 `V27-MF02` — Degenerate-moment affine congruence of zero-dimensional varieties (T3)

| Required field | Definition |
|---|---|
| **Mathematical domain** | Finite point sets `V ⊂ F_q^n` (`q` odd, `p ∤ |V|`), equivalently zero-dimensional vanishing ideals `I(V) ⊂ F_q[x_1,…,x_n]`; affine group `AGL_n(F_q)` acting by `x ↦ T x + b`. Restricted to the **degenerate-moment regime** `rank M_2(V) = r < n`, where the whitening reduction R1 does not apply. Public structural metadata: `n`, `m = |V|`, `r`, and a Gröbner/shape description of `I(V)`. |
| **Instance generation** | Sample `V` of size `m` with singular second central moment (e.g., points on a low-dimensional affine configuration carrying additional nonlinear structure), sample `(T,b) ← AGL_n(F_q)`, set `V' = T(V) + b`. Public: descriptions of `V` and `V'` plus structural metadata. Secret: `(T,b)`. **Open defects:** (a) no efficient sampler is known that guarantees `r < n` while preventing projection to a lower-dimensional affine span from trivializing the instance; (b) no secret-assisted cryptographic operation is defined. This is a mathematical research problem, not a trapdoor construction. |
| **Exact computational problem** | Given `(V, V', n, m, r)`, output an affine map `T' ∈ AGL_n(F_q)` with `T'(V) = V'` (witness up to `Aut(V)`); verification is equality of finite sets or equality of vanishing ideals. Decision variant: decide affine congruence of two zero-dimensional varieties. |
| **Security interpretation** | At most a study of the average-case complexity of affine variety congruence in the degenerate-moment regime under a specified sampler. No one-wayness proof, no reduction from a standard problem, no quantum-resistance claim, no primitive. |
| **Known-problem comparison** | Direct overlap with **colored graph isomorphism** (affine congruence preserves affine incidence relations), **zero-dimensional ideal/variety isomorphism**, and **singular-locus cryptanalysis of multivariate public-key varieties** (D2). Distinct from C01–C04 (geometric point-set object, not linear equations, dense MQ, rank factorization, or syndrome decoding). **No novelty claim.** |
| **Preliminary attack analysis** | (i) Nondegenerate-moment regime is already reduced to orthogonal 3-TI by R1 and broken on average for `J=I` by C7 Thm 1.4 (E2 verifies the reduction exactly); (ii) graph-isomorphism invariants/canonization on affine-incidence graphs; (iii) Gröbner-basis point extraction and ideal invariants (D1); (iv) singular-locus attacks if the variety is presented as a polynomial-map zero locus (D2); (v) **rank-drop projection:** if `V` lies in an affine `r`-subspace, project and recurse in dimension `r`, which is an immediate weakening when `r` is small. **Rejection triggers:** `r` close to 1 or `n-1` with transparent affine span, or a distributional GI/Gröbner solver. |
| **Disposition** | `DEFINED FOR EVALUATION / UNRESOLVED / HIGH OVERLAP WITH GI / SAMPLING DEFECT`. Not promoted. |

### 4.3 `V27-MF03` — Hidden-grading sparse polynomial map inversion (T5)

| Required field | Definition |
|---|---|
| **Mathematical domain** | `F_q^n → F_q^m`, `q` odd prime with `q > d`; a secret positive-integer grading `w ∈ {1,…,W}^n`, weighted degree bound `d ≥ 3`, sparsity bound `s` monomials per output coordinate, exponent weight bound `t`. Each output `F_i(x) = Σ_{α ∈ S_i} c_{i,α} x^α` with `w·α ≤ d` and `‖α‖_0 ≤ t`. |
| **Instance generation** | Sample secret `w`, supports `S_i`, coefficients `c`, secret `x_0 ∈ F_q^n`; set `t = F(x_0)`. Public: target `t`, parameters `(q,n,m,d,s,t)`, and **either** (P3-pub) the coefficient/support list of `F`, **or** (P3-orc) oracle access to `F` without a published coefficient list. Witness: any `x` with `F(x)=t`. **Blocking defect:** no efficient support-hiding representation (e.g., a straight-line program whose exponent support is not recoverable) is constructed or claimed here; without one, `P3-orc` has no demonstrated efficient honest generator. |
| **Exact computational problem** | Given `(F, t)` in variant P3-pub or oracle access plus `t` in variant P3-orc, output `x ∈ F_q^n` with `F(x) = t`; verification is direct polynomial evaluation. |
| **Security interpretation** | One-wayness question for hidden-grading sparse maps under a stated representation model. No reduction, no average-case hardness theorem, no quantum-resistance claim, no primitive. |
| **Known-problem comparison** | Overlaps **sparse polynomial interpolation over finite fields**, **MQ/XL/Gröbner** (B3.1 S12–S14), and **polynomial isomorphism** (C2 Thm 1.1). Differs from C02 in grading/sparsity and oracle representation, and from C04-B in having no rank constraint. **No novelty claim.** |
| **Preliminary attack analysis** | (i) **R2 support collapse (P3-pub, REJECTED):** public exponents give linear inequalities `w·α ≤ d`; for `d=2`, every quadratic monomial forces its variable weights to 1, collapsing to MQ/C02; for `d ≥ 3`, a feasible grading is polynomial-time computable and the resulting sparse system is exposed to XL/Gröbner. (ii) **P3-orc:** sparse interpolation over finite fields (for `q > d` and polynomially bounded `s,t`) is the primary known attack route; if it recovers the support/coefficients, the instance collapses to P3-pub. (iii) Generic classical search `O(q^n)` and ideal Grover `O(q^{n/2})` queries; no better quantum or classical lower bound established. **Rejection triggers:** any support-hiding representation admitting query-efficient interpolation, or a polynomial-time sparse solver on the sampled family. |
| **Disposition** | P3-pub **REJECTED** by R2; P3-orc `DEFINED / UNRESOLVED WITH IDENTIFIED GENERATION DEFECT / HIGH OVERLAP`. Not promoted. |

### 4.4 Candidate disposition table

| ID | Territory | Status | Hardness | Novelty | Generation | Promoted / instantiated |
|---|---|---|---|---|---|---|
| `V27-MF01` | T2 tensor orbits | DEFINED / UNRESOLVED / HIGH OVERLAP | `UNKNOWN` | **No novelty claim** (ATFE/TI prior art) | Strong-key sampler is an open requirement | No |
| `V27-MF02` | T3 varieties (degenerate moment) | DEFINED / UNRESOLVED / HIGH OVERLAP | `UNKNOWN` | **No novelty claim** (GI/variety prior art) | Sampler + trapdoor operation defects open | No |
| `V27-MF03` | T5 structured maps (oracle variant) | DEFINED / UNRESOLVED / GENERATION DEFECT | `UNKNOWN` | **No novelty claim** (sparse interpolation/MQ prior art) | Support-hiding representation not constructed | No |
| T1 (module actions) | T1 | **REJECTED** (intertwiner + algebra closure) | N/A (poly-time recovery) | No novelty claim | — | No |
| T3 nondegenerate moment | T3 | **REJECTED** (reduction R1 to orthogonal 3-TI) | Reduceable | No novelty claim | — | No |
| T5 coefficient-public | T5 | **REJECTED** (reduction R2 to MQ) | Reduceable | No novelty claim | — | No |

**Why exactly three candidate definitions:** T1, the nondegenerate-moment regime of T3, and the
coefficient-public regime of T5 each admit an explicit elementary or literature-backed
polynomial-time reduction (§3), so defining them as foundation candidates would be
mathematically unjustified. T4 is a methodological gate rather than a problem domain. The three
remaining definitions are mathematically well-posed and independently specified, but each has
identified high prior-art overlap and/or an explicit sampling/representation defect; therefore
none satisfies the evidence bar for promotion to a VECTOR-27 hardness assumption.

## 5. Small-scale mathematical experiments

Each experiment answered one precise mathematical question. Reproducible stdlib-only Python is
in `docs/research/b34_small_scale_checks.py`. Results are finite-field algebraic checks, **not**
hardness evidence, benchmarks, or attack claims at cryptographic dimensions.

### E1 (T1 rejection): intertwiner dimension and algebra-closure block recovery

- **Question:** For `B_i = S A_i S^{-1}`, does the linear intertwiner space have dimension 1 and
  contain `S` up to scalar; and does iterative algebra closure expose the hidden invariant
  decomposition in the reducible block-diagonal case?
- **Setup:** `F_1009`, seed `270401`. Full case `n=3`, `t=4` random generators, random
  invertible `S`. Reducible case `n=4`, three generators of the form `diag(C_i, D_i)` with
  `C_i, D_i ∈ M_2(F_1009)`, conjugated by a random invertible `S_2`.
- **Observed:** full case closure dimension `9 = n^2` in 1 round; intertwiner space dimension
  `1` and proportional to `S` (`True`). Reducible case closure dimension
  `8 = 2^2 + 2^2` in 2 rounds; center dimension `2`; a rank-2 central element has a 2-dimensional
  kernel invariant under all `B_i` (`True`).
- **Interpretation:** confirms the T1 polynomial-time structural recovery lemma on the sampled
  family; T1 rejected. Does not address non-linear group platforms (covered by B1–B7).

### E2 (T3 reduction R1): moment-whitening reduction and degenerate boundary

- **Question:** For point sets `V' = T(V) + b` with nonsingular `M_2`, does the whitened third
  central moment equation over `O_J(F_q)` recover `T`, and what happens when `M_2` is singular?
- **Setup:** `F_101`, seed `270402`, `n=2`, `m=7` distinct points, random invertible `T` and
  translation `b`; `ν = 2` (nonsquare). `O_J` enumerated exactly by its 2D parametrization.
  Degenerate case: 7 collinear points `(x, 2x+1)`.
- **Observed:** nondegenerate case `J = diag(1,2)`, `|O_J| = 204`, exactly **1** element of
  `O_J` satisfies `C^{⊗3}\tilde M_3(V) = \tilde M_3(V')`, and it recovers the affine image
  `T(V)+b` (`True`). Degenerate case `det M_2 = det M_2' = 0` → whitening unavailable.
- **Interpretation:** validates reduction R1 and its average-case relevance (C7 Thm 1.4 for the
  `J=I` orthogonal case), and identifies the degenerate-moment regime as the distinct problem
  `V27-MF02`. Toy scale only; no complexity claim.

### E3 (T2 weak-key criterion): contraction-rank invariant under the group action

- **Question:** Does the rank distribution of contraction maps `ι_x φ` distinguish a structured
  weak canonical 3-form from a random alternating 3-form, and is this statistic invariant under
  `φ ↦ φ ∘ S`?
- **Setup:** `F_101`, seed `270403`, `n=7`, 400 uniform samples `x ∈ F_101^7`. Canonical form
  `e_0∧e_1∧e_2 + e_3∧e_4∧e_5` (leaving `e_6` unused). Random form: uniform coefficients on all
  35 basis triples. Random invertible `S`; transformed coefficients computed via 3×3 minors of
  `S` and rank equality checked pointwise against `ι_{Sx} φ`.
- **Observed:** canonical contraction rank always `4` (rank-6 fraction `0.000`); random
  contraction rank in `{4,6}` with rank-6 fraction `0.985`; exact invariance of
  `rank(ι_x(φ∘S)) = rank(ι_{Sx} φ)` on all 400 samples (`True`).
- **Interpretation:** supports the weak-key rejection criterion of A6/C6 as a cheap invariant
  test for any `V27-MF01` sampler. Successful separation here is a *negative* result for the
  weak canonical form, not evidence that any filtered form is hard.

## 6. Security-first rejection summary and preservation of existing records

- **Rejected with explicit reductions/lemmas:** T1 module-action/invariant-subspace problems
  (E1); T3 nondegenerate-moment affine congruence (R1, E2, C7 Thm 1.4); T5 coefficient-public
  hidden-grading maps (R2). C04-C remains high-overlap-risk and is **not** revisited with new
  evidence.
- **Defined but not selected:** `V27-MF01`, `V27-MF02`, `V27-MF03` (§4), all with `UNKNOWN`
  hardness, no novelty claim, no reduction, and explicit open generation/distribution defects.
- **Unchanged classifications:** C01 `DISPROVEN`, C02 `PROPOSED`/unresolved, C03
  `UNKNOWN`/unresolved, C04-A `REJECTED`, C04-B `REJECTED`, C04-C `UNRESOLVED`/NOT SELECTED.
- **Workspace hygiene:** no Rust source, test, verification rule, registry, or manifest changes;
  `candidate_count=3`, `baseline_count=22`, `attack_plan_count=12`, `requirement_count=12`,
  `kem_status=not_instantiated`, `signature_status=not_instantiated`.

## 7. Limitations

- Prior-art closure A–F is bounded: full-text verification was obtained for C2 and C7 only;
  all other sources are abstract/metadata verified with exact labels in §2. No exhaustive
  bibliography and no full proof audit of C3–C6 or A1–A6 were performed.
- Small-scale experiments are toy finite-field checks answering three precise structural
  questions; no cryptographic parameterization, solver implementation, or benchmarking was
  performed. Absence of an attack in this record is never hardness evidence.
- Crossref metadata correction for B3.3 S25 venue is noted in §2 B7; B3.3 is not rewritten.
- B3.5 is not started; no cryptographic primitive is instantiated.

## 8. Evidence ledger (B3.4 additions)

- This record: `docs/research/V27-DSR-B3.4-MATHEMATICAL_FOUNDATION_EXPLORATION.md`
- Reproducible toy checks: `docs/research/b34_small_scale_checks.py`
- Prior-art extension: `docs/PRIOR_ART.md` §14
- Full-text primary sources: Grochow-Qiao-Tang 2022 (DOI `10.46298/jgcc.2022.14.1.9431`,
  Thms 1.1–1.2); Li-Li-Qiao-Tao-Wang arXiv `2604.00591v2` (Thms 1.1–1.4)
- All other primary sources and verification levels are listed in §2 A–F.
