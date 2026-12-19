# C04 Prior-Art Review (Batch 3.1)

**Status:** Bounded prior-art investigation for Batch 3 candidate discovery. This is not a
systematic review and not a novelty claim.  
**Label:** `RESEARCH ONLY`  
**Milestone:** `B3.1` (Expanded prior-art investigation)  
**Date context:** Prepared for AETHERYX — VECTOR-27, branch `research/batch-3`.

## 1. Scope and honesty boundary

This review identifies established mathematical and cryptographic foundations that could overlap
with future C04 candidate directions. It exists to prevent accidental rebranding of an existing
hardness assumption as a VECTOR-27 discovery.

- It does **not** define Candidate C04.
- It does **not** claim a mathematical discovery.
- It does **not** claim originality for any structure discussed here.
- It does **not** change C01/C02/C03 classifications (no new evidence).
- "Verified source" means the bibliographic record was checked against a primary publisher/DOI or
  official standards page during Batch 0–2/B3.1 work. "Unverified lead" means a potentially
  relevant direction named for later primary-source verification; no claim is made from it.

## 2. Verification method

| Evidence class | What was verified in this workspace | Limitation |
| --- | --- | --- |
| Verified primary standard | NIST FIPS 203/204/205 and SP 800-208 metadata/DOIs/pages from official NIST CSRC records used in Batch 0–2 baseline records. | Standard text details beyond cited fields require reading the full PDFs before any implementation claim. |
| Verified primary publication (DOI/Crossref) | Ajtai STOC 1996, Regev JACM 2009, Hillar-Lim JACM 2013, Courtois-Klimov-Patarin-Shamir EUROCRYPT 2000, Faugère F4 1999 and F5 ISSAC 2002, Grover STOC 1996, Shor SIAM J. Comput. 1997, Buss-Frandsen-Shallit JCSS 1999, Eckart-Young 1936, Kelley 2003. | Crossref metadata confirms bibliographic fields/pages/DOIs; it is not a substitute for full mathematical proof review. |
| Verified local project evidence | C01/C02/C03 records and tests in this repository. | Local tests are not hardness proofs. |
| Unverified lead | Any direction below explicitly marked "Unverified lead". | Must not be cited as support until primary sources are checked with exact page references. |

## 3. Candidate-overlap risk map (for future C04 screening)

Any future C04 proposal must be checked against these overlap classes before being called "new":

| Overlap class | Why it matters | Minimum disambiguation required before C04 proposal |
| --- | --- | --- |
| Lattice/SIS/LWE/Module-LWE/Module-SIS | Worst-case/average-case lattice assumptions are established PQC foundations. | Show the public relation/witness/distribution is not an encoding or reformulation of SIS/LWE/MLWE/MSIS; give an explicit difference in object, distribution, and adversary task. |
| Code/Syndrome decoding/LPN-style | Decoding and noisy-linear problems are standard hard-problem families. | Show relation is not syndrome decoding, LPN/LWE-with-noise variant, or codeword recovery in disguise. |
| Multivariate quadratic / polynomial inversion | MQ and polynomial-system solving already have algebraic attack tooling (XL/Gröbner/resultants). | Show the map/relation is not an MQ instance or a trivially linearizable polynomial system; analyze degree growth and linearization. |
| Matrix factorization / MinRank / low-rank recovery | C03 already overlaps this area; low-rank structure is often recoverable. | Show no public rank/kernel/factorization leakage gives a polynomial solver. |
| Tensor decomposition / tensor rank / multilinear maps | Many tensor problems are NP-hard in worst case, but cryptographic use needs average-case distributions and efficient honest algorithms. | Distinguish worst-case hardness from average-case instance generation; show honest operation is efficient; avoid "tensor = hard" claims. |
| Hidden subgroup / Shor-amenable structure | Quantum algorithms exploit hidden periodic/abelian structure. | Show no hidden subgroup/period/fourier structure gives a Shor/Kitaev-style attack. |
| Noncommutative algebraic constructions | Several noncommutative cryptosystems were broken by structural linear algebra/conjugacy attacks. | Provide explicit attack model and structural-recovery analysis; do not assume noncommutativity alone gives hardness. |
| Generic search / OWF/PRF-like assumptions | Grover gives quadratic speedup for unstructured search. | Quantify search space and whether structure permits better-than-Grover attacks. |

