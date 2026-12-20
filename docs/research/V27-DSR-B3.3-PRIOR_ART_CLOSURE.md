# V27-DSR-B3.3 — Prior-Art Closure and Surviving-Candidate Assessment

**Status:** B3.3 research record (documentation/literature assessment only).  
**Label:** `RESEARCH ONLY`  
**Milestone:** `B3.3` (Prior-art closure and surviving candidate assessment)  
**Branch:** `research/batch-3`  
**B3.2 checkpoint (verified before changes):** local HEAD = remote `origin/research/batch-3` = `381e9e317f295130e4f49fe6c7f102e840e6f925` (`research: add B3.2 C04 discovery record`).  
**Date context:** 2026-12-20 (repository working context).

## 0. Non-claim boundary (mandatory)

- This document is a research note. It **does not** claim a mathematical discovery, proof, security property, quantum resistance, production readiness, benchmark-backed advantage, or deployable cryptographic primitive.
- No C04 candidate is promoted, instantiated, added to the registry/manifest, or used as a KEM/signature basis. `VECTOR27-KEM-EXP` and `VECTOR27-SIG-EXP` remain `NotInstantiated`.
- No C01/C02/C03 classification is changed by this milestone (no new mathematical proof/evidence justifying change). Existing C04-A/B/C dispositions remain unchanged.
- A candidate is **not** novel because no matching paper was found in this bounded pass. Novelty remains `UNASSESSED` unless a specific overlap is evidenced.

## 1. Executive summary

B3.3 performed a bounded primary-literature closure pass for the B3.1/B3.2 gaps across six workstreams (code-based/ISD, noncommutative algebra, tensor/matrix problems, algebraic varieties/polynomial systems, average-case complexity, multivariate cryptanalysis). The pass verified DOI/Crossref bibliographic records and selected ePrint/primary landing metadata/abstracts; it did **not** perform full-text proof-level review of every source.

**Outcome:** no C04 candidate survives promotion. C04-A and C04-B remain **REJECTED** (overlap-dominated). C04-C remains **UNRESOLVED / NOT SELECTED** (high overlap risk, no defined hardness advantage, and unresolved problem-definition/distribution gaps). The remaining open gaps are documented explicitly; they do not justify novelty claims.

## 2. B3.2 checkpoint verification

| Check | Result |
|---|---|
| Repository | `/root/projects/AETHERYX` (independent repo) |
| Branch | `research/batch-3` |
| Local HEAD at B3.3 start | `381e9e317f295130e4f49fe6c7f102e840e6f925` |
| Remote `origin/research/batch-3` at B3.3 start | `381e9e317f295130e4f49fe6c7f102e840e6f925` (match) |
| Working tree at start | clean (`git status --short` empty) |
| Existing records inspected | `docs/research/C04_PRIOR_ART_REVIEW.md`, `docs/research/V27-DSR-C04.md`, `docs/PRIOR_ART.md`, C01/C02/C03 records, `crates/vector27-problems/src/registry.rs`, `crates/vector27-verify/src/lib.rs`, `crates/vector27-attacks/src/templates.rs` |

## 3. Research methodology

- **Evidence classes used:**
  - `DOI/Crossref metadata verified`: title, authors, venue, year, pages, DOI confirmed via Crossref API/DOI record.
  - `ePrint/primary-page abstract verified`: primary ePrint page metadata/abstract inspected (no full PDF proof review unless stated).
  - `Project-local evidence`: existing AETHERYX records/tests/manifests.
- **Not done (limitation):** systematic full-text proof review, parameter-level cryptanalytic reproduction, exhaustive bibliography, or implementation/benchmarking.
- **Rule:** Crossref metadata alone is not treated as proof of technical findings; where only metadata was checked, the row states that limitation. No reduction/equivalence is claimed without the underlying paper's theorem being verified at full-text level.

## 4. Verified primary-source bibliography (bounded)

