# Prior Art and Provenance

**Status:** Literature and standards record for Batch 0–2. This is not a systematic review.  
**Label:** `RESEARCH ONLY`

## 1. Purpose

This document records the established mathematics and standards that bound the novelty of
VECTOR-27. It exists to prevent mistaking standard linear algebra, multivariate cryptography,
matrix factorization, or standardized post-quantum schemes for new VECTOR-27 results.

**No novelty claim is made for any mathematical primitive or candidate relation in Batch 0–2.**
The contribution of this batch is the research organization, testable laboratory, negative
control, and honest audit.

## 2. Standards and standardized baselines

### FIPS 203 — ML-KEM

- **Citation:** National Institute of Standards and Technology, *Module-Lattice-Based
  Key-Encapsulation Mechanism Standard*, FIPS 203 (2024). DOI `10.6028/NIST.FIPS.203`.
  <https://csrc.nist.gov/pubs/fips/203/final>
- **Relation to VECTOR-27:** comparison baseline only. ML-KEM is a standardized module-lattice
  KEM; it is never a VECTOR-27 invention. Object sizes recorded in `vector27-baselines`:
  ML-KEM-512/768/1024 public keys 800/1184/1568 bytes, secret keys 1632/2400/3168 bytes,
  ciphertexts 768/1088/1568 bytes, shared secret 32 bytes.

### FIPS 204 — ML-DSA

- **Citation:** National Institute of Standards and Technology, *Module-Lattice-Based Digital
  Signature Standard*, FIPS 204 (2024). DOI `10.6028/NIST.FIPS.204`.
  <https://csrc.nist.gov/pubs/fips/204/final>
- **Relation to VECTOR-27:** comparison baseline only. Object sizes: ML-DSA-44/65/87 public keys
  1312/1952/2592 bytes, secret keys 2560/4032/4896 bytes, signatures 2420/3309/4627 bytes.

### FIPS 205 — SLH-DSA

- **Citation:** National Institute of Standards and Technology, *Stateless Hash-Based Digital
  Signature Standard*, FIPS 205 (2024). DOI `10.6028/NIST.FIPS.205`.
  <https://csrc.nist.gov/pubs/fips/205/final>
- **Relation to VECTOR-27:** comparison baseline only. Object sizes for the SHA2 and SHAKE
  parameter sets are recorded in `vector27-baselines`; signatures range from 7856 bytes
  (128s) to 49856 bytes (256f).

### NIST SP 800-208 — LMS and XMSS

- **Citation:** National Institute of Standards and Technology, *Recommendation for Stateful
  Hash-Based Signature Schemes*, NIST Special Publication 800-208 (2020). DOI
  `10.6028/NIST.SP.800-208`. <https://csrc.nist.gov/pubs/sp/800/208/final>
- **Relation to VECTOR-27:** comparison baseline for stateful hash-based signatures. State
  management is part of the security model.

### Other comparison records

- **Classic McEliece:** binary Goppa-code code-based KEM specification, <https://classic.mceliece.org/>.
  Recorded as `ResearchConstruction`; versioned specification numbers must be cited before any
  comparison.
- **HQC:** structured quasi-cyclic code-based KEM specification, <https://hqc.laas.fr/>. Recorded
  as `ResearchConstruction`; Sizes are left unpopulated rather than guessed.
- **UOV:** unbalanced Oil and Vinegar multivariate signature family, <https://www.uovsig.org/>.
  Recorded as `ResearchConstruction`; no NIST FIPS status is claimed.

## 3. Multivariate quadratic systems and algebraic attacks

- **Courtois, Klimov, Patarin, Shamir (2000).** "Efficient Algorithms for Solving Overdefined
  Systems of Multivariate Polynomial Equations." EUROCRYPT 2000, LNCS 1807, pp. 392–407. DOI
  `10.1007/3-540-45539-6_27`. Introduces and analyses the XL algorithm for overdefined quadratic
  systems.
- **Faugère (1999).** "A new efficient algorithm for computing Gröbner bases (F4)." *Journal of
  Pure and Applied Algebra* 139(1–3), pp. 61–88. DOI `10.1016/S0022-4049(99)00005-5`.
