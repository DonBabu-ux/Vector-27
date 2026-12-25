# `V27-DSR-B3.6` — Fresh Mathematical Direction Discovery

**Status:** `RESEARCH ONLY` — independent mathematical territory investigation after the elimination
of `V27-MF01`–`V27-MF03`.  
**Milestone:** `B3.6` (fresh direction discovery; stop before `B3.7`)  
**Checkpoint:** `2ed330d6e5fa38252eebef3a6fec4ffe08a1fe1e`
(`research: add B3.5 candidate cryptanalysis assessment`)  
**Branch:** `research/batch-3` (independent `AETHERYX` repository,
`origin` = `git@github.com:DonBabu-ux/Vector-27.git`)  
**Companion script:** `docs/research/b36_territory_checks.py` (stdlib-only, deterministic,
12 checks G1a–G8b, no modification of earlier scripts)

## 1. Executive summary and non-claim boundary

**Executive result.** B3.6 investigates **eight substantially different mathematical territories**
(T1–T8), each outside the B3.4/B3.5 algebraic-object template (tensor orbits, degenerate
zero-dimensional varieties, hidden-grading polynomial maps) and outside the earlier C01–C04
linear/MQ/MinRank/ISD/lattice/noncommutative templates. Each territory is defined precisely,
anchored in primary sources with explicit verification-depth labels, and attacked adversarially
both mathematically and with reproducible toy checks. **No viable VECTOR-27 computational-hardness
foundation is found.** Eight territories are classified with exactly one status each: six
`KNOWN PROBLEM / NOT ORIGINAL` and two `REJECTED` (§15). **Zero `PROVISIONAL RESEARCH CANDIDATE`
directions are produced, and no `V27-MF04` is created.** This is an honest negative result, not a
failure to complete the search: every territory either reduces to a well-studied problem family
with no established average-case one-wayness, or admits an explicit polynomial-time structural
recovery/trellis attack on its accessible sampled regime.

**Non-claim boundary (mandatory).**

- No mathematical discovery, hardness proof, security property, post-quantum security,
  superiority over ML-KEM/HQC or any standard, production readiness, or benchmark-backed
  advantage is claimed.
- No candidate is promoted, selected, or instantiated. No KEM or signature is constructed;
  `kem_status=not_instantiated` and `signature_status=not_instantiated` are preserved.
- Registry (`candidate_count=3`), manifest (`baseline_count=22`), attack templates
  (`attack_plan_count=12`), requirements (`requirement_count=12`), and all Rust sources are
  unchanged. No verification defect requiring a Rust change was found.
- Prior classifications are preserved unchanged: C01 `DISPROVEN`; C02 `PROPOSED`/UNRESOLVED
  (`UNKNOWN`); C03 `UNKNOWN`/UNRESOLVED; C04-A `REJECTED`; C04-B `REJECTED`; C04-C
  `UNRESOLVED`/NOT SELECTED. B3.2–B3.5 records and `docs/PRIOR_ART.md` §§1–15 are untouched.
- All experiments are **toy algebraic/behavioral checks**, not benchmarks. No small-instance
  count, timing, or success frequency is converted into a security level or asymptotic hardness
  statement. Complexity expressions are operation counts for identified algorithms only.
- No quantum resistance is assumed for any direction; absence of a known Shor-style algorithm
  is not evidence of quantum hardness.

## 2. B3.5 recap and starting-state verification

B3.5 adversarially eliminated the three B3.4 evaluation problems:
`V27-MF01` (strong-key alternating trilinear form orbit inversion) — **REJECTED** via
ATFE/TI prior art (Grochow–Qiao–Tang 2022, Thms 1.1–1.2; Li–Li–Qiao–Tao–Wang 2026,
Thms 1.1–1.4, both FULL-TEXT VERIFIED in B3.4), missing strong-key sampler, Pfaffian
covariant/rank-locus and contraction-rank distinguishers; `V27-MF02` (degenerate-moment affine
congruence of zero-dimensional varieties) — **REJECTED** via reductions to colored GI and
orthogonal 3-TI plus canonical radical flag/parabolic recovery; `V27-MF03` (hidden-grading
sparse polynomial map inversion) — **REJECTED** via `R2` grading collapse and Ben-Or/Tiwari–
Prony sparse interpolation in `2s` oracle queries/output. No `V27-MF04` was created because
all three failures were reductions into established families, not fixable parameter choices.

**Phase Zero audit performed before any B3.6 change:**

| Item | Verified result |
|---|---|
| Repository | Independent `AETHERYX`; `origin` = `git@github.com:DonBabu-ux/Vector-27.git` |
| Branch | `research/batch-3`; linear history from `origin/main` `05804e24…`; no force-push |
| Checkpoint HEAD | `2ed330d6e5fa38252eebef3a6fec4ffe08a1fe1e` = `origin/research/batch-3`; clean tree |
| Post-checkpoint commits | None |
| Workspace baseline | `vector27-verify`: `candidate_count=3`, `baseline_count=22`, `attack_plan_count=12`, `requirement_count=12`, KEM/SIG `not_instantiated` |

Mandatory documents inspected: `docs/PRIOR_ART.md` (§§1–15),
`V27-DSR-B3.5-CANDIDATE_ELIMINATION_AND_HARDNESS_ASSESSMENT.md`,
`V27-DSR-B3.4-MATHEMATICAL_FOUNDATION_EXPLORATION.md`,
`V27-DSR-B3.3-PRIOR_ART_CLOSURE.md`, `V27-DSR-C04.md`, `C04_PRIOR_ART_REVIEW.md`,
`V27-DSR-C01-dual-frame-negative-control.md`, `V27-DSR-C02-local-quadratic-inverse.md`,
`V27-DSR-C03-low-rank-dual-factorization.md`,
`crates/vector27-problems/src/registry.rs`, `crates/vector27-verify/src/lib.rs`,
`crates/vector27-attacks/src/templates.rs`, and `docs/research/b35_adversarial_checks.py`.

## 3. Objectives and success criteria

1. Open **at least six** substantially different mathematical territories, starting from
   (T1) dynamical systems/discrete evolution, (T2) combinatorial topology/discrete geometry,
   (T3) nonlinear dynamical/symbolic systems, (T4) information-theoretic reconstruction,
   (T5) discrete probability/stochastic processes, (T6) justified combinations, plus two
   additional justified territories (T7 finite geometries/designs/matroids; T8 average-case
   constraint satisfaction and planted optimization).
2. Treat each territory as **broken until an adversary fails**. Require mathematical
   well-definedness first, then security analysis, then originality via prior art.
3. For any direction that survives, specify the complete six-component candidate record
   (A domain, B generation process, C adversarial objective, D success condition,
   E hardness hypothesis, F known reductions/relationships with direction, type, assumptions,
   efficiency, distribution preservation, proven/conjecture/analogy status). No such record
   survived (§9 records the two closest failed formulations with full A–F fields anyway).
4. Classify every direction with **exactly one** of: `REJECTED`,
   `KNOWN PROBLEM / NOT ORIGINAL`, `INSUFFICIENT MATHEMATICAL DEFINITION`,
   `INSUFFICIENT PRIOR-ART COVERAGE`, `UNRESOLVED`, `PROVISIONAL RESEARCH CANDIDATE`,
   `NOT INVESTIGATED`.
5. Produce a defensible research record **without reviving MF01–MF03**, without superficial
   renaming/parameter tweaking, and without creating a candidate for appearance.

## 4. Methodology, evidence discipline, and normalized model

**Priority order:** mathematical correctness → security (adversarial resistance) → originality
via prior art → efficiency. Evidence tiers for primary sources:
`FULL-TEXT VERIFIED` (theorem/algorithm read in source text),
`ABSTRACT VERIFIED` (publisher/arXiv abstract confirms the stated result),
`METADATA ONLY` (bibliographic record verified; theorem statement not text-audited),
`NOT VERIFIED` (lead excluded from evidence). No reference is cited without a verified
bibliographic record.

**Five distinctions kept separate for every territory:**