| # | Source (exact title) | Authors | Venue/year | DOI / stable URL | Pages/section | Verification level | Problem / contribution (bounded) | VECTOR-27 relevance | Limitations |
|---|---|---|---|---|---|---|---|---|---|
| S1 | The use of information sets in decoding cyclic codes | E. Prange | IRE Trans. Inf. Theory, 1962 | DOI `10.1109/TIT.1962.1057777` | pp. 5-9 | DOI/Crossref metadata verified | Foundational information-set decoding (ISD) for cyclic codes. | Any syndrome-decoding/C04-C linear-code component overlaps ISD baseline. | Technical details not full-text reviewed here. |
| S2 | On the inherent intractability of certain coding problems (Corresp.) | E. Berlekamp, R. McEliece, H. van Tilborg | IEEE Trans. Inf. Theory, 1978 | DOI `10.1109/TIT.1978.1055873` | pp. 384-386 | DOI/Crossref metadata verified | Hardness/intractability context for general decoding/coset-weight problems. | Supports code-based overlap warning for C04-C. | Short correspondence; not a modern ISD cost model. |
| S3 | A method for finding codewords of small weight | J. Stern | Coding Theory and Applications, LNCS 388, 1988 | DOI `10.1007/BFb0019850` | pp. 106-113 | DOI/Crossref metadata verified | Stern's algorithm for finding low-weight codewords / ISD family. | Baseline ISD attack class for code-like relations. | Full-text not reviewed. |
| S4 | An Observation on the Security of McEliece’s Public-Key Cryptosystem | P. J. Lee, E. F. Brickell | EUROCRYPT 1988, LNCS 330 | DOI `10.1007/3-540-45961-8_25` | pp. 275-280 | DOI/Crossref metadata verified | Lee-Brickell improvement/observation on McEliece attack. | ISD-lineage coverage. | Full-text not reviewed. |
| S5 | Security Bounds for the Design of Code-Based Cryptosystems | M. Finiasz, N. Sendrier | ASIACRYPT 2009, LNCS 5912 | DOI `10.1007/978-3-642-10366-7_6` | pp. 88-105 | DOI/Crossref metadata verified | Security-bound framing for code-based cryptosystems (ISD-based). | Parameter/attack-bound relevance for code-like candidates. | Full-text not reviewed. |
| S6 | Information-Set Decoding for Linear Codes over F_q | C. Peters | PQCrypto 2010, LNCS 6061 | DOI `10.1007/978-3-642-12929-2_7` | pp. 81-94 | DOI/Crossref metadata verified | ISD for q-ary linear codes. | Relevant because C04-C toy used large-field F_q; field choice matters. | Full-text not reviewed. |
| S7 | Decoding Random Linear Codes in $\tilde{\mathcal{O}}(2^{0.054n})$ | A. May, A. Meurer, E. Thomae | ASIACRYPT 2011, LNCS 7073 | DOI `10.1007/978-3-642-25385-0_6` | pp. 107-124 | DOI/Crossref metadata verified | MMT decoding algorithm / improved ISD asymptotic for random binary linear codes. | Closes MMT named gap at metadata/primary-record level. | Full asymptotic assumptions not full-text reviewed. |
| S8 | Decoding Random Binary Linear Codes in 2 n/20: How 1 + 1 = 0 Improves Information Set Decoding | A. Becker, A. Joux, A. May, A. Meurer | EUROCRYPT 2012, LNCS 7237 | DOI `10.1007/978-3-642-29011-4_31` | pp. 520-536 | DOI/Crossref metadata verified; ePrint abstract verified (`eprint.iacr.org/2012/026`) | BJMM ISD improvement using representation technique. | Closes BJMM named gap at metadata/abstract level. | Full-text proof/parameter details not reviewed. |
| S9 | On Computing Nearest Neighbors with Applications to Decoding of Binary Linear Codes | A. May, I. Ozerov | EUROCRYPT 2015, LNCS 9056 | DOI `10.1007/978-3-662-46800-5_9` | pp. 203-228 | DOI/Crossref metadata verified | Nearest-neighbor techniques improving decoding/ISD-related algorithms (May-Ozerov). | Closes May-Ozerov named gap at primary-record level. | Full-text not reviewed. |
| S10 | Grover vs. McEliece | D. J. Bernstein | PQCrypto 2010, LNCS 6061 | DOI `10.1007/978-3-642-12929-2_6` | pp. 73-80 | DOI/Crossref metadata verified | Quantum Grover-style impact considerations for McEliece/code-based security. | Quantum attack consideration for code-like candidates; no quantum-resistance claim. | Full-text not reviewed; not a complete quantum ISD survey. |
| S11 | Attacking and defending the McEliece cryptosystem | D. J. Bernstein, T. Lange, C. Peters | PQCrypto 2008 / ePrint 2008/318 | URL `https://eprint.iacr.org/2008/318` | ePrint record | ePrint abstract/metadata verified | Practical/algorithmic improvements around Stern/ISD attack context (as described in abstract). | Supports ISD practical relevance; warns against naive code-parameter assumptions. | ePrint abstract only; not full-text proof review. |
| S12 | Efficient Algorithms for Solving Overdefined Systems of Multivariate Polynomial Equations | N. Courtois, A. Klimov, J. Patarin, A. Shamir | EUROCRYPT 2000, LNCS 1807 | DOI `10.1007/3-540-45539-6_27` | pp. 392-407 | DOI/Crossref metadata verified (previously in baseline) | XL algorithm for overdefined multivariate systems. | Core algebraic attack surface for C02/C04-B/C04-C quadratic components. | Full-text not re-reviewed in B3.3. |
| S13 | A new efficient algorithm for computing Gröbner bases (F4) | J.-C. Faugère | J. Pure Appl. Algebra 139(1-3), 1999 | DOI `10.1016/S0022-4049(99)00005-5` | pp. 61-88 | DOI/Crossref metadata verified (baseline) | F4 Gröbner basis algorithm. | Algebraic solving baseline. | Full-text not re-reviewed. |
| S14 | A new efficient algorithm for computing Gröbner bases without reduction to zero (F5) | J.-C. Faugère | ISSAC 2002 | DOI `10.1145/780506.780516` | pp. 75-83 | DOI/Crossref metadata verified (baseline) | F5 Gröbner basis criterion/efficiency. | Algebraic solving baseline. | Full-text not re-reviewed. |
| S15 | Cryptanalysis of the HFE Public Key Cryptosystem by Relinearization | A. Kipnis, A. Shamir | CRYPTO 1999, LNCS 1666 | DOI `10.1007/3-540-48405-1_2` | pp. 19-30 | DOI/Crossref metadata verified | Relinearization/MinRank-style structural attack against HFE. | Direct warning for C04-B rank+quadratic compositions and noncommutative/structured algebraic claims. | Full-text not reviewed. |
| S16 | Rainbow, a New Multivariable Polynomial Signature Scheme | J. Ding, D. Schmidt | ACNS 2005, LNCS 3531 | DOI `10.1007/11496137_12` | pp. 164-175 | DOI/Crossref metadata verified | Rainbow multivariate signature construction. | Baseline object for "multivariate signature beyond UOV" coverage; not security proof. | Construction paper; later cryptanalysis not fully reviewed here. |
| S17 | A Polynomial-Time Algorithm for Solving a Class of Underdetermined Multivariate Quadratic Equations over Fields of Odd Characteristics | C.-H. O. Chen, Y. Hashimoto, T. Miura, T. Takagi | PQCrypto 2014, LNCS 8772 | DOI `10.1007/978-3-319-11659-4_3` | pp. 40-58 | DOI/Crossref metadata verified | Polynomial-time solving for a class of underdetermined MQ over odd characteristic fields. | Relevant caution: underdetermined MQ/field structure can collapse; C04-C used large prime field. | Applicability to any specific C04 form not established. |
| S18 | The Computational Complexity of Some Problems of Linear Algebra | J. F. Buss, G. S. Frandsen, J. O. Shallit | JCSS 58(3), 1999 | DOI `10.1006/jcss.1998.1608` | pp. 572-596 | DOI/Crossref metadata verified (baseline) | Complexity of matrix/rank/min-rank/max-rank problems. | C03/C04-A/C04-B rank-structure overlap. | Full-text not re-reviewed. |
| S19 | Most Tensor Problems Are NP-Hard | C. J. Hillar, L.-H. Lim | JACM 60(6), 2013 | DOI `10.1145/2512329` | pp. 1-39 | DOI/Crossref metadata verified (baseline) | NP-hardness for many tensor problems (worst-case). | Tensor-track caution: worst-case hardness != cryptographic average-case hardness. | No tensor-crypto reduction reviewed. |
| S20 | On the Power of Secure Two-Party Computation (Not directly tensor-isomorphism; excluded as irrelevant lead) | — | — | — | — | N/A | Irrelevant search hit not used. | Demonstrates false-positive search risk. | Not a source. |
| S21 | Generating Hard Instances of Lattice Problems | M. Ajtai | STOC 1996 | DOI `10.1145/237814.237838` | pp. 99-108 | DOI/Crossref metadata verified (baseline) | Worst-case/average-case lattice connection. | Average-case discipline benchmark. | Full proof not re-reviewed. |
| S22 | On Lattices, Learning with Errors, Random Linear Codes, and Cryptography | O. Regev | JACM 2009 | DOI `10.1145/1568318.1568324` | pp. 1-40 | DOI/Crossref metadata verified (baseline) | LWE and worst-case/average-case quantum reduction context. | Average-case discipline benchmark. | Full proof not re-reviewed. |
| S23 | A fast quantum mechanical algorithm for database search | L. K. Grover | STOC 1996 | DOI `10.1145/237814.237866` | pp. 212-219 | DOI/Crossref metadata verified (baseline) | Quadratic speedup for unstructured search. | Quantum lower/upper-bound context; not a break of structured problems. | Full-text not re-reviewed. |
| S24 | Polynomial-Time Algorithms for Prime Factorization and Discrete Logarithms on a Quantum Computer | P. W. Shor | SIAM J. Comput. 1997 | DOI `10.1137/S0097539795293172` | pp. 1484-1509 | DOI/Crossref metadata verified (baseline) | Quantum algorithms for factoring/DL. | Hidden-structure/periodicity caution. | Full-text not re-reviewed. |
| S25 | On the Security of MOR Public Key Cryptosystem | I.-S. Lee, W.-H. Kim, D. Kwon, S. Nahm, N.-S. Kwak, Y.-J. Baek | CT-RSA 2004, LNCS 2964 | DOI `10.1007/978-3-540-30539-2_27` | pp. 387-400 | DOI/Crossref metadata verified | Cryptanalysis/security analysis related to MOR (matrix/noncommutative algebraic structure context). | Noncommutative/structured algebraic constructions have concrete cryptanalysis precedent. | Full-text not reviewed; applicability to any hypothetical C04 noncommutative scheme not established. |