- **Faugère (2002).** "A new efficient algorithm for computing Gröbner bases without reduction to
  zero (F5)." ISSAC 2002, pp. 75–83. DOI `10.1145/780506.780516`.

**Implication for C02.** C02 is a quadratic map over `F_{2^61-1}` with a public base target and a
hidden root used only as a Newton starting point. The public relation is a multivariate quadratic
system. Degree-two linearization is implemented only as a base attack; it does not include
higher-degree XL relations, and the analysis does not establish polynomial-time solvability or
insolvability at cryptographic dimensions. The relation is therefore `PROPOSED`/`UNKNOWN` as a
hardness assumption, not a new primitive.

## 4. Matrix rank, MinRank, and low-rank factorization

- **Buss, Frandsen, Shallit (1999).** "The Computational Complexity of Some Problems of Linear
  Algebra." *Journal of Computer and System Sciences* 58(3), pp. 572–596. DOI
  `10.1006/jcss.1998.1608`. Studies the complexity of matrix-rank problems, including minimum
  rank over substitutions (MinRank-type problems).
- **Eckart and Young (1936).** "The Approximation of One Matrix by Another of Lower Rank."
  *Psychometrika* 1(3), pp. 211–218. DOI `10.1007/BF02288367`. Classical low-rank approximation.
- **Golub and Van Loan (2013).** *Matrix Computations*, 4th edition, Johns Hopkins University
  Press. Standard reference for rank-revealing factorizations and Gaussian elimination.

**Implication for C03.** Writing `A = U V^T` is a standard rank factorization. Gaussian elimination
computes such factors in polynomial time; the public rank is visible. The relation overlaps
MinRank-style algebraic problems, and accepting any valid factor pair prevents identifying a
specific hidden witness distribution. C03 is recorded as `UNKNOWN` overlap with known mathematics,
not a novel hardness assumption.

## 5. Linear algebra and the dual-frame negative control

**Implication for C01.** The equation `A X B = C` with invertible square `A` and `B` is solved by
`X = A^{-1} C B^{-1}`. This is elementary matrix algebra. The public solver in
`vector27-problems` and its test provide a concrete counterexample to any hardness claim for the
current family; C01 is retained as a `DISPROVEN` negative control.

## 6. Newton's method and finite-field iteration

- **Kelley (2003).** *Solving Nonlinear Equations with Newton's Method*. SIAM, Fundamentals of
  Algorithms. DOI `10.1137/1.9780898718898`.

**Implication for C02.** Newton iteration for `F(x) = T` uses the Jacobian and a linear solve. This
is standard numerical/algebraic technique. Over a finite field, the usual real-analysis
convergence theorems do not apply; convergence must be checked for the instance. The
secret-assisted operation in C02 is a toy experiment, not proven to converge or to offer an
asymptotic advantage.

## 7. Quantum algorithms

- **Grover (1996).** "A fast quantum mechanical algorithm for database search." STOC '96, pp.
  212–219. DOI `10.1145/237814.237866`.
- **Shor (1997).** "Polynomial-Time Algorithms for Prime Factorization and Discrete Logarithms on
  a Quantum Computer." *SIAM Journal on Computing* 26(5), pp. 1484–1509. DOI
  `10.1137/S0097539795293172`.

**Implication.** The workspace uses only the idealized Grover query-order scaling
`O(sqrt(N))` in `vector27-attacks::quantum`, with explicit caveats about oracle cost, error
correction, data loading, and verification. No claim is made that any VECTOR-27 candidate is
quantum-resistant. Shor's algorithms are relevant context for why standardized PQC baselines
avoid factoring/discrete-log assumptions; they are not applied to any VECTOR-27 candidate.

## 8. Field arithmetic, hashing, and pseudorandomness

- The prime `2^61 - 1` is the Mersenne prime `M61`; finite-field arithmetic modulo it is standard.
- SHA-256 (FIPS 180-4) is used for research artifact digests and domain separation; it is not a
  VECTOR-27 construction.
- ChaCha20 is used as a deterministic laboratory PRNG; it is not used to generate production keys.
- These components are established technology and are implemented transparently rather than
  claimed as contributions.

## 9. Provenance status table