## 4. Verified prior art relevant to C04 discovery

### 4.1 Lattices and learning with errors (verified)

**Ajtai (1996), STOC '96, pp. 99–108, DOI `10.1145/237814.237838`.**
- Verified contribution: gives a worst-case to average-case connection for lattice problems by
  generating hard lattice instances from average-case short-vector instances (as stated in title
  and standard abstract record).
- Relevance to C04: any candidate claiming average-case hardness should explain whether it has a
  worst-case/average-case reduction or explicitly remain `UNKNOWN`.
- Overlap risk: if C04 public instances can be embedded as lattice/SIS instances, novelty and
  hardness claims fail.

**Regev (2009, JACM; original STOC 2005), JACM 56(6), Art. 34, pp. 1–40, DOI `10.1145/1568318.1568324`.**
- Verified contribution (abstract/metadata): reduction from worst-case lattice problems such as
  GapSVP/SIVP to LWE (quantum reduction), and a public-key cryptosystem based on LWE.
- Relevance to C04: benchmark for how a hardness claim is structured (problem definition,
  distribution, reduction, cryptosystem, proof limitations).
- Overlap risk: noisy linear equations / modular linear relations may collapse to LWE-like
  problems.

### 4.2 Multivariate and algebraic solving (verified)

**Courtois, Klimov, Patarin, Shamir (2000), EUROCRYPT 2000, LNCS 1807, pp. 392–407, DOI `10.1007/3-540-45539-6_27`.**
- Verified contribution: XL algorithms for overdefined systems of multivariate polynomial equations.
- Relevance to C04: any polynomial-map candidate must be analyzed for linearization/XL behavior.
- Overlap risk: direct overlap with C02-style quadratic relations.

**Faugère (1999), J. Pure Appl. Algebra 139(1–3), pp. 61–88, DOI `10.1016/S0022-4049(99)00005-5`.**
- Verified contribution: F4 Gröbner-basis algorithm.
- Relevance to C04: algebraic attack baseline for polynomial candidates.

**Faugère (2002), ISSAC 2002, pp. 75–83, DOI `10.1145/780506.780516`.**
- Verified contribution: F5 Gröbner-basis algorithm avoiding reduction to zero (under criteria).
- Relevance to C04: degree-of-regularity/Gröbner analysis must be considered before any hardness
  claim for polynomial systems.

### 4.3 Linear/rank structure (verified)

**Buss, Frandsen, Shallit (1999), JCSS 58(3), pp. 572–596, DOI `10.1006/jcss.1998.1608`.**
- Verified contribution: computational complexity of linear-algebra problems including
  singularity/min-rank/max-rank formulations.
- Relevance to C04: rank/min-rank style hidden structure is not automatically hard in the
  cryptographic sense and may be polynomial or NP-complete depending on formulation.
- Overlap risk: C03-like factorization/rank-recovery candidates.

**Eckart & Young (1936), Psychometrika 1(3), pp. 211–218, DOI `10.1007/BF02288367`.**
- Verified contribution: low-rank approximation foundation.
- Relevance to C04: low-rank structure has long-established recovery/approximation theory.

### 4.4 Tensor/multilinear complexity (verified)

**Hillar & Lim (2013), JACM 60(6), Art. 45, pp. 1–39, DOI `10.1145/2512329`.**
- Verified contribution (abstract/metadata): many tensor problems are NP-hard, including rank,
  eigen/singular values/vectors, spectral norm, best rank-1 approximation, and related bilinear
  system feasibility.