## 5. Workstream findings

### Workstream A — Code-based cryptanalysis

**Coverage status:** partially closed (bounded).  
**Verified anchors:** S1-S11.

| Attack/family | Verified source(s) | Problem addressed | Cost/parameter model (high-level) | Applicability to VECTOR-27 | Limits |
|---|---|---|---|---|---|
| Prange ISD | S1 (Prange 1962) | Information-set decoding baseline for cyclic/linear codes | Classical combinatorial search; exact modern cost not re-derived | Any C04 relation exposing `H e = s` / low-weight codeword structure | Metadata only. |
| Stern / Lee-Brickell | S3, S4, S11 | Low-weight codeword search / McEliece attack improvements | Classical ISD family; parameter-dependent exponential cost | C04-C syndrome+weight component is directly in overlap class | No parameter table reproduced. |
| MMT | S7 (May-Meurer-Thomae 2011) | Faster random-linear-code decoding via representation meet-in-middle | Asymptotic exponent improvement (title-level: $\tilde O(2^{0.054n})$ for cited setting) | Shows ISD line is actively improved; blocks "no known attack" claims for code-like candidates | Full assumptions/cost model not full-text verified. |
| BJMM | S8 (Becker-Joux-May-Meurer 2012; ePrint 2012/026) | Improved ISD using representation technique | Improved asymptotic exponent in cited binary setting (title-level) | Same as MMT | Abstract/metadata only. |
| May-Ozerov / nearest neighbors | S9 | Nearest-neighbor based decoding improvements | Asymptotic improvement over prior ISD variants (per title/record) | Modern ISD evolution remains relevant | Full-text not reviewed. |
| ISD over F_q | S6 (Peters 2010) | ISD for linear codes over F_q | q-dependent cost model (not reproduced) | Relevant to C04-C large-field toy; field choice does not remove code overlap | Full-text not reviewed. |
| Security bounds | S5 (Finiasz-Sendrier 2009) | Code-based cryptosystem design/security bounds | Attack-based parameter sizing discipline | Any code-like candidate would need similar bound analysis | Full-text not reviewed. |
| Quantum consideration | S10 (Bernstein 2010) | Grover impact on McEliece/code settings | Quadratic-speedup-style consideration; not Shor-like collapse | C04-C cannot claim quantum resistance from code-like form | Not a full quantum-ISD survey. |