| Topic | Prior art status | VECTOR-27 use | Claim status |
| --- | --- | --- | --- |
| `Fp61` arithmetic | Standard finite-field arithmetic | Laboratory field | `ESTABLISHED` |
| Polynomial/matrix algorithms | Standard linear algebra and computer algebra | Laboratory primitives and C01 solver | `ESTABLISHED` |
| Dual-frame solver | Elementary matrix inversion | C01 negative control | `PROVEN` (elementary derivation) |
| MQ solving and XL/Gröbner | Published cryptanalysis | C02 related problem and base linearization | `ESTABLISHED` |
| MinRank / low-rank factorization | Published linear-algebra and cryptography literature | C03 overlap | `ESTABLISHED` |
| Newton iteration | Standard nonlinear solver | C02 toy secret-assisted operation | `ESTABLISHED` |
| FIPS 203/204/205 | NIST standards | Comparison metadata only | `ESTABLISHED` |
| ML-KEM/ML-DSA/SLH-DSA sizes | Standard values transcribed | Baseline metadata | `ESTABLISHED` |
| Classical McEliece/HQC/UOV | Published specifications | Descriptive baselines only | `ESTABLISHED` (specification exists; not implemented here) |
| Candidate hardness for C02/C03 | No surviving reduction or proof | Research question | `PROPOSED` / `UNKNOWN` |
| VECTOR-27 KEM or signature | None exists | Construction gated | `UNKNOWN` / not instantiated |

## 10. Limitations of this review

This review is a bounded record, not a complete literature survey. It does not prove that no
related attack exists, and it does not exhaust recent cryptanalysis of MQ, MinRank, code-based,
lattice-based, or multivariate schemes. Before any candidate gate is reconsidered, a dedicated
literature and attack review with current primary sources is required.

## 11. Batch 3.1 extension

Batch 3 expands the prior-art screen for future C04 discovery in
`docs/research/C04_PRIOR_ART_REVIEW.md`. That document adds verified lattice/LWE,
tensor/multilinear complexity, and quantum-model references, and lists unverified leads that
require primary-source follow-up before any C04 candidate is proposed. It makes no novelty claim
and does not define C04.

## 12. Batch 3.2 extension

Batch 3.2 performs a bounded primary-source follow-up for selected B3.1 gaps and records C04
candidate-discovery tracks in `docs/research/V27-DSR-C04.md`. Verified follow-up anchors include
Berlekamp-McEliece-van Tilborg (1978, DOI `10.1109/TIT.1978.1055873`), Stern (1988, DOI
`10.1007/BFb0019850`), Lee-Brickell (1988, DOI `10.1007/3-540-45961-8_25`), Finiasz-Sendrier
(2009, DOI `10.1007/978-3-642-10366-7_6`), Peters (2010, DOI `10.1007/978-3-642-12929-2_7`), and
Kipnis-Shamir (1999, DOI `10.1007/3-540-48405-1_2`). No C04 candidate was selected; C04-A/B are
rejected as overlap-dominated and C04-C remains unresolved/high-overlap-risk. Novelty remains
`UNASSESSED` where B3.1 gaps remain open (noncommutative cryptanalysis, tensor-isomorphism/MCE,
complete code-based/MQ-signature ledgers, broader average-case complexity). No proof, security,
quantum-resistance, or construction claim is made.

## 13. Batch 3.3 extension

Batch 3.3 performs a bounded prior-art closure pass for the remaining B3.1/B3.2 gaps and records
the result in `docs/research/V27-DSR-B3.3-PRIOR_ART_CLOSURE.md`. It verifies additional
primary-source DOI/Crossref records (and limited ePrint abstract metadata) for ISD lineage
(Prange 1962, MMT 2011, BJMM 2012/ePrint 2012/026, May-Ozerov 2015, Peters F_q ISD 2010,
Finiasz-Sendrier 2009, Bernstein Grover-vs-McEliece 2010, Bernstein-Lange-Peters ePrint 2008/318),
structured multivariate/MQ cautions (Kipnis-Shamir 1999, Rainbow Ding-Schmidt 2005,
Chen-Hashimoto-Miura-Takagi 2014), rank/tensor cautions (Buss-Frandsen-Shallit 1999, Hillar-Lim
2013), and average-case anchors (Ajtai 1996, Regev 2009). The pass is metadata/abstract-bounded,
not a full-text proof audit.