1. *Well-definedness:* instance space, witness/objective, and verifier or likelihood relation.
2. *Worst-case complexity:* classical/quantum decision or optimization complexity; NP-hardness
   or undecidability of a worst-case problem does **not** imply cryptographic one-wayness.
3. *Average-case hardness over a specified sampler:* requires an explicit distribution and an
   absence of polynomial-time distinguishing/inversion/estimation algorithms on that distribution.
4. *Cryptographic hardness / quantum resistance:* requires a reduction or a well-studied
   assumption; no quantum-resistance claim is derived from lack of known quantum algorithms.
5. *Primitive suitability:* requires compliant sampling, honest efficient operation, trapdoor
   or one-way structure, and explicit failure behavior. None of T1–T8 reaches this gate.

**Normalized model:** unit-cost arithmetic over `F_p` or `F_2` (one field op = 1), unit memory
per field element or graph/simplicial cell, sequential classical execution unless stated;
oracle/membership queries counted separately from computation. For stochastic models,
`L` denotes sequence length, `S` hidden-state count, `Q` transducer-state count. All stated
expressions are **identified-algorithm operation counts**, not runtime measurements.

**Boundary from B3.4/B3.5 (explicit non-revival rule):** no territory may be a change of
field, dimension, tensor order, grading, or coefficient-publication mode of MF01 (ATFE orbit
inversion), MF02 (degenerate affine variety congruence), or MF03 (sparse polynomial map
inversion). T1–T8 use discrete evolution, topology, symbolic dynamics, information theory,
stochastic inference, finite geometries, and CSPs, with independent mathematical objects
and independent attack routes. The recurring *general* upper bound "finite query access to a
finite-domain function determines it" is standard mathematics, not an MF03 revival.

## 5. Fresh mathematical territories T1–T8

### T1 — Dynamical systems and discrete evolution: finite automata and cellular automata

**Object and questions.** A deterministic finite automaton (DFA) `A=(Q,Σ,δ,q_0,F)` defines a
finite-state evolution on words; a one-dimensional cellular automaton (CA) with local radius
`r` over alphabet `Σ` defines a parallel map `G: Σ^W → Σ^W` on a cyclic lattice of width `W`.
Adversarial objectives: (i) infer a minimal consistent DFA from labeled samples or membership
queries; (ii) given target configuration `y`, count or find predecessors `G^{-1}(y)`.

**Prior art (labels).** Pitt–Warmuth 1993 (`ABSTRACT VERIFIED`): assuming `P ≠ NP`, no
polynomial-time algorithm approximates the minimum consistent DFA within `opt^k` for any
constant `k`, even for binary alphabets and even allowing NFAs/regex/grammars; this is a
*worst-case/inapproximability* result for adversarial incomplete samples. Angluin 1987 and
Gold 1978 (`METADATA ONLY`): active identification of regular languages from queries/counterexamples
and identification from given data are classical polynomial-time/learnability topics.
Moore 1990 (`METADATA ONLY`): unpredictability and undecidability in dynamical systems.
Voorhees 1988 (`METADATA ONLY`): predecessor states for certain CA evolutions.

**Adversarial analysis.** For radius `r` and alphabet size `|Σ|`, the local rule induces a
de Bruijn graph on `|Σ|^{2r}` overlap windows; cyclic predecessor existence and counting are
closed-walk dynamic programs costing `O(W · |Σ|^{2r+1})`, polynomial in `W` for fixed `r`
(§14, G1b). For active DFA identification with complete prefix-column observation tables,
Myhill–Nerode signatures recover the minimal consistent hypothesis in polynomial time in
`|R|,|E|` (§14, G1a). Pitt–Warmuth hardness applies to *incomplete adversarially chosen*
samples; it is not a one-wayness theorem for a samplable keyed family. Undecidability in
general dynamical systems (Moore) is a worst-case property of infinite/unbounded systems and
gives no finite-key cryptographic hardness.

**Disposition:** `KNOWN PROBLEM / NOT ORIGINAL`.

### T2 — Combinatorial topology and discrete geometry: simplicial complexes and low-dimensional manifolds

**Object and questions.** A finite abstract simplicial complex `K` on `m` vertices with
`f`-vector and mod-2 homology `H_*(K; F_2)`; adversarial objectives: compute invariant
signatures efficiently, decide isomorphism/homeomorphism, or hide a marked subcomplex.

**Prior art (labels).** Lackenby 2021, arXiv `1604.00290v3` (`FULL-TEXT VERIFIED`,
Thms 1.1, 1.3, 1.5, 1.8; Cor. 1.2; Thm 1.4): Knottedness is in NP (unconditionally),
Classical knot genus and Thurston norm of a homology class are in NP, Knottedness in 3-manifolds
is in `NP ∩ coNP`; if unknot recognition/knottedness were NP-complete then `NP = coNP`.
Hass–Lagarias–Pippenger 1999 (`ABSTRACT VERIFIED`): UNKNOTTING PROBLEM ∈ NP, knot genus ∈ PSPACE.
Scott–Short 2014 (`ABSTRACT VERIFIED`): algorithms for homeomorphism of closed geometric
(hyperbolic and non-hyperbolic) 3-manifolds. Babai 2016 (`ABSTRACT VERIFIED`): GI/SI/CI in
quasipolynomial `exp((log n)^{O(1)})` time.

**Adversarial analysis.** Homology over a fixed field is rank computation on boundary matrices,
`O(m^3)` in the number of simplices; `f`-vector, Betti numbers, and degree sequences are
cheap invariants that separate most random toy complexes (§14, G2: 50/60 unique signatures).
Isomorphism of finite complexes reduces to colored GI (quasipolynomial upper bound, no known
NP-completeness). Lackenby's `NP ∩ coNP` results actively argue *against* NP-completeness of
unknot recognition, so a "topological hardness" foundation has neither an NP-hardness theorem
nor an average-case one-wayness theorem. Dyer–Frieze 1988 (`METADATA ONLY`, #P-hard volume of
a polyhedron) is a worst-case counting result, not an inversion problem.

**Disposition:** `REJECTED`.

### T3 — Nonlinear dynamical and symbolic systems: subshifts of finite type and feedback registers

**Object and questions.** A 0-1 SFT `X_A` defined by adjacency matrix `A` (edge shift);
conjugacy/flow equivalence and periodic-orbit invariants. A linear/nonlinear feedback shift
register over `F_2` generating a bit sequence from a hidden initial state.

**Prior art (labels).** Williams 1973, *Annals of Mathematics* 98(1) (`METADATA ONLY`):
foundational classification of SFTs via strong shift equivalence. Kim–Roush 1999, *Annals of
Mathematics* 149(2) (`METADATA ONLY`; preliminary ERA 1997 `METADATA ONLY`): the Williams
conjecture is false for irreducible subshifts. Massey 1969 (`METADATA ONLY`; Berlekamp–Massey
algorithm; mathematically verified by G3b implementation): shift-register synthesis from a
short output prefix.

**Adversarial analysis.** The zeta function `ζ_A(z) = 1/det(I − zA)` (equivalently periodic
point counts) and word-growth invariants are polynomial-time computable from `A`. G3a shows
that among 60 random 4×4 binary matrices (1770 pairs), 26 pairs share `det(I − zA)`, yet 22
of those pairs differ in length-4 word counts: cheap invariants eliminate most candidates, and
equality of `ζ` does **not** establish conjugacy (consistent with Williams/Kim–Roush complexity,
whose full theorems are not audited here). Linear-feedback components are recovered exactly
by Berlekamp–Massey in `O(k^2)` from `2k` bits (§14, G3b: 32 bits, linear complexity 8,
next 8 bits predicted exactly). Finite-state nonlinear maps over `F_2^k` have at most `2^k`
reachable states, so generic state recovery is `O(2^k)` classical / `O(2^{k/2})` ideal Grover
queries; no average-case hardness theorem is established for a samplable nonlinear family.

**Disposition:** `KNOWN PROBLEM / NOT ORIGINAL`.

### T4 — Information-theoretic reconstruction and inference

**Object and questions.** Reconstruct a secret or sparse signal from linear measurements under
exact threshold, sparse-noise, or bounded-noise models; distinguish *information-theoretic*
impossibility from *computational* intractability.