**Conclusion (A):** the B3.1 code-based/ISD gap is **partially closed** for named lineage coverage (Prange/Stern/Lee-Brickell/MMT/BJMM/May-Ozerov/F_q ISD/Grover context). It remains **not fully closed** for exhaustive modern ISD variants, concrete parameter formulas, and code-equivalence/tensor-code structural attacks. C04-C remains high-overlap risk.

### Workstream B — Noncommutative algebra

**Coverage status:** minimally evidenced, not closed.

| Topic | Verified evidence | Finding | VECTOR-27 relevance | Gap |
|---|---|---|---|---|
| Structured algebraic cryptanalysis precedent | S15 Kipnis-Shamir 1999 (relinearization/structural recovery), S25 Lee et al. 2004 (MOR security analysis) | Structured algebraic systems can admit dedicated algebraic/structural attacks; noncommutative/matrix structure is not inherently protective. | Any future noncommutative C04 proposal would need explicit linear-decomposition/conjugacy/centralizer/structural-leakage analysis. | No full noncommutative cryptosystem ledger (braid/conjugacy search, linear decomposition attacks, centralizer attacks, hidden-subgroup quantum angle) verified at full-text level. |
| Quantum/structure caution | S24 Shor 1997 | Periodic/hidden structure can be catastrophic in quantum model. | Noncommutative candidates must include hidden-structure analysis. | No noncommutative-specific quantum reduction reviewed. |