**B3.3 disposition (unchanged):** C01 DISPROVEN, C02 PROPOSED/UNRESOLVED, C03 UNKNOWN/UNRESOLVED,
C04-A REJECTED, C04-B REJECTED, C04-C UNRESOLVED/NOT SELECTED. No candidate promoted; no
registry/manifest/code change; no KEM/signature instantiation. Remaining gaps (modern
ISD/code-equivalence/MCE/tensor-isomorphism full-text ledgers, noncommutative cryptanalysis,
algebraic-variety-specific constructions, broader average-case framework, modern multivariate
signature cryptanalysis) remain open and block novelty claims.

## 14. Batch 3.4 extension

Batch 3.4 performs targeted prior-art gap closure A–F and five-territory mathematical
exploration, recorded in
`docs/research/V27-DSR-B3.4-MATHEMATICAL_FOUNDATION_EXPLORATION.md` (toy checks in
`docs/research/b34_small_scale_checks.py`).

**Full-text verified primary sources (new in B3.4):**

- J. A. Grochow, Y. Qiao, G. Tang, "Average-Case Algorithms for Testing Isomorphism of
  Polynomials, Algebras, and Multilinear Forms", *J. Groups, Complexity, Cryptology* 14(1),
  2022, pp. 1:1–1:22, DOI `10.46298/jgcc.2022.14.1.9431` (arXiv `2012.01085`): Theorem 1.1
  gives, for constant degree $d \ge 3$, a $q^{O(n)}$ average-case polynomial-isomorphism algorithm for all but $1/q^{\Omega(n)}$
  fraction of inputs; Theorem 1.2 shows alternating trilinear form equivalence (ATFE) is
  polynomial-time equivalent to symmetric trilinear form equivalence and TI-complete.
- T. Li, Y. Li, Y. Qiao, D. Tao, Y. Wang, "On the average-case complexity landscape for
  Tensor-Isomorphism-complete problems over finite fields", arXiv `2604.00591v2` (Nov 2026):
  Theorems 1.1–1.4 give randomized polynomial-time average-case algorithms for algebra
  isomorphism and matrix code conjugacy on $1/\Theta(q)$ fraction, 4-tensor isomorphism on
  $1/\mathrm{poly}(q)$ fraction, and orthogonal 3-tensor isomorphism on $1-1/\mathrm{poly}(n)$
  fraction; §1.3 states that $1/\Theta(q)$-fraction polynomial-time algorithms for
  $U\otimes V\otimes W$ and $U\wedge U\wedge U$ remain open.

**Abstract/metadata verified anchors (new in B3.4, full-text not audited):** Sendrier 2000
(code equivalence, DOI `10.1109/18.850662`); Beullens ePrint `2020/801` (LESS); Biasse-Micheli
ISIT 2023 (permutation-CE search-to-decision, DOI `10.1109/isit54713.2023.10206940`);
Couvreur-Levrat ePrint `2025/596` (MCE hull algorithm); D'Alconzo ePrint `2023/396`;
Gilchrist et al. ePrint `2024/337` (low-rank-point TI orbits); Ko-Lee-Cheon CRYPTO 2000
(DOI `10.1007/3-540-44598-6_10`); Cheon-Jun CRYPTO 2003
(DOI `10.1007/978-3-540-45146-4_13`); Hughes-Tannenbaum ePrint `2003/102`; Shpilrain ePrint
`2003/123`; Tsaban ePrint `2005/264`; Kotov et al. ePrint `2018/491`; Tobias PKC 2003
(DOI `10.1007/3-540-36288-6_13`); Lee et al. ASIACRYPT 2004
(DOI `10.1007/978-3-540-30539-2_27`, correcting the B3.3 S25 venue line); Grochow-Qiao
arXiv `1907.00309`; Ji-Qiao-Song-Yun ePrint `2019/687`; Ran-Samardjiska-Trimoska ePrint
`2024/364`; Narayanan-Qiao-Tang ePrint `2024/368`; Narayanan ePrint `2025/708`; Cox-Little-O'Shea
(2025, DOI `10.1007/978-3-031-91841-4`); Pébereau ePrint `2024/219`; Beullens ePrint `2022/214`;
Levin 1986 (DOI `10.1137/0215020`); Impagliazzo-Levin FOCS 1990
(DOI `10.1109/fscs.1990.89604`); Feigenbaum-Fortnow 1993 (DOI `10.1137/0222061`);
Bogdanov-Trevisan 2006 (DOI `10.1137/s0097539705446974`).