**Prior art (labels).** Shannon 1949 (`METADATA ONLY`): perfect secrecy requires key entropy at
least message entropy; an information-theoretic bound, not a computational one. Shamir 1979
(`ABSTRACT VERIFIED`): `(k,n)` threshold sharing, `k` shares reconstruct `D`, `k−1` shares
reveal no information. Candès–Tao 2006 (`METADATA ONLY`): near-optimal sparse recovery from
random projections under incoherence/restricted-isometry conditions. Viterbi 1967 (`METADATA
ONLY`) and Forney 1974 (`METADATA ONLY`): maximum-likelihood decoding of convolutional codes.
Blum–Kalai–Wasserman 2003 (`ABSTRACT VERIFIED`, LPN/noise-tolerant parity learning):
subexponential algorithm for learning parity with random classification noise, polynomial for
parities on `O(log n log log n)` bits; SQ-model separation.

**Adversarial analysis.** In exact threshold sharing there is no computational gap: below
threshold every candidate secret is equally likely (G4: exactly `p=101` consistent secrets in
200/200 trials); at threshold unique reconstruction is polynomial-time Lagrange interpolation
(200/200 exact). Sparse noisy linear reconstruction (LPN) is a **named, well-studied hard
problem** with a large cryptanalysis literature; re-labelling it cannot create novelty. The
information-theoretic section gives theorems (no gap to exploit), and the computational section
gives known problems (no originality, no reduction established here).

**Disposition:** `KNOWN PROBLEM / NOT ORIGINAL`.

### T5 — Discrete probability and stochastic processes

**Object and questions.** Finite Markov chain mixing, hidden Markov model (HMM) state
inference, and planted-structure recovery in random graphs.

**Prior art (labels).** Baum–Petrie 1966 (`METADATA ONLY`): statistical inference for
probabilistic functions of finite-state Markov chains (forward–backward lineage).
Viterbi 1967 (`METADATA ONLY`): maximum-likelihood state-path decoding. Jerrum–Sinclair 1989
(`ABSTRACT VERIFIED`): fully polynomial randomized approximation scheme for the permanent of
dense and almost-all sparse 0-1 matrices via a rapidly mixing Markov chain. Alon–Krivelevich–
Sudakov 1998 (`METADATA ONLY`): spectral/greedy finding of a large hidden clique in a random
graph.

**Adversarial analysis.** If the stochastic model is public, filtering and MAP sequence
recovery are polynomial-time dynamic programs in `O(L·S^2)` (G5b: exact ML agreement with
2^12 brute force, log-likelihood difference `0.0`). Mixing can be computed exactly for small
chains (G5a: `t_mix=3` at TV ≤ 1/4 on an 8-vertex lazy walk) and bounded by spectral gap
methods in broad classes; Jerrum–Sinclair shows rapid mixing is a *positive algorithmic*
tool, not a hardness source. Planted clique has a real information/computational gap
(G8b: greedy recovery 6/20 at `k=7` vs 20/20 at `k=11`, `n=24`), but it is a **known
conjectural problem**, not a new VECTOR-27 relation, and no reduction from it is established.

**Disposition:** `KNOWN PROBLEM / NOT ORIGINAL`.

### T6 — Justified combinations of T1, T4, and T5

**Object and questions.** Compose a finite-state transducer (T1) with a noisy channel
(T4/T5) and ask whether the joint hidden-state/initial-state problem is harder than either
component. This is the one composition territory explicitly requested for adversarial testing.

**Adversarial analysis.** Public inputs pin the deterministic transducer transitions, so the
only hidden degree of freedom in the joint MAP problem is the initial state `q_0 ∈ Q`.
A product-trellis Viterbi decoder runs in `O(L·Q·|Σ|)` and is **exact MAP** (§14, G6:
`dp_score − brute_force_MAP = 0.0`, full hidden-state recovery on `L=24`). Composition adds
a noise channel but does not create superadditive hardness: the likelihood decomposes along
the trellis (Markov property), which is exactly what makes message-passing polynomial.
A composition is only defensible if it *blocks* factorization of the likelihood; no such
coupling was constructed, and adding public observations can only leak more.

**Disposition:** `REJECTED`.

### T7 — Finite geometries, designs, and matroids

**Object and questions.** Recover a hidden relabelling of a finite incidence structure
(Steiner triple system / projective geometry) or solve a matroid-theoretic optimization problem.

**Prior art (labels).** Lovász 1980, *JCTA Series B* 28(2) (`METADATA ONLY`): matroid
matching and some applications (polynomial-time matroid matching for linear matroids).
Babai 2016 (`ABSTRACT VERIFIED`): quasipolynomial GI upper bound, which bounds
design/incidence-structure isomorphism via standard graph encodings.

**Adversarial analysis.** For the Fano plane `STS(7)`, a non-collinear quadrangle determines
all remaining points by `z = x + y` in `F_2^3`; all `4! = 24` quadrangle assignments extend to
canonical isomorphisms and brute force confirms `|Aut| = 168` (§14, G7). Thus the "hidden
permutation" of this finite geometry is recoverable in polynomial time. For general
`STS(v)` / strongly regular graphs, isomorphism is a GI-type problem (quasipolynomial upper
bound, no NP-completeness theorem). Lovász's polynomial matroid matching further shows that
several natural matroid optimization objectives are not hardness sources.

**Disposition:** `REJECTED`.

### T8 — Average-case constraint satisfaction and planted optimization

**Object and questions.** Random/planted `k`-SAT and planted clique: does a planted solution
remain computationally hidden at achievable toy or asymptotic density?

**Prior art (labels).** Friedgut 1999, *JAMS* 12(4) (`METADATA ONLY`): sharp thresholds for
graph properties and the `k`-SAT problem (existence of a sharp threshold, not a rigorous exact
constant for 3-SAT). Alon–Krivelevich–Sudakov 1998 (`METADATA ONLY`): finding a large hidden
clique via the spectrum. Impagliazzo–Levin 1990 (already recorded in `docs/PRIOR_ART.md` §14,
`METADATA ONLY`): average-case NP-completeness framework for self-reducible problems — relevant
because random `k`-SAT at density below threshold is typically easy, so worst-case NP-completeness
does not transfer.

**Adversarial analysis.** Planted 3-SAT at `n=12, m=30` (ratio 2.5) is solved by 6 DPLL
recursive calls (§14, G8a); the found assignment is not the planted one, confirming that
satisfiability is abundant below threshold (no unique planted witness to recover). Planted
clique at `n=24` shows the known greedy threshold effect (`k=7`: 6/20 exact recoveries;
`k=11`: 20/20). Both are established problem families with conjectural rather than proven
average-case hardness; no instance generator with a provable one-way/trapdoor gap was found.

**Disposition:** `KNOWN PROBLEM / NOT ORIGINAL`.

## 6. Foundations: what is actually well-defined

Every T1–T8 object is mathematically well-defined; none is an `INSUFFICIENT MATHEMATICAL
DEFINITION` case. The distinction is between *well-definedness* and *hardness*, which B3.6 keeps
strictly separate:

| Territory | Well-defined instance | Objective / relation | Well-defined? | Hardness status |
|---|---|---|---|---|
| T1 | DFA `(Q,Σ,δ,q_0,F)`; CA rule `f: Σ^{2r+1}→Σ` | Minimum consistent DFA; predecessor count/find | Yes | Worst-case inapproximability/undecidability known; average-case one-wayness absent |
| T2 | Finite simplicial complex `K`; knot diagram | Homology, isomorphism, homeomorphism | Yes | Polynomial invariants; GI/quasipoly; `NP ∩ coNP` for knottedness |
| T3 | Binary adjacency matrix `A`; FSR feedback `f` | SFT conjugacy/invariants; sequence prediction | Yes | Zeta invariant computable; BM linear recovery; generic `2^k` upper bound |
| T4 | Shares `{(x_i,y_i)}`; measurements `(a_i,b_i)` | Threshold secret; sparse/noisy recovery | Yes | Information-theoretic theorem or known LPN problem |
| T5 | Transition/emission matrices; random graph | MAP state path; mixing time; planted clique | Yes | Polynomial DP; rapid mixing results; known planted problem |
| T6 | Public transducer + BSC channel | Joint MAP hidden path | Yes | Exact polynomial trellis DP |
| T7 | STS / projective plane; matroid | Relabelling isomorphism; matroid matching | Yes | Canonical quadrangle recovery; quasipoly GI; polynomial matching |
| T8 | 3-CNF formula; graph with planted clique | Satisfying assignment; planted clique | Yes | Worst-case NP-complete; easy below threshold; conjectural planted hardness |