**Conclusion (B):** noncommutative algebra remains an **unverified lead**. No C04 noncommutative candidate is defined. No hardness or novelty claim is permitted.

### Workstream C — Tensor and matrix problems

**Coverage status:** partially closed (bounded).

| Problem/family | Verified source(s) | Relation | Attack/complexity note | VECTOR-27 relevance |
|---|---|---|---|---|
| MinRank/rank/matrix problems | S18 Buss-Frandsen-Shallit 1999; S15 Kipnis-Shamir 1999 | Rank constraints and low-rank structure appear across algebra and cryptanalysis | Complexity depends on formulation; MinRank-style structure is cryptanalytically relevant | C03/C04-A/C04-B overlap. |
| Tensor rank/decomposition/eigen/singular problems | S19 Hillar-Lim 2013 | Many tensor problems are NP-hard in worst case | Worst-case hardness only; no average-case cryptographic distribution implied | Rejects "tensor = hard" claims; tensor-track novelty remains unassessed. |
| Matrix factorization | Project C03 record + linear algebra baseline | `A=U V^T` is standard factorization | Public rank/factorization leakage | C04-A rejected by direct merge/overlap. |
| Tensor isomorphism / MCE | No primary source verified in B3.3 (search produced irrelevant/insufficient records) | Unknown precise overlap to any hypothetical C04 tensor track | No verified attack/reduction ledger | **Gap remains open; novelty claims forbidden.** |

**Conclusion (C):** rank/factorization/tensor-hardness caution is evidenced; tensor-isomorphism/MCE specifically remains **unverified**.

### Workstream D — Algebraic varieties and polynomial systems

**Coverage status:** partially closed (computational algebra side), variety-cryptography side open.

| Family | Verified source(s) | Finding | VECTOR-27 relevance |
|---|---|---|---|
| MQ / polynomial-system solving | S12 XL; S13 F4; S14 F5 | Overdefined/structured polynomial systems have standard algebraic solving toolchain (XL/Gröbner). | C02/C04-B/C04-C quadratic components overlap directly. |
| Structured MQ cryptanalysis | S15 Kipnis-Shamir relinearization; S17 Chen-Hashimoto-Miura-Takagi 2014 | Structured/underdetermined systems may be weaker than generic intuition; field/structure matters. | C04-C large-field/underdetermined structure is a risk, not an advantage. |
| Algebraic-variety cryptographic constructions | No dedicated primary construction/attack source verified | — | Gap remains: no variety-based C04 claim can be made. |