**B3.4 disposition (unchanged prior classifications):** three mathematical foundation problems
`V27-MF01` (strong-key ATFE orbit inversion), `V27-MF02` (degenerate-moment affine congruence of
zero-dimensional varieties), and `V27-MF03` (hidden-grading sparse polynomial map inversion,
oracle variant) are defined for evaluation only, with `UNKNOWN` hardness, no novelty claim, no
reduction, and explicit sampling/representation defects. Noncommutative module-action problems,
nondegenerate-moment affine congruence (reduced to orthogonal 3-TI), and coefficient-public
hidden-grading maps (reduced to MQ) are rejected with explicit reductions/lemmas. C01 DISPROVEN,
C02 PROPOSED/UNRESOLVED, C03 UNKNOWN/UNRESOLVED, C04-A REJECTED, C04-B REJECTED, C04-C
UNRESOLVED/NOT SELECTED remain unchanged. No candidate promoted, instantiated, or added to the
registry/manifest; no Rust source changed; KEM/SIG remain `not_instantiated`. No novelty, proof,
security, quantum-resistance, or benchmark-backed advantage claim is made.

## 15. Batch 3.5 extension

Batch 3.5 adversarially attacks the three B3.4 evaluation problems and assesses their
defensibility as computational-hardness foundations; recorded in
`docs/research/V27-DSR-B3.5-CANDIDATE_ELIMINATION_AND_HARDNESS_ASSESSMENT.md` with reproducible
checks in `docs/research/b35_adversarial_checks.py` (B3.4 `E1`/`E2`/`E3` reproduced by import,
without modifying `b34_small_scale_checks.py`).

**Prior-art anchors used (all established in B3.3/B3.4; no new literature claim):**

- Full-text verified: Grochow–Qiao–Tang 2022 (DOI `10.46298/jgcc.2022.14.1.9431`, Thms 1.1–1.2:
  ATFE is TI-complete; `q^{O(n)}` average-case polynomial isomorphism on all but
  `1/q^{Ω(n)}` fraction); Li–Li–Qiao–Tao–Wang arXiv `2604.00591v2` (Thms 1.1–1.4:
  poly(`n, log q`) average-case algorithms on `1/Θ(q)`–`1-1/poly(n)` fractions for
  algebra isomorphism, matrix code conjugacy, 4-TI and orthogonal 3-TI).
- Abstract/metadata verified only (ePrint full texts blocked by Cloudflare challenge):
  C4 ePrint `2024/364` (ALTEQ invariant/algebraic attacks, >20 bits below NIST-I),
  C5 ePrint `2024/368` (TI invariants + quantum cubic variants),
  C6 ePrint `2025/708` (strong keys / hyperdeterminant),
  D1 Cox–Little–O'Shea 2025 (DOI `10.1007/978-3-031-91841-4`),
  D2 ePrint `2024/219` (singular points of UOV/VOX),
  F1 ePrint `2022/214`, F2 ePrint `2024/219`.
- Standard classical techniques applied in B3.5 checks: Sylvester's law / canonical forms of
  symmetric bilinear forms over `F_p`; classical Pfaffian adjugate identity
  `adj(A) = pf(A) pf(A)^T` for skew-symmetric `A` (the submaximal Pfaffian covariant is
  invariant theory, **not** a new mathematical result); colored graph isomorphism encoding of
  affine congruence; Ben-Or/Tiwari–Prony sparse polynomial interpolation over `F_q` for
  `q > d`; Berlekamp–Massey linear recurrence. These are established methods, not VECTOR-27
  inventions.