## 7. Prior-art table (new B3.6 primary sources)

Verification labels follow §4. Included are exact theorem/algorithm anchors and explicit
statements of **what each source does NOT establish**.

| # | Source (verified identifier) | Label | Exact theorem / algorithm used | Does NOT establish |
|---|---|---|---|---|
| P1 | Pitt & Warmuth, *J. ACM* 40(1), 95–142 (1993), DOI `10.1145/138027.138042` | `ABSTRACT VERIFIED` | For any constant `k`, no poly-time algorithm guarantees a consistent DFA with `< opt^k` states unless `P≠NP`; holds for binary alphabet, NFA/regex/grammar outputs | Does not lower-bound membership+equivalence-query learning or complete-prefix samples |
| P2 | Angluin, *Inform. Comput.* 75(2), 87–106 (1987), DOI `10.1016/0890-5401(87)90052-6` | `METADATA ONLY` | Active learning of regular sets from queries and counterexamples (L* lineage) | No cryptographic hardness or keyed one-wayness |
| P3 | Gold, *Inform. Comput.* 37(3), 302–320 (1978), DOI `10.1016/s0019-9958(78)90562-4` | `METADATA ONLY` | Complexity of automaton identification from given data | No average-case hardness for samplable hidden-state families |
| P4 | Moore, *Phys. Rev. Lett.* 64(20), 2354–2357 (1990), DOI `10.1103/physrevlett.64.2354` | `METADATA ONLY` | Unpredictability and undecidability in dynamical systems | No finite-key cryptographic one-wayness |
| P5 | Voorhees, *Commun. Math. Phys.* 117(3), 431–439 (1988), DOI `10.1007/bf01223374` | `METADATA ONLY` | Predecessor states for certain CA evolutions | No general polynomial predecessor algorithm for 2D CA; no hardness theorem |
| P6 | Lackenby, arXiv `1604.00290v3` (2021), DOI `10.48550/arXiv.1604.00290` | `FULL-TEXT VERIFIED` | Thm 1.1 Knottedness ∈ NP; Thm 1.3 Classical knot genus ∈ NP; Thm 1.5 Thurston norm ∈ NP; Thm 1.8 Knottedness in 3-manifolds ∈ `NP ∩ coNP`; Cor. 1.2 NP-completeness ⇒ `NP=coNP`; Thm 1.4 conditional barrier for general 3-manifold genus | Does not show unknot recognition ∈ P, nor NP-completeness (argues against it), nor cryptographic hardness |
| P7 | Hass–Lagarias–Pippenger, *J. ACM* 46(2), 185–211 (1999), DOI `10.1145/301970.301971` | `ABSTRACT VERIFIED` | UNKNOTTING PROBLEM ∈ NP; SPLITTING ∈ NP; knot genus ∈ PSPACE; exponential deterministic bounds | No NP-completeness or average-case hardness |
| P8 | Scott & Short, *Algebr. Geom. Topol.* 14(4), 2431–2444 (2014), DOI `10.2140/agt.2014.14.2431`, arXiv `1211.0264v2` | `ABSTRACT VERIFIED` | Geometric approach to deciding homeomorphism of closed hyperbolic 3-manifolds; algebraic approach for geometric non-hyperbolic 3-manifolds | Does not settle arbitrary manifolds or yield a one-way function |
| P9 | Babai, STOC '16, DOI `10.1145/2897518.2897542`, arXiv `1512.03547` | `ABSTRACT VERIFIED` | GI, String Isomorphism, Coset Intersection in `exp((log n)^{O(1)})` time | Does not prove GI ∈ P, GI ∉ P, or cryptographic hardness |
| P10 | Williams, *Ann. of Math.* 98(1), 120 (1973), DOI `10.2307/1970908` | `METADATA ONLY` | Classification of subshifts of finite type (strong shift equivalence framework) | Full theorem statements not text-audited; no cryptographic claim |
| P11 | Kim & Roush, *Ann. of Math.* 149(2), 545 (1999), DOI `10.2307/120975`; ERA 3(16), 105–109 (1997), DOI `10.1090/s1079-6762-97-00032-2` | `METADATA ONLY` | The Williams conjecture is false for irreducible subshifts | No decidability/hardness implication asserted here |
| P12 | Massey, *IEEE Trans. IT* 15(1), 122–127 (1969), DOI `10.1109/TIT.1969.1054260` | `METADATA ONLY` | Shift-register synthesis and BCH decoding (Berlekamp–Massey) | Does not break nonlinear feedback registers; no one-wayness theorem |
| P13 | Shannon, *BSTJ* 28(4), 656–715 (1949), DOI `10.1002/j.1538-7305.1949.tb00928.x` | `METADATA ONLY` | Communication theory of secrecy systems; perfect-secrecy entropy bound | Information-theoretic only; no computational hardness |
| P14 | Shamir, *CACM* 22(11), 612–613 (1979), DOI `10.1145/359168.359176` | `ABSTRACT VERIFIED` | `(k,n)` secret sharing: any `k` shares reconstruct, `k−1` reveal no information | No computational one-wayness beyond the threshold |
| P15 | Candès & Tao, *IEEE Trans. IT* 52(12), 5406–5425 (2006), DOI `10.1109/tit.2006.885507` | `METADATA ONLY` | Near-optimal sparse recovery from random projections | Assumes incoherence/RIP; no cryptographic trapdoor |
| P16 | Viterbi, *IEEE Trans. IT* 13(2), 260–269 (1967), DOI `10.1109/TIT.1967.1054010`; Forney, *Inform. Control* 25(3), 222–266 (1974), DOI `10.1016/s0019-9958(74)90870-5` | `METADATA ONLY` | ML decoding of convolutional codes / Viterbi algorithm | Does not imply hardness of hidden-state inference with public model |
| P17 | Blum–Kalai–Wasserman, *J. ACM* 50(4), 506–519 (2003), DOI `10.1145/792538.792543` | `ABSTRACT VERIFIED` | Subexponential noise-tolerant parity learning; poly-time for `O(log n log log n)` relevant bits; SQ separation | Does not prove LPN hardness at cryptographic dimensions |
| P18 | Baum & Petrie, *Ann. Math. Statist.* 37(6), 1554–1563 (1966), DOI `10.1214/aoms/1177699147` | `METADATA ONLY` | Statistical inference for probabilistic functions of finite-state Markov chains | No hardness result; polynomial-time inference lineage |
| P19 | Jerrum & Sinclair, *SIAM J. Comput.* 18(6), 1149–1178 (1989), DOI `10.1137/0218077` | `ABSTRACT VERIFIED` | FPRAS for permanent of dense and almost-all sparse 0-1 matrices via rapidly mixing matchings chain | Not an FPRAS for all matrices; rapid mixing is an algorithmic, not hardness, property |
| P20 | Alon–Krivelevich–Sudakov, *Random Structures & Algorithms* 13(3–4), 457–466 (1998), DOI `10.1002/(sici)1098-2418(199810/12)13:3/4<457::aid-rsa14>3.0.co;2-w` | `METADATA ONLY` | Finding a large hidden clique in a random graph (spectral/greedy) | Does not settle planted-clique hardness above the algorithmic threshold |
| P21 | Friedgut, *JAMS* 12(4), 1017–1054 (1999), DOI `10.1090/s0894-0347-99-00305-7` | `METADATA ONLY` | Sharp thresholds of graph properties and the `k`-SAT problem | Does not give the exact 3-SAT threshold or average-case hardness |
| P22 | Lovász, *JCTA Ser. B* 28(2), 208–236 (1980), DOI `10.1016/0095-8956(80)90066-0` | `METADATA ONLY` | Matroid matching and some applications | Does not make general matroid isomorphism or all matroid optimization hard |
| P23 | Dyer & Frieze, *SIAM J. Comput.* 17(5), 967–974 (1988), DOI `10.1137/0217060` | `METADATA ONLY` | #P-hardness of computing the volume of a polyhedron | Worst-case counting hardness; no cryptographic one-wayness |
| P24 | Lead on 2D CA predecessor NP-completeness (initial recall) | `NOT VERIFIED` | Excluded: bibliographic lookup did not confirm the recalled authors/title/DOI | **Used as evidence nowhere** |