**Conclusion (D):** polynomial-system solving/cryptanalysis gap is better covered; "algebraic varieties" as a distinct cryptographic construction family remains insufficiently verified.

### Workstream E — Average-case complexity

**Coverage status:** partially closed (anchor-level only).

| Topic | Verified source(s) | Finding | VECTOR-27 relevance |
|---|---|---|---|
| Worst-case/average-case lattice anchors | S21 Ajtai 1996; S22 Regev 2009 | Established examples show how reductions/distributions must be stated precisely. | Any future C04 hardness claim needs explicit distribution, reduction direction, and loss; none exists. |
| Random self-reducibility / generic average-case frameworks | No primary Feigenbaum-Fortnow/Levin/random-self-reducibility source verified in B3.3 | Not closed. | Cannot claim worst-case/average-case equivalence or random self-reducibility for C04 tracks. |
| Search vs decision | Not separately verified beyond problem statements in inspected records | Unresolved for C04 tracks. | C04 tracks lack formal search/decision definitions and reductions. |

**Conclusion (E):** average-case discipline is reinforced by anchors, but the broader framework gap remains open.

### Workstream F — Multivariate cryptanalysis

**Coverage status:** partially closed, not exhaustive.

| Family/source | Verified source(s) | Finding | VECTOR-27 relevance |
|---|---|---|---|
| HFE relinearization / structural recovery | S15 Kipnis-Shamir 1999 | Structured multivariate systems can be attacked via relinearization/MinRank-related structure. | C04-B/C02 structural-risk warning. |
| Rainbow construction baseline | S16 Ding-Schmidt 2005 | Multivariate signature construction exists in OV family line. | Baseline object only; does not support novelty or security. |
| Underdetermined MQ over odd-characteristic fields | S17 Chen-Hashimoto-Miura-Takagi 2014 | Certain underdetermined MQ classes admit polynomial-time solving. | C04-C quadratic+large-field structure cannot be assumed hard. |
| MQ/XL/Gröbner | S12-S14 | Core algebraic attack toolbox. | C02/C04-B/C04-C. |
| Rainbow/UOV modern cryptanalysis (specific post-2018/2022 breaks, rectangular MinRank, etc.) | Not fully verified in B3.3 | Gap remains. | No C04 multivariate candidate may be promoted. |

**Conclusion (F):** baseline expanded beyond UOV mention by adding HFE/Rainbow/underdetermined-MQ anchors, but modern multivariate signature cryptanalysis remains incomplete.

## 6. Mathematical problem comparisons

| Candidate/track | Closest established problem(s) | Relationship | Evidence | Promotion consequence |
|---|---|---|---|---|
| C01 | Linear matrix equation / inversion | Equivalent to elementary linear algebra | C01 record + linear algebra | DISPROVEN (unchanged) |
| C02 | MQ / polynomial-map inversion / structured quadratic system | Overlap / unresolved reduction | S12-S15,S17,C02 record | PROPOSED/UNRESOLVED (unchanged) |
| C03 | Rank factorization / MinRank-related structure | Direct overlap | S18,C03 record | UNKNOWN/UNRESOLVED (unchanged) |
| C04-A | C01 linear recovery + C03 rank factorization + MinRank surface | Direct overlap/composition | C01/C03/S18 | REJECTED (unchanged) |
| C04-B | C02 MQ + XL/F4/F5 + MinRank/relinearization | Direct overlap/composition | S12-S15,S18 | REJECTED (unchanged) |
| C04-C | Syndrome decoding/ISD (+ q-ary ISD) + MQ consistency | High overlap risk; no distinguishing reduction | S1-S12,S13,S14,S17 | UNRESOLVED / NOT SELECTED (unchanged) |

## 7. Attack-family coverage