**B3.5 disposition (unchanged prior classifications):** `V27-MF01` (strong-key ATFE orbit
inversion), `V27-MF02` (degenerate-moment affine congruence of zero-dimensional varieties), and
`V27-MF03` (hidden-grading sparse polynomial map inversion, `P3-orc`) are all **REJECTED** as
defensible hardness foundations. MF01: ATFE/TI prior art, unmet strong-key sampler, Pfaffian
covariant/rank-locus and contraction-rank distinguishers, large average-case polynomial-time
algorithm fractions. MF02: proven reductions to colored GI and (nondegenerate) orthogonal 3-TI;
degenerate moments expose a canonical radical flag and parabolic stabilizer with exact toy
recovery, plus a zero-error `O(n^3)` rank distinguisher and rank-drop projection. MF03:
`P3-pub` rejected by R2; `P3-orc` collapses by exact sparse interpolation (`2s` oracle
queries/output) to `P3-pub`; hidden grading is not identifiable from the recovered map; no
support-hiding oracle representation is compatible with public evaluation. No `V27-MF04` is
created; no cross-candidate reduction from a standard hard problem is established. C01
DISPROVEN, C02 PROPOSED/UNRESOLVED, C03 UNKNOWN/UNRESOLVED, C04-A REJECTED, C04-B REJECTED,
C04-C UNRESOLVED/NOT SELECTED are preserved. Registry/manifest/attack templates/requirements
and Rust sources are unchanged; KEM/SIG remain `not_instantiated`. No novelty, proof, security,
post-quantum security, or superiority over ML-KEM/HQC claim is made. B3.6 is not started.

## 16. Batch 3.6 extension — fresh mathematical territories (prior-art verification ledger)

Batch 3.6 opens eight fresh mathematical territories T1–T8 independently of B3.4/B3.5 algebraic
objects (no revival or reparameterization of `V27-MF01`–`V27-MF03`), records prior art with
explicit verification-depth labels, and attacks each territory adversarially. Full record:
`docs/research/V27-DSR-B3.6-FRESH_MATHEMATICAL_DIRECTION_DISCOVERY.md`; reproducible toy checks:
`docs/research/b36_territory_checks.py` (12 checks G1a–G8b, `12/12` passing).

**New primary sources verified in B3.6 (24 records: 1 `FULL-TEXT VERIFIED`,
7 `ABSTRACT VERIFIED`, 15 `METADATA ONLY`, 1 `NOT VERIFIED` excluded lead):**

- `FULL-TEXT VERIFIED`: Lackenby, arXiv `1604.00290v3` (DOI `10.48550/arXiv.1604.00290`) —
  Thm 1.1 Knottedness ∈ NP; Thm 1.3 Classical knot genus ∈ NP; Thm 1.5 Thurston norm ∈ NP;
  Thm 1.8 Knottedness in 3-manifolds ∈ `NP ∩ coNP`; Cor. 1.2 NP-completeness would imply
  `NP = coNP`; Thm 1.4 conditional barrier. **Does not establish** unknot recognition ∈ P,
  NP-completeness (argues against it), or cryptographic hardness.
- `ABSTRACT VERIFIED`: Pitt & Warmuth 1993 (`10.1145/138027.138042`, no `opt^k` poly-time
  approximation of minimum consistent DFA unless `P≠NP`; no active-query lower bound);
  Hass–Lagarias–Pippenger 1999 (`10.1145/301970.301971`, UNKNOTTING ∈ NP, knot genus ∈ PSPACE);
  Scott & Short 2014 (`10.2140/agt.2014.14.2431`, homeomorphism algorithms for closed geometric
  3-manifolds); Babai STOC '16 (`10.1145/2897518.2897542`, GI/SI/CI quasipolynomial; does not prove GI ∈ P);
  Shamir 1979 (`10.1145/359168.359176`, `(k,n)` threshold sharing; information-theoretic only);
  Blum–Kalai–Wasserman 2003 (`10.1145/792538.792543`, subexponential LPN learning, poly for
  `O(log n log log n)` relevant bits; does not prove LPN hardness at cryptographic dimensions);
  Jerrum & Sinclair 1989 (`10.1137/0218077`, FPRAS for dense and almost-all sparse permanent via
  rapidly mixing chain; rapid mixing is an algorithmic tool, not a hardness source).