Reused anchors from B3.3/B3.4 (not re-audited here): Grochow–Qiao–Tang 2022 and
Li–Li–Qiao–Tao–Wang 2026 (`FULL-TEXT VERIFIED`, B3.4), Impagliazzo–Levin 1990 (`METADATA ONLY`,
B3.4), Grover 1996 / Shor 1997 (`METADATA ONLY`, B3.0).

## 8. Algorithms: constructive and adversarial procedures identified

| Algorithm | Territory | Input / objective | Identified cost (unit-cost model) | Status |
|---|---|---|---|---|
| Observation-table hypothesis construction (membership queries) | T1 | Rows `R`, columns `E` of words ≤ `t` | `O((2^{t+1})^2)` queries; `O(|R||E|)` table work | Implemented G1a |
| de Bruijn closed-walk predecessor DP | T1 | Radius `r`, cyclic width `W`, target `y` | `O(W · |Σ|^{2r+1})` | Implemented G1b |
| Mod-2 boundary-rank homology | T2 | Complex with `f_1, f_2` | `O((f_1+f_2)^3)` bit ops | Implemented G2 |
| Zeta denominator `det(I − zA)` expansion + word counts | T3 | `n×n` 0-1 matrix | `O(n! · n)` for naive minor expansion (toy only) | Implemented G3a |
| Berlekamp–Massey over `F_2` | T3 | `2k` output bits | `O(k^2)` field ops | Implemented G3b |
| Lagrange interpolation at 0 | T4 | `k` shares over `F_p` | `O(k^2)` field ops | Implemented G4 |
| Exact lazy-walk distribution iteration | T5 | `P^t` on `n` vertices | `O(t n^2)` rational ops | Implemented G5a |
| Viterbi DP (HMM / product trellis) | T5, T6 | `L` observations, `S` or `Q` states | `O(L·S^2)` or `O(L·Q·|Σ|)` | Implemented G5b, G6 |
| Fano quadrangle canonical labelling | T7 | `STS(7)` block set | `O(7^4)` (constant at `v=7`) | Implemented G7 |
| DPLL with unit propagation | T8 | `m` clauses, `n` variables | Exponential worst case; 6 calls at toy `n=12,m=30` | Implemented G8a |
| Greedy degree planted-clique recovery | T8 | `G(n,1/2)` + clique `K_k` | `O(n^2)` | Implemented G8b |

These are known/standard algorithms used **adversarially**. No algorithm here is presented as a
VECTOR-27 invention. The exhaustive automorphism count in G7 (`7! = 5040` permutations) is a
toy verification, not a scalable algorithm.

## 9. Candidate formulations (A–F specification) — considered and not promoted

No direction met the burden for a `PROVISIONAL RESEARCH CANDIDATE`. For completeness and
discipline, the two closest attempts are written out in the required six-component form and
then rejected. **No candidate ID is assigned; no registry entry is created.**

### Formulation X (T4/T5 intersection): noisy hidden-state reconstruction with sparse errors

- **A Domain:** `(A, B, π)` public finite-state Markov chain with hidden states `s_t ∈ S`,
  binary emissions observed through a binary symmetric channel with error rate `ε`, plus a
  secret initial-state index `q_0 ∈ Q`.
- **B Generation process:** sample `q_0 ← Q`, `s_0 ← π`, evolve Markov chain and channel for
  `L` steps; public `(u_t, ỹ_t)`, hidden `(q_0, s_{0..L})`.
- **C Adversarial objective:** recover `q_0` or the MAP hidden path from public transcript.
- **D Success condition:** exact recovery of `q_0` with probability non-negligibly above `1/|Q|`.
- **E Hardness hypothesis:** "joint sparse-error hidden-state inversion is hard."
- **F Known reductions / relationships:** none established; type = search/MAP estimation;
  assumptions = public model, i.i.d. channel noise, known `ε`; efficiency = polynomial honest
  generation; distribution preservation = not demonstrated; status = **conjecture, refuted at
  toy scale by explicit algorithm**.
- **Why rejected:** likelihood factorizes along the product trellis; Viterbi is exact MAP in
  `O(L·Q·|Σ|)` (G6: `dp = brute-force MAP`, 100% state agreement at `L=24`). Public observations
  do not create a computational gap. **Classification: `REJECTED`.**

### Formulation Y (T3/T8 intersection): hidden-grading nonlinear finite-state evolution over `F_2`

- **A Domain:** finite-state map `f: F_2^k → F_2^k` with secret nonlinear feedback and public
  iterated outputs `f^i(x_0)` for `i=0..T`.
- **B Generation process:** sample secret `x_0` and feedback rule from a claimed sparse family;
  output first `T` states.
- **C Adversarial objective:** recover `x_0` or the feedback rule.
- **D Success condition:** recover a consistent `(x_0, f)` or a colliding pair.
- **E Hardness hypothesis:** "nonlinear finite-state iteration is one-way."
- **F Known reductions / relationships:** none established; type = functional-graph inversion;
  assumptions = sparse feedback family, public iteration outputs; efficiency = polynomial
  honest iteration; distribution preservation = unproven; status = **conjecture, refuted by
  structural bounds**.
- **Why rejected:** generic upper bound `O(2^k)` state recovery (ideal Grover `O(2^{k/2})`
  queries); linear components exposed by Berlekamp–Massey in `O(k^2)` (G3b); a `2^k`-size
  finite domain cannot support a novel hardness assumption without an average-case theorem.
  Moreover the "hidden grading / sparse map" motif is too close to rejected MF03 and is not
  revived or renamed into `MF04`. **Classification: `REJECTED`.**

## 10. Definitions used

- **Observation table (T1):** finite row set `R` and column set `E` of words over `Σ`, with
  membership labels `T(r·e) ∈ {0,1}`; row signatures `sig(r) = (T(r·e))_{e∈E}` define
  Myhill–Nerode classes on `R`.
- **Radius-`r` CA (T1):** `G: Σ^W → Σ^W`, `(Gx)_i = f(x_{i-r}, …, x_{i+r})` with cyclic
  indices; order-`2r` de Bruijn graph vertices are `Σ^{2r}` windows, edges append one symbol
  and carry the local-rule output.
- **Mod-2 homology (T2):** boundary maps `∂_1: C_1→C_0`, `∂_2: C_2→C_1` over `F_2`;
  `β_0 = f_0 − rank ∂_1`, `β_1 = (f_1 − rank ∂_1) − rank ∂_2`, `β_2 = f_2 − rank ∂_2`;
  Euler identity `β_0 − β_1 + β_2 = f_0 − f_1 + f_2`.
- **SFT zeta function (T3):** `ζ_A(z) = 1/det(I − zA)`, whose logarithmic derivative encodes
  `tr(A^k)`, the number of period-`k` points of the edge shift.
- **Berlekamp–Massey (T3):** given `s_0..s_{2k−1} ∈ F_2`, computes minimal connection polynomial
  `C(z)` with `s_n + Σ_{i=1}^{deg C} C_i s_{n−i} = 0`.
- **`(k,n)` threshold sharing (T4):** polynomial `f ∈ F_p[X]` of degree `< k`, `f(0)=s`,
  shares `(x_i, f(x_i))` for distinct nonzero `x_i`.
- **HMM / product trellis (T5, T6):** hidden states with transition/emission probabilities;
  MAP path `argmax_{s_{0..L}} Π_t P(s_t|s_{t−1})P(y_t|s_t)`, computed by Viterbi recursion.