- Relevance to C04: useful cautionary prior art. Worst-case NP-hardness of tensor problems does
  not by itself yield a cryptographic assumption: a candidate still needs an average-case
  distribution, efficient generation, efficient honest verification/operation, and resistance to
  structured attacks.
- Overlap risk: any tensor-decomposition or multilinear-map C04 candidate may be equivalent to a
  known tensor-rank/eigenvalue/spectral problem; conversely, worst-case hardness may not apply to
  the chosen distribution.

### 4.5 Quantum models (verified)

**Grover (1996), STOC '96, pp. 212–219, DOI `10.1145/237814.237866`.**
- Verified contribution: quadratic quantum speedup for unstructured database search.
- Relevance to C04: any search-based hardness claim must include Grover-adjusted query complexity.

**Shor (1997), SIAM J. Comput. 26(5), pp. 1484–1509, DOI `10.1137/S0097539795293172`.**
- Verified contribution: polynomial-time quantum algorithms for factoring and discrete logarithms.
- Relevance to C04: candidates with hidden periodic/abelian subgroup structure are high risk.

### 4.6 Standards/baselines (verified)

FIPS 203 (ML-KEM, DOI `10.6028/NIST.FIPS.203`), FIPS 204 (ML-DSA, DOI `10.6028/NIST.FIPS.204`),
FIPS 205 (SLH-DSA, DOI `10.6028/NIST.FIPS.205`), and NIST SP 800-208 (DOI
`10.6028/NIST.SP.800-208`) remain comparison baselines only. They are not C04 templates and not
VECTOR-27 constructions.

## 4.7 Coverage status by requested B3.1 area

| Requested area | Verified anchors in this review | Status / gap |
| --- | --- | --- |
| Noncommutative algebra | No primary noncommutative-cryptosystem source fully verified in B3.1. | **Unverified lead**: relevant as overlap risk; requires primary cryptanalysis/design sources before any C04 noncommutative claim. |
| Multilinear maps | Hillar & Lim (2013), DOI 10.1145/2512329, pp. 1–39. | Verified for tensor/multilinear computational hardness context; not a cryptographic construction. |
| Tensor decomposition | Hillar & Lim (2013) tensor rank/decomposition-hardness context; Eckart-Young low-rank approximation baseline. | Partially verified; tensor-isomorphism/MCE-like cryptographic proposals remain unverified leads. |
| Algebraic varieties | Polynomial-system solving via Courtois et al. (2000) and Faugère F4/F5 gives algebraic-attack context for polynomial ideals/systems. | Partially verified via computational algebraic-cryptanalysis sources; no dedicated algebraic-geometry primary text cited with pages in B3.1. |
| Polynomial transformations | C02 record + Courtois et al. / Faugère F4/F5 / MQ overlap analysis. | Verified for the relevant attack/overlap surface. |
| Hidden structure recovery | Shor (1997) period/discrete-log/factoring structure exploitation; Grover (1996) unstructured-search baseline. | Verified at algorithmic level; hidden-subgroup generalizations remain unverified leads. |
| Average-case complexity | Ajtai (1996) and Regev (2009) worst-case/average-case lattice connections. | Verified anchors exist; broader average-case complexity theory remains an unverified lead beyond these lattice reductions. |
| Classical/quantum PQC foundations | FIPS 203/204/205, SP 800-208, Grover, Shor, lattice/MQ/rank references above. | Verified baseline; code-based ISD primary-source ledger still incomplete in this file. |

## 5. Areas requiring primary-source follow-up before C04 design

These are **unverified leads** for B3.2/B3.3 screening, not evidence:

| Lead | Why relevant | Status | Required before use |
| --- | --- | --- | --- |
| Code-based syndrome decoding / ISD family (e.g. Prange/Stern/MMT/BJMM lineage) | If C04 uses noisy linear relations, it may overlap code-based hardness. | Unverified lead in this file | Pull primary papers/specs; record exact pages, parameters, and attack model. |
| Noncommutative cryptanalysis (conjugacy/endomorphism attacks on braid/noisy-linear noncommutative schemes) | Noncommutative algebra is attractive but historically vulnerable to structure recovery. | Unverified lead in this file | Collect primary cryptanalysis papers and map attack classes to any C04 noncommutative proposal. |
| Multivariate signature schemes beyond UOV (HFE/ABC/etc.) and their cryptanalysis | Polynomial-map candidates can look novel but match known families. | Unverified lead in this file | Verify primary design+attack papers; compare distributions and secret structure. |
| Tensor decomposition cryptography attempts / tensor isomorphism / MCE-like problems | Potentially close to multilinear C04 ideas. | Unverified lead in this file | Verify primary definitions, security models, and known attacks before any C04 claim. |
| Average-case hardness frameworks (Feigenbaum-Fortnow, Levin-style average-case NP, random self-reducibility limits) | Needed to avoid worst-case/average-case confusion. | Unverified lead in this file | Verify primary sources and state exact theorem scope. |

## 6. Implications for B3.2 (C04 discovery)

B3.2 may explore candidate directions, but every C04-A/B/C proposal must include:

1. Exact domain, sampling distribution, public instance, secret/witness, verifier, and adversary objective.
2. A "closest existing problem" section with verified citations and explicit differences.
3. A structural-leakage checklist (rank/kernel/invariants/symmetry/linearization/public image).
4. An average-case statement: random-instance distribution and why worst-case hardness is not being smuggled in.
5. A quantum check: Grover bound and any algebraic/periodic structure.
6. A rejection path: conditions that would immediately classify the candidate as overlap/disproven/unknown.

No C04 candidate is defined or selected in B3.1.

## 7. Updates to existing records

- `docs/PRIOR_ART.md` remains the Batch 0–2 baseline record and is updated only with a B3.1 pointer.
- C01/C02/C03 statuses remain unchanged: C01 `DISPROVEN`, C02 `PROPOSED` unresolved, C03
  `UNKNOWN` unresolved.

## 8. Evidence ledger (verified in this milestone)

| Source | Verified bibliographic fields | Pages |
| --- | --- | --- |
| Ajtai, STOC 1996 | DOI 10.1145/237814.237838, ACM, 1996 | 99–108 |
| Regev, JACM 2009 | DOI 10.1145/1568318.1568324, JACM 56(6), 2009 | 1–40 |
| Hillar & Lim, JACM 2013 | DOI 10.1145/2512329, JACM 60(6), 2013 | 1–39 |
| Courtois et al., EUROCRYPT 2000 | DOI 10.1007/3-540-45539-6_27, LNCS 1807, 2000 | 392–407 |
| Faugère, J. Pure Appl. Algebra 1999 | DOI 10.1016/S0022-4049(99)00005-5, 139(1-3), 1999 | 61–88 |
| Faugère, ISSAC 2002 | DOI 10.1145/780506.780516, 2002 | 75–83 |
| Grover, STOC 1996 | DOI 10.1145/237814.237866, 1996 | 212–219 |
| Shor, SIAM J. Comput. 1997 | DOI 10.1137/S0097539795293172, 26(5), 1997 | 1484–1509 |
| Buss, Frandsen, Shallit, JCSS 1999 | DOI 10.1006/jcss.1998.1608, 58(3), 1999 | 572–596 |
| Eckart & Young, Psychometrika 1936 | DOI 10.1007/BF02288367, 1(3), 1936 | 211–218 |
| Kelley, SIAM 2003 | DOI 10.1137/1.9780898718898, 2003 | book (no article page range cited) |
| NIST FIPS 203/204/205, SP 800-208 | NIST CSRC DOIs as recorded in `docs/PRIOR_ART.md` | standard documents |