| Family | Coverage in B3.3 | Status |
|---|---|---|
| ISD/Prange/Stern/Lee-Brickell | S1-S5,S11 | Covered (bounded) |
| MMT/BJMM/May-Ozerov | S7-S9 | Covered at primary-record/abstract level |
| Quantum code attacks (Grover context) | S10,S23 | Partially covered (no full quantum ISD resource study) |
| MQ/Gröbner/XL/linearization | S12-S15,S17 | Covered (bounded) |
| MinRank/rank structural attacks | S15,S18 | Partially covered |
| Noncommutative conjugacy/linear decomposition/centralizer | S15/S25 precedent only | **Not closed** |
| Tensor isomorphism/MCE | none verified | **Not closed** |
| Algebraic-variety-specific cryptanalysis | none verified | **Not closed** |
| Average-case reductions/self-reducibility | S21-S22 anchors only | **Not closed** |
| Modern multivariate signature cryptanalysis (post-Rainbow/UOV latest) | S16-S17 partial | **Not closed** |

## 8. Candidate-by-candidate reassessment

| Candidate | Prior status | B3.3 evidence considered | Reassessment | Decision |
|---|---|---|---|---|
| C01 | DISPROVEN | Unchanged; no new evidence | Public linear inversion remains trivial for stated family | **DISPROVEN (unchanged)** |
| C02 | PROPOSED / UNRESOLVED | S12-S15,S17 reinforce MQ/structured-algebraic attack surface; no reduction/hardness proof added | Remains unresolved; no promotion | **PROPOSED / UNRESOLVED (unchanged)** |
| C03 | UNKNOWN / UNRESOLVED | S18/S19 reinforce rank/factorization caution; no new distinguishing hardness evidence | Remains overlap-dominated/unknown | **UNKNOWN / UNRESOLVED (unchanged)** |
| C04-A | REJECTED | S18 and C01/C03 records | Composition of known linear/factorization failures; no new structure | **REJECTED (unchanged)** |
| C04-B | REJECTED | S12-S15,S17,S18 | Composition of MQ + rank constraints with known attack surfaces; no reduction/advantage | **REJECTED (unchanged)** |
| C04-C | UNRESOLVED / NOT SELECTED | S1-S11 code/ISD + S12-S14,S17 MQ/underdetermined-MQ | High overlap risk strengthened; problem definition/distribution/honest-operation still missing; no evidence of independence or hardness | **UNRESOLVED / NOT SELECTED (unchanged)** |

**Surviving candidate for promotion:** none.

## 9. Remaining gaps

- Full-text proof/parameter review for MMT/BJMM/May-Ozerov and modern ISD successors.
- Code-equivalence and tensor-code structural attack primary-source ledger.
- Noncommutative cryptanalysis ledger (conjugacy/decomposition/linear decomposition/centralizer attacks; quantum structure).
- Tensor-isomorphism and matrix-code-equivalence primary definitions/cryptanalysis.
- Algebraic-variety-specific cryptographic constructions/attacks (beyond generic polynomial solving).
- Broader average-case complexity framework (random self-reducibility, search/decision relations, distributional hardness scope).
- Modern multivariate signature cryptanalysis beyond the bounded anchors (recent UOV/Rainbow/MinRank attack literature).

## 10. Explicit limitations

- This was a bounded B3.3 desktop pass in a constrained environment; several web fetches were rate-limited/unavailable and some sources were verified only via DOI/Crossref metadata or ePrint abstract pages.
- No full-text theorem-proof audit was completed.
- No new mathematical reduction, no cryptanalytic experiment, no benchmark, and no implementation was produced.
- No claim is made that the bibliography is complete.

## 11. Final candidate disposition

- **No candidate survives B3.3 for promotion.**
- C01 DISPROVEN, C02 PROPOSED/UNRESOLVED, C03 UNKNOWN/UNRESOLVED remain unchanged.
- C04-A REJECTED, C04-B REJECTED, C04-C UNRESOLVED/NOT SELECTED remain unchanged.
- No registry/manifest/candidate implementation changes are justified.

## 12. Recommended next research direction (research-only)

If B3.4 is separately authorized, it should be limited to: (a) full-text closure of the remaining gaps most relevant to C04-C (modern ISD parameter formulas over F_q, code-equivalence/MCE/tensor-isomorphism primary sources, and underdetermined-MQ applicability), and (b) only then deciding whether C04-C can be either formally rejected or precisely specified as a new candidate record. No construction work should start.

## 13. B3.3 execution discipline

- No Rust source code changed.
- No tests/weakened verification rules changed.
- No secrets added.
- B3.4 not started.