- **STS(7) / Fano plane (T7):** 7 points, 7 triples such that every pair lies in exactly one
  triple; isomorphic to nonzero vectors of `F_2^3` with `{x,y,x+y}` lines; `|Aut| = 168`.
- **Planted CSP (T8):** random `k`-CNF conditioned on a planted satisfying assignment, or
  `G(n,1/2)` with a `K_k` added on a random vertex subset.

## 11. Adversarial attacks: synthesized ledger

| ID | Territory | Attack | Mathematical basis | Toy verification (§14) | Asymptotic implication (identified algorithm only) |
|---|---|---|---|---|---|
| A1 | T1 | Complete-table Myhill–Nerode / observation-table learning | All rows share suffix columns; finite-state congruence | G1a: exact 6-state recovery from 8191 membership queries | Polynomial in `|R||E|` on complete-table access |
| A2 | T1 | de Bruijn closed-walk predecessor count | Local rule = labelled edges; cyclic configs = closed walks | G1b: 20/20 exact vs brute force `2^10` | `O(W·|Σ|^{2r+1})`, poly in `W` for fixed `r` |
| A3 | T2 | Polynomial homology + cheap invariant filter | Gaussian elimination over `F_2` | G2: 50/60 unique signatures; Euler 60/60 | `O((f_1+f_2)^3)` |
| A4 | T2 | GI/topology upper bounds and `NP∩coNP` barrier | Babai quasipoly; Lackenby Cor. 1.2 | Literature only (P6, P7, P8, P9) | No NP-hardness theorem; no one-wayness |
| A5 | T3 | Zeta/word-count invariant filter | `det(I−zA)` and `A^ℓ` polynomial-time | G3a: 1744/1770 pairs eliminated by `det`; 22/26 remaining separated by length-4 word counts | `O(n^3)` determinant |
| A6 | T3 | Berlekamp–Massey linear-component recovery + finite-domain bound | Minimal LFSR synthesis; `|F_2^k| = 2^k` | G3b: linear complexity 8, 8/8 future bits exact | `O(k^2)` classical |
| A7 | T4 | Threshold Lagrange interpolation / uniform below-threshold ambiguity | Polynomial interpolation; Shannon entropy | G4: 200/200 exact at `k`; 200/200 × 101 consistent secrets at `k−1` | `O(k^2)`; no computational gap |
| A8 | T5 | Exact Markov iteration / Viterbi ML decoding | Matrix powers; dynamic programming | G5a (`t_mix=3`); G5b (exact ML vs `2^12` brute force) | `O(t n^2)`, `O(L S^2)` |
| A9 | T6 | Product-trellis exact MAP | Likelihood factorization along observed inputs | G6: exact MAP at `L=10`; 100% agreement at `L=24` | `O(L·Q·|Σ|)` |
| A10 | T7 | Quadrangle canonical labelling; matroid/GI upper bounds | `F_2^3` collinearity `x+y+z=0` | G7: 24/24 quadrangle extensions; `|Aut|=168` | Polynomial at `v=7`; quasipoly GI for general designs |
| A11 | T8 | DPLL below threshold; greedy spectral-like clique search | Abundant satisfying assignments; degree concentration | G8a: 6 DPLL calls; G8b: 6/20 (`k=7`) vs 20/20 (`k=11`) | Worst-case exponential; no average-case hardness theorem |

**Attacks not mounted / explicitly out of scope:** no scalable cryptanalysis of LPN, planted
clique, general STS isomorphism, or general SFT conjugacy is claimed or implemented, and no
security parameter is selected. Their status in §15 rests on **prior-art classification**, not
on toy attack success.

## 12. Reductions and relationships

Edge labels (B3.5 convention): `PROVEN REDUCTION` (explicit constructive map),
`TOY VERIFICATION` (finite check of a stated identity), `CONJECTURE` (unproven hardness),
`INFORMAL SIMILARITY` (shared attack surface without a reduction).

```text
T1 (DFA/CA evolution) --[TOY VERIFICATION: A1/A2]--> polynomial recovery / counting
T1 --[INFORMAL SIMILARITY: P1 vs P2/P3]--> worst-case sample hardness != active learnability
T2 (simplicial complexes) --[PROVEN REDUCTION: graph encoding]--> GI (P9, quasipoly)
T2 (knots/3-manifolds) --[INFORMAL SIMILARITY / BARRIER: P6 Cor.1.2]--> NP-complete => NP=coNP
T3 (SFT) --[INFORMAL SIMILARITY: P10/P11]--> SSE/conjugacy complexity (no reduction claimed)
T3 (linear FSR) --[TOY VERIFICATION: A6]--> Berlekamp-Massey (P12)
T4 (exact sharing) --[PROVEN: P13/P14]--> information-theoretic threshold (not computational)
T4 (sparse noisy linear) --[INFORMAL SIMILARITY / KNOWN PROBLEM: P17]--> LPN
T5 (public HMM) --[PROVEN ALGORITHM: P16/P18]--> polynomial MAP / filtering (A8)
T5/T8 (planted clique) --[INFORMAL SIMILARITY / KNOWN PROBLEM: P20]--> conjectural gap
T6 (T1 + T4/T5) --[TOY VERIFICATION: A9]--> polynomial product-trellis MAP
T7 (STS(7)) --[TOY VERIFICATION: A10]--> polynomial canonical labelling
T7 (general designs/matroids) --[PROVEN REDUCTION: graph encoding]--> GI; Lovasz poly matching (P22)
T8 (random 3-SAT) --[INFORMAL SIMILARITY: P21, B3.4 Impagliazzo-Levin]--> worst-case != average-case

MF01/MF02/MF03 (B3.5, REJECTED) --[DISJOINT OBJECT/ATTACHMENT]--> T1-T8
(no cross-candidate reduction from any standard hard problem established for any direction)
```

**Important negative result:** no reduction *from* NP-complete, SIVP/LWE, LPN, planted clique,
or GI *to* any samplable T1–T8 key-generation family is established. Relationships above are
either polynomial attacks (upper bounds) or known-problem overlaps, never hardness transfers.

## 13. Classical and quantum complexity assessment

| Dimension | T1 | T2 | T3 | T4 | T5 | T6 | T7 | T8 |
|---|---|---|---|---|---|---|---|---|
| Worst-case status | P ≠ NP inapproximability for sample DFA (P1); undecidability in unbounded systems (P4) | Homology P; GI quasipoly; knottedness `NP∩coNP` | SFT classification nontrivial (P10/P11); FSR generic `2^k` | LPN conjectured hard; exact sharing poly | HMM MAP P; mixing chain-dependent | MAP P | STS(7) P; GI quasipoly | SAT NP-complete; planted clique conjectural |
| Average-case over natural sampler | Complete-prefix samples poly; incomplete-sample hardness is worst-case | Cheap invariants separate most random complexes | Zeta filter + BM; no one-way sampler | Below threshold info-theoretic; noisy = known LPN | Public-model inference poly | Poly exact MAP | Canonical at `v=7`; GI-type generally | Easy below threshold; known planted gap |
| Ideal quantum | Grover `O(2^{k/2})` on finite-state search; no circuit-level analysis | No Shor-style structure identified; no resistance claim | Grover on `2^k` states | Grover on secret search; no resistance claim | Amplitude amplification possible on search subtasks; no resistance claim | Same as T5/T6 components | Grover on relabelling search; no resistance claim | Grover on CSP search; no resistance claim |
| Primitive suitability | None | None | None | None | None | None | None | None |

**Quantum discipline:** all quantum entries are idealized query-count remarks only. No fault-tolerant
circuit, oracle construction, error budget, or lower bound is established, and **no direction is
claimed quantum-resistant**.

## 14. Experiments: exact reproduction record

**Environment:** Python `3.12.3` (stdlib only: `random`, `itertools`, `fractions`, `collections`,
`math`); no third-party dependencies.  
**Command:** `python3 docs/research/b36_territory_checks.py`  
**Script:** `docs/research/b36_territory_checks.py` (`SEED_BASE = 360000`; per-check seeds below).  
**Overall result:** `checks_passed: 12/12`. Each check prints its parameters, seed-derived output,
and explicit assertions; `expected = actual` in all rows. All failures during development were
implementation defects in the check script (DFA block normalization, mod-2 boundary indexing,
Cramer-sign in G4, brute-force input-fixing in G6, Fano quadrangle choice in G7, partial DPLL
assignment in G8a, greedy threshold in G8b), now corrected; no mathematical claim was changed to
fit an output.