- `METADATA ONLY` (bibliographic record verified; theorem text not audited here): Angluin 1987
  (`10.1016/0890-5401(87)90052-6`); Gold 1978 (`10.1016/s0019-9958(78)90562-4`);
  Moore 1990 (`10.1103/physrevlett.64.2354`); Voorhees 1988 (`10.1007/bf01223374`);
  Williams 1973 (`10.2307/1970908`); Kim & Roush 1999 (`10.2307/120975`, ERA 1997
  `10.1090/s1079-6762-97-00032-2`); Massey 1969 (`10.1109/TIT.1969.1054260`, BM algorithm
  verified constructively by check G3b); Shannon 1949 (`10.1002/j.1538-7305.1949.tb00928.x`);
  Candès & Tao 2006 (`10.1109/tit.2006.885507`); Viterbi 1967 (`10.1109/TIT.1967.1054010`);
  Forney 1974 (`10.1016/s0019-9958(74)90870-5`); Baum & Petrie 1966
  (`10.1214/aoms/1177699147`); Alon–Krivelevich–Sudakov 1998
  (`10.1002/(sici)1098-2418(199810/12)13:3/4<457::aid-rsa14>3.0.co;2-w`); Friedgut 1999
  (`10.1090/s0894-0347-99-00305-7`); Lovász 1980 (`10.1016/0095-8956(80)90066-0`, matroid
  matching); Dyer & Frieze 1988 (`10.1137/0217060`, #P-hard polyhedron volume).
- `NOT VERIFIED` (excluded lead, used as evidence nowhere): recalled 2D CA predecessor
  NP-completeness attribution; bibliographic lookup did not confirm authors/title/DOI.

**Reused B3.3/B3.4 anchors (not re-audited):** Grochow–Qiao–Tang 2022 and Li–Li–Qiao–Tao–Wang
2026 (`FULL-TEXT VERIFIED`), Impagliazzo–Levin 1990 (`METADATA ONLY`), Grover 1996 / Shor 1997
(`METADATA ONLY`).

**B3.6 disposition:** T1 dynamical systems/discrete evolution (DFA, 1D CA) =
`KNOWN PROBLEM / NOT ORIGINAL`; T2 combinatorial topology/discrete geometry = `REJECTED`;
T3 nonlinear dynamical/symbolic systems (SFT, FSR) = `KNOWN PROBLEM / NOT ORIGINAL`;
T4 information-theoretic reconstruction = `KNOWN PROBLEM / NOT ORIGINAL`;
T5 discrete probability/stochastic processes = `KNOWN PROBLEM / NOT ORIGINAL`;
T6 justified combinations (transducer + noisy channel) = `REJECTED`;
T7 finite geometries/designs/matroids = `REJECTED`;
T8 average-case CSP/planted optimization = `KNOWN PROBLEM / NOT ORIGINAL`.
Aggregate: 6 `KNOWN PROBLEM / NOT ORIGINAL`, 2 `REJECTED`, 0 `PROVISIONAL RESEARCH CANDIDATE`,
no `V27-MF04`, no cross-candidate hardness reduction, no viable foundation found. Decisive
algorithmic breaks include observation-table DFA recovery (G1a), de Bruijn predecessor DP (G1b),
polynomial homology invariants (G2), zeta/word-count filter and Berlekamp–Massey (G3a/G3b),
exact Shamir threshold with no sub-threshold computational gap (G4), Viterbi/Markov DP (G5a/G5b),
exact product-trellis MAP for the justified composition (G6), Fano quadrangle canonical
labelling (G7), and elementary DPLL/greedy recovery on planted toy CSPs (G8a/G8b).
C01 DISPROVEN, C02 PROPOSED/UNRESOLVED, C03 UNKNOWN/UNRESOLVED, C04-A REJECTED, C04-B REJECTED,
C04-C UNRESOLVED/NOT SELECTED are preserved. Registry/manifest/attack templates/requirements
and Rust sources are unchanged; KEM/SIG remain `not_instantiated`. No novelty, proof, security,
post-quantum security, or superiority over ML-KEM/HQC claim is made. B3.7 is not started.