| Check (territory, seed) | Hypothesis / question | Parameters and procedure | Expected / actual | Limitations |
|---|---|---|---|---|
| G1a (T1, 360101) | Complete-prefix membership queries reveal the minimal consistent DFA | Random reachable & minimal 6-state binary DFA; rows/cols all words ≤ 6 (127 each), 8191 membership labels; observation-table signatures | Expected exact 6-state hypothesis; **actual** `hypothesis_states_recovered=6`, `all_hidden_states_separated=True`, `core_transitions_and_acceptance_exact=True`, `table_samples_consistent=True` | Active complete-table access only; Pitt–Warmuth adversarial samples not addressed |
| G1b (T1, 360102) | de Bruijn closed-walk DP counts radius-1 cyclic CA predecessors exactly | `W=10`, binary alphabet, random rule (8 bits), 20 random targets; DP vs brute force over `2^10=1024` states | Expected 20/20 exact; **actual** `exact_matches=20`, `mean_predecessors=1.2`, `surjective_targets=8` | Fixed radius `r=1`, `W=10`; no 2D CA claim |
| G2 (T2, 360201) | Homology and cheap invariants are polynomial and separating | `m=7`, 60 random complexes (`p_edge=0.5`, `p_tri=0.25` conditioned on edges); mod-2 boundary ranks; signature `(f1,f2,β0,β1,β2,sorted degrees)` | Expected Euler identity on all; **actual** `euler_identity_holds=60`, `unique_invariant_signatures=50`, `distinct_signatures=55`, `signature_collision_count=10` | Toy `m=7`; collision rate not extrapolated |
| G3a (T3, 360301) | `det(I−zA)` eliminates most SFT pairs but is not a conjugacy invariant | 60 random 4×4 binary matrices (1770 pairs); exact integer determinant polynomial; length-4 word counts from `A^4`; trace identity checked | Expected separation and `ζ`-non-completeness; **actual** `pairs_with_equal_det_I_minus_zA=26`, `equal_zeta_but_different_length4_wordcounts=22`, `trace_identity_checked=True` | Toy `n=4`; no conjugacy decision procedure |
| G3b (T3, 360302) | Berlekamp–Massey recovers linear feedback from `4k` bits | `k=8`, random nonzero taps/state, 32 output bits; BM over `F_2`; predict next 8 bits | Expected linear complexity 8 & exact prediction; **actual** `berlekamp_massey_linear_complexity=8`, `next_k_bits_predicted_exactly=True` | Linear component only; no nonlinear FSR cryptanalysis |
| G4 (T4, 360401) | Shamir threshold: unique poly-time reconstruction at `k`, uniform ambiguity at `k−1` | `p=101`, `(k,n)=(3,5)`, 200 trials; Lagrange at 0; enumerate all `p` candidate secrets for 2 shares | Expected 200/200 both; **actual** `exact_k_share_reconstructions=200`, `trials_with_exactly_p_consistent_secrets_below_threshold=200` | Exact shares only; no noisy/LPN experiment |
| G5a (T5, 360501) | Lazy random walk on connected graph mixes rapidly (exact TV) | `n=8`, 13 edges, lazy walk; exact `Fraction` iteration to `t=40`, stationary `π(v)=deg(v)/2|E|` | Expected monotone non-increasing TV; **actual** `t_mix_tv_le_1_4=3`, `TV_at_t20=0.000793`, `monotone_TV=True` | Toy graph; no general mixing bound inferred |
| G5b (T5, 360502) | Viterbi equals exact HML path likelihood | 2-state HMM (`A=[[.9,.1],[.2,.8]]`, `B=[[.8,.2],[.2,.8]]`); `L=12` brute force over `2^12`; `L=40` DP scaling | Expected `diff=0.0`; **actual** `dp_equals_brute_force_ML=True`, `ML_loglik_diff=0.0`, `ML_state_agreement_with_true_path=0.95` | Agreement with true path is descriptive, not a security metric |
| G6 (T6, 360601) | Product-trellis MAP is exact for transducer + BSC | 3-state random transducer, `ε=0.1`; `L=10` brute force over `Q=3` initial states with public inputs; `L=24` DP | Expected exact MAP; **actual** `dp_equals_brute_force_MAP=True`, `MAP_loglik_diff=0.0`, `MAP_state_agreement=1.0` | Public inputs; non-observable/secret-input variant not tested |
| G7 (T7, 360701) | Fano plane relabelling admits polynomial canonical labelling | 7 points / 7 triples; random relabelling; choose non-collinear quadrangle, extend via `z=x+y`; brute force `7!` permutations for `|Aut|` | Expected 24 quadrangle extensions & `|Aut|=168`; **actual** `quadrangle_extensions_to_full_isomorphism=24`, `automorphisms=168` | Unique at `v=7`; no general STS(v) claim |
| G8a (T8, 360801) | Planted 3-SAT below threshold is solved by elementary DPLL | `n=12`, `m=30` (ratio 2.5), random planted assignment, unit propagation | Expected SAT found quickly; **actual** `satisfiable_found=True`, `dpll_calls=6`, `assigned_variables=9`, `equals_planted_assignment=False` | Toy density; not a threshold estimate |
| G8b (T8, 360802..360821) | Greedy degree recovery of planted clique shows threshold behavior | `n=24`, `p=1/2`, 20 seeds each for `k=7` and `k=11`; greedy highest residual degree | Expected failure at low `k`, success at high `k`; **actual** `greedy_exact_recovery_k7=6`, `greedy_exact_recovery_k11=20` | Single heuristic; not a hardness proof |

## 15. Classification (exactly one status per direction)

| Direction | Territory | Classification | Decisive basis |
|---|---|---|---|
| T1 | Dynamical systems / discrete evolution (DFA, 1D CA) | `KNOWN PROBLEM / NOT ORIGINAL` | P1–P5; Pitt–Warmuth sample inapproximability, Angluin/Gold active identification; bounded-radius de Bruijn predecessor DP (G1a/G1b) |
| T2 | Combinatorial topology / discrete geometry | `REJECTED` | P6 (FULL-TEXT: Thms 1.1/1.3/1.5/1.8, Cor. 1.2), P7, P8, P9; polynomial homology and invariants (G2), GI quasipoly, `NP∩coNP` barrier |
| T3 | Nonlinear dynamical / symbolic systems | `KNOWN PROBLEM / NOT ORIGINAL` | P10–P12; Williams/Kim–Roush symbolic-dynamics lineage, Berlekamp–Massey linear-component recovery (G3a/G3b), generic `2^k` finite-state bound |
| T4 | Information-theoretic reconstruction | `KNOWN PROBLEM / NOT ORIGINAL` | P13–P17; Shannon/Shamir information-theoretic boundary (G4: no gap), Candès–Tao sparse recovery, LPN known problem |
| T5 | Discrete probability / stochastic processes | `KNOWN PROBLEM / NOT ORIGINAL` | P18–P20; Baum–Petrie/Viterbi polynomial inference (G5a/G5b), Jerrum–Sinclair rapid mixing, planted clique known problem |
| T6 | Justified combinations (T1 × T4/T5) | `REJECTED` | Exact product-trellis MAP in `O(L·Q·|Σ|)` (G6); Markov likelihood factorization blocks superadditive hardness |
| T7 | Finite geometries / designs / matroids | `REJECTED` | P9, P22; Fano quadrangle canonical labelling (G7), general design isomorphism GI-type, Lovász polynomial matroid matching |
| T8 | Average-case CSP / planted optimization | `KNOWN PROBLEM / NOT ORIGINAL` | P20, P21, B3.4 Impagliazzo–Levin; easy below 3-SAT threshold (G8a), planted clique known conjectural problem (G8b) |

**Aggregate:** `KNOWN PROBLEM / NOT ORIGINAL` = 6; `REJECTED` = 2;
`INSUFFICIENT MATHEMATICAL DEFINITION` = 0; `INSUFFICIENT PRIOR-ART COVERAGE` = 0;
`UNRESOLVED` = 0 (as a direction classification; open mathematical questions are isolated in §17
as non-candidates); `PROVISIONAL RESEARCH CANDIDATE` = 0; `NOT INVESTIGATED` = 0.

**No viable foundation conclusion.** There is no defensible basis in T1–T8 for a `V27-MF04`,
for promoting C02/C03/C04-C, or for instantiating a KEM or signature.

## 16. Rejected directions and reasons

1. **T2 (combinatorial topology) as a hardness foundation** — `REJECTED`: cheap polynomial
   invariants, GI quasipolynomial upper bound, and Lackenby's `NP ∩ coNP` result that makes
   NP-completeness unlikely.
2. **T6 (finite-state transducer + noisy channel composition)** — `REJECTED`: exact polynomial
   product-trellis MAP; composition leaks rather than hides.
3. **T7 (Fano/design isomorphism and matroid optimization)** — `REJECTED`: canonical quadrangle
   recovery at `v=7`; GI-type general case; Lovász polynomial matroid matching.
4. **Formulation X (§9)** — `REJECTED`: Viterbi exact MAP breaks the claimed hardness.
5. **Formulation Y (§9)** — `REJECTED`: `O(2^k)` finite-domain upper bound + BM linear recovery;
   also too close to rejected MF03 (no `MF04` revival).
6. **T1-poly sub-direction (complete-prefix DFA learning, fixed-radius 1D CA predecessor)** —
   `REJECTED` as a primitive: explicit polynomial algorithms (G1a/G1b).
7. **T1-worst-case sub-direction (Pitt–Warmuth minimum consistent DFA)** —
   `KNOWN PROBLEM / NOT ORIGINAL`, not a candidate: worst-case `P ≠ NP` inapproximability
   does not supply a samplable one-way family or a trapdoor.
8. **`V27-MF04`** — **NOT CREATED**: no distinct, well-defined, attack-surviving direction exists.

## 17. Uncertainties and unverified leads

- **P24 (`NOT VERIFIED`):** an initial lead on NP-completeness of the predecessor problem for
  2D cellular automata could not be confirmed by available Crossref/arXiv lookups. It is
  **excluded from all evidence**. T1's positive de Bruijn result is limited to fixed-radius 1D
  cyclic CA and does not contradict any 2D result.
- **Open mathematical questions (not candidates, `UNRESOLVED` only as mathematical questions):**
  exact complexity of SFT conjugacy and strong/shift equivalence at scale (P10/P11, full texts
  not audited); whether unknot recognition is in P (P6 shows `NP∩coNP`); average-case hardness
  of LPN at cryptographic parameters (P17 gives positive algorithms for restricted regimes);
  planted-clique hardness above the spectral/greedy threshold (P20); GI ∈ P? (P9).
  **None of these is promoted to a VECTOR-27 direction**: an open mathematical problem is not
  automatically a cryptographic assumption, and no reduction or sampler exists here.
- **Full-text vs abstract depth:** only P6 (Lackenby 2021) was full-text verified in B3.6;
  P1, P7, P8, P9, P14, P17, P19 are `ABSTRACT VERIFIED`; P2–P5, P10–P13, P15, P16, P18,
  P20–P23 are `METADATA ONLY`. Theorem details of metadata-only sources are used only at the
  level supported by their titles/standard statements, never as new mathematical claims.
- **No systematic survey:** eight territories are a bounded exploration, not an exhaustive map
  of mathematics; a future batch may investigate other areas, but not by reparameterizing T1–T8
  or MF01–MF03.

## 18. Limitations of this investigation

- All computational checks are **toy**: `W=10`, `m=7`, `n=4/8/12/24`, `p=101`, `Q=3`, `7!`
  brute force. No check is a benchmark or a security estimate; success or failure at these
  sizes does not extrapolate to cryptographic parameters.
- Several prior-art anchors are metadata/abstract-only; full-text audits of P10/P11 (SFT),
  P17 (LPN), P20 (planted clique), P22 (matroid matching), and modern cryptanalysis of
  code/lattice/MQ/noncommutative families remain open.
- No reduction from any standard hard problem to any B3.6 direction was attempted at
  cryptographic scale; none is claimed.
- No quantum circuit/resource analysis was performed; all quantum statements are idealized
  query remarks.
- No candidate generator, sampler-distinguisher calibration, KEM, signature, or failure-behavior
  test was written, because no direction reached the candidate gate.

## 19. Recommendations for B3.7

1. **Do not instantiate a primitive, KEM, or signature.** Keep `kem_status` and
   `signature_status` at `not_instantiated` and keep all C01–C04 classifications unchanged.
2. **Do not create `V27-MF04` from T1–T8.** The negative result is the deliverable; reviving
   MF01–MF03 or renaming a known problem would violate B3.5/B3.6 evidence standards.
3. **If B3.7 continues mathematical discovery**, require a *new* territory with (a) an explicit
   samplable key/secret distribution, (b) a stated average-case hardness hypothesis with at
   least one non-trivial reduction or a well-studied assumption, (c) full-text primary-source
   prior-art audit before any candidate label, and (d) an adversarial attack campaign that
   explicitly tries and fails before provisional status. Absent all four, record `UNRESOLVED`
   or `REJECTED` rather than promoting.
4. **Prioritize full-text gaps** surfaced here and in B3.3–B3.5 (SFT/SSE, LPN, planted CSP,
   design isomorphism, noncommutative cryptanalysis) only as *prior-art closure*, not as
   candidate generation.
5. **Maintain the verification gate:** any future Rust change must be justified by a concrete
   defect in `vector27-verify` or a promoted candidate; none exists at B3.6.

## 20. Baseline preservation, verification summary, and evidence ledger

**Files added by B3.6:** this report; `docs/research/b36_territory_checks.py`; a new B3.6 section
in `docs/PRIOR_ART.md`. All other tracked files, including the registry, manifest, attack
templates, requirements, Rust sources, C01–C04 records, and B3.1–B3.5 reports, are unchanged.

**Four required cargo checks** (executed on the final tree; `PATH="/root/.cargo/bin:$PATH"`):

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS (no output, exit 0) |
| `cargo test --workspace --no-fail-fast` | PASS (57 unit/property tests, 0 failed, 0 ignored; 0 doc-tests) |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS (no warnings, exit 0) |
| `cargo run --quiet -p vector27-verify --bin vector27-verify` | PASS (`candidate_count=3`, `baseline_count=22`, `attack_plan_count=12`, `requirement_count=12`, `kem_status=not_instantiated`, `signature_status=not_instantiated`; all requirements unchanged) |

Exact `git diff`/`git status` and secret-scan outcomes are recorded in the final B3.6 delivery
report (Section E).

**Evidence ledger (B3.6 additions):**

1. Phase Zero audit passed: checkpoint `2ed330d…`, branch `research/batch-3`, clean tree, no
   post-checkpoint commits, `origin` SHA equal to local HEAD.
2. Mandatory prior-art, report, registry, verifier, and attack-template reads completed.
3. Eight fresh territories T1–T8 defined and attacked; none is an MF01–MF03 reparameterization.
4. 24 primary-source records verified with labels: 1 `FULL-TEXT VERIFIED`, 7 `ABSTRACT VERIFIED`,
   15 `METADATA ONLY`, 1 `NOT VERIFIED` (excluded lead).
5. Two A–F candidate formulations written out and rejected with explicit algorithmic breaks.
6. 12 deterministic reproducible checks G1a–G8b implemented in `b36_territory_checks.py`;
   `checks_passed: 12/12` on Python 3.12.3, stdlib only.
7. Classical and quantum complexity separated by category; no quantum-resistance claim.
8. Classification: 6 `KNOWN PROBLEM / NOT ORIGINAL`, 2 `REJECTED`, 0 provisional candidates,
   no `V27-MF04`, no cross-candidate hardness reduction.
9. `docs/PRIOR_ART.md` B3.6 section added; §§1–15 and all prior classifications preserved.
10. B3.7 recommendations recorded; **B3.7 not started**.
