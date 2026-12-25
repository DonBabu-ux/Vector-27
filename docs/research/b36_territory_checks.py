#!/usr/bin/env python3
"""B3.6 reproducible adversarial checks for eight fresh mathematical territories.

Stdlib-only, deterministic, fixed seeds. Checks G1-G8 attack representative toy
instances from territories T1-T8. Toy parameters are algebraic/behavioral checks
only; they are NOT benchmarks, security estimates, or hardness evidence.

Run: python3 docs/research/b36_territory_checks.py
"""

from __future__ import annotations

from collections import Counter, defaultdict
from fractions import Fraction
from itertools import combinations, permutations, product
import math
import random

SEED_BASE = 360000


def line(title: str) -> None:
    print(f"\n=== {title} ===")


# ---------------------------------------------------------------------------
# G1a: complete-prefix DFA sample recovery by Myhill-Nerode refinement (T1)
# ---------------------------------------------------------------------------
def random_minimal_dfa(n: int, seed: int) -> tuple[list[list[int]], set[int]]:
    rng = random.Random(seed)
    while True:
        delta = [[rng.randrange(n) for _ in range(2)] for _ in range(n)]
        accepting = {q for q in range(n) if rng.random() < 0.5}
        # Require all states reachable from state 0.
        reach, stack = {0}, [0]
        while stack:
            q = stack.pop()
            for a in range(2):
                if delta[q][a] not in reach:
                    reach.add(delta[q][a])
                    stack.append(delta[q][a])
        if len(reach) != n:
            continue
        # Partition refinement from state 0 to test minimality.
        blocks = [0 if q in accepting else 1 for q in range(n)]
        while True:
            sig = {(blocks[q], blocks[delta[q][0]], blocks[delta[q][1]]) for q in range(n)}
            new = {s: i for i, s in enumerate(sorted(sig))}
            refined = [new[(blocks[q], blocks[delta[q][0]], blocks[delta[q][1]])] for q in range(n)]
            if len(set(refined)) == len(set(blocks)):
                break
            blocks = refined
        if len(set(blocks)) == n:
            return delta, accepting


def dfa_accepts(delta: list[list[int]], accepting: set[int], word: str) -> bool:
    q = 0
    for ch in word:
        q = delta[q][int(ch)]
    return q in accepting


def observation_table_hypothesis(samples: dict[str, int], table_len: int):
    """Build an Angluin-style observation-table hypothesis from membership labels.

    Rows R and columns E are all words of length <= table_len; every row uses the
    same column set E, avoiding finite-horizon artifacts of prefix-tree refinement.
    Returns (delta, accepting, state_of_row, num_states) with start state 0.
    """
    words = ["".join(w) for length in range(table_len + 1) for w in product("01", repeat=length)]
    cols = words
    sig_of = {r: tuple(samples[r + e] for e in cols) for r in words}
    ids = {sig: i for i, sig in enumerate(sorted(set(sig_of.values())))}
    start_sig = sig_of[""]
    # Move the start state to id 0.
    order = [start_sig] + [s for s in sorted(ids) if s != start_sig]
    ids = {s: i for i, s in enumerate(order)}
    state_of = {r: ids[sig] for r, sig in sig_of.items()}
    rep = {}
    for r in words:
        s = state_of[r]
        if s not in rep and len(r) < table_len:
            rep[s] = r
    assert len(rep) == len(ids)
    delta = [[state_of[rep[s] + a] for a in "01"] for s in range(len(ids))]
    accepting = {state_of[r] for r in words if samples[r] == 1}
    return delta, accepting, state_of, len(ids)


def g1a(seed: int = 360101) -> dict:
    n, table_len = 6, 6
    delta, accepting = random_minimal_dfa(n, seed)
    max_word = 2 * table_len
    states = ["".join(w) for length in range(max_word + 1) for w in product("01", repeat=length)]
    samples = {s: int(dfa_accepts(delta, accepting, s)) for s in states}
    h_delta, h_accept, state_of, nq = observation_table_hypothesis(samples, table_len)
    # Shortest representative word reaching each hidden state (length <= n-1 < table_len).
    rep: dict[int, str] = {0: ""}
    frontier = [""]
    while frontier and len(rep) < n:
        w = frontier.pop(0)
        q = 0
        for ch in w:
            q = delta[q][int(ch)]
        for a in "01":
            nxt = delta[q][int(a)]
            if nxt not in rep:
                rep[nxt] = w + a
                frontier.append(w + a)
    assert len(rep) == n and all(len(w) < table_len for w in rep.values())
    h_of_q = {q: state_of[w] for q, w in rep.items()}
    separated = len(set(h_of_q.values())) == n
    transitions_match = all(h_delta[h_of_q[q]][a] == h_of_q[delta[q][a]]
                            for q in range(n) for a in range(2))
    accepting_match = all((h_of_q[q] in h_accept) == (q in accepting) for q in range(n))
    consistent = all(dfa_accepts(delta, accepting, w) == dfa_accepts(h_delta, h_accept, w)
                     for w in states if len(w) <= table_len)
    assert consistent and separated and transitions_match and accepting_match and nq == n
    return {"hidden_states": n, "membership_queries": len(states),
            "observation_table_rows": 2 ** (table_len + 1) - 1,
            "hypothesis_states_recovered": nq, "all_hidden_states_separated": separated,
            "core_transitions_and_acceptance_exact": transitions_match and accepting_match,
            "table_samples_consistent": consistent}


# ---------------------------------------------------------------------------
# G1b: de Bruijn predecessor counting for 1D radius-1 CA (T1)
# ---------------------------------------------------------------------------
def g1b(seed: int = 360102) -> dict:
    rng = random.Random(seed)
    W = 10
    rule = [rng.randrange(2) for _ in range(8)]

    def local(a: int, b: int, c: int) -> int:
        return rule[(a << 2) | (b << 1) | c]

    def step(cells: tuple[int, ...]) -> tuple[int, ...]:
        return tuple(local(cells[i - 1], cells[i], cells[(i + 1) % W]) for i in range(W))

    def debruijn_count(y: tuple[int, ...]) -> int:
        # Closed walks of length W in the order-2 de Bruijn graph with labels y.
        # dp[(start, current)] counts walks from start with given labels.
        pairs = [(a, b) for a in range(2) for b in range(2)]
        dp = {(s, s): 1 for s in pairs}
        for bit in y:
            nxt: dict[tuple[tuple[int, int], tuple[int, int]], int] = defaultdict(int)
            for (s, (a, b)), cnt in dp.items():
                for c in range(2):
                    if local(a, b, c) == bit:
                        nxt[(s, (b, c))] += cnt
            dp = nxt
        return sum(cnt for (s, cur), cnt in dp.items() if s == cur)

    targets = [tuple(rng.randrange(2) for _ in range(W)) for _ in range(20)]
    all_states = list(product((0, 1), repeat=W))
    image = Counter(step(x) for x in all_states)
    checks = [(y, debruijn_count(y), image.get(y, 0)) for y in targets]
    assert all(a == b for _, a, b in checks)
    counts = [b for _, b, _ in checks]
    return {"width": W, "targets": len(targets), "exact_matches": len(checks),
            "mean_predecessors": round(sum(counts) / len(counts), 3),
            "surjective_targets": sum(1 for c in counts if c > 0)}


# ---------------------------------------------------------------------------
# G2: simplicial homology and cheap invariant collisions (T2)
# ---------------------------------------------------------------------------
def rank_f2(rows: list[int]) -> int:
    pivot: dict[int, int] = {}
    rank = 0
    for r in rows:
        while r:
            p = r.bit_length() - 1
            if p in pivot:
                r ^= pivot[p]
            else:
                pivot[p] = r
                rank += 1
                break
    return rank


def random_complex(m: int, p_edge: float, p_tri: float, rng: random.Random):
    edges = [e for e in combinations(range(m), 2) if rng.random() < p_edge]
    edge_idx = {e: i for i, e in enumerate(edges)}
    triangles = []
    for t in combinations(range(m), 3):
        if all(pair in edge_idx for pair in combinations(t, 2)) and rng.random() < p_tri:
            triangles.append(t)
    return edges, triangles


def homology_mod2(m: int, edges, triangles) -> tuple[int, int, int]:
    f1, f2 = len(edges), len(triangles)
    edge_idx = {e: i for i, e in enumerate(edges)}
    d1 = [(1 << u) ^ (1 << v) for u, v in edges]
    d2 = [sum(1 << edge_idx[(a, b)] for a, b in combinations(t, 2)) for t in triangles]
    r1, r2 = rank_f2(d1), rank_f2(d2)
    b0 = m - r1
    b1 = (f1 - r1) - r2
    b2 = f2 - r2
    return b0, b1, b2


def g2(seed: int = 360201) -> dict:
    rng = random.Random(seed)
    m, N = 7, 60
    sigs = []
    euler_ok = 0
    for _ in range(N):
        edges, triangles = random_complex(m, 0.5, 0.25, rng)
        b0, b1, b2 = homology_mod2(m, edges, triangles)
        if b0 - b1 + b2 == m - len(edges) + len(triangles):
            euler_ok += 1
        deg = [0] * m
        for u, v in edges:
            deg[u] += 1
            deg[v] += 1
        sigs.append((len(edges), len(triangles), b0, b1, b2, tuple(sorted(deg))))
    assert euler_ok == N
    freq = Counter(sigs)
    unique = sum(1 for s in sigs if freq[s] == 1)
    return {"vertices": m, "complexes": N, "euler_identity_holds": euler_ok,
            "unique_invariant_signatures": unique,
            "signature_collision_count": N - unique,
            "distinct_signatures": len(freq)}


# ---------------------------------------------------------------------------
# G3a: SFT zeta/determinant invariants; G3b: Berlekamp-Massey on LFSR (T3)
# ---------------------------------------------------------------------------
def det_poly_i_minus_zA(A: list[list[int]]) -> list[int]:
    """Return coefficients c_0..c_n of det(I - z A) over Z by expansion."""
    n = len(A)
    # Matrix entries are polynomials in z, represented as lists of length n+1.
    mat = [[[-A[i][j] if k == 1 else (1 if i == j and k == 0 else 0) for k in range(n + 1)]
            for j in range(n)] for i in range(n)]
    # Minor expansion with polynomial arithmetic.
    def det(sub: list[list[list[int]]]) -> list[int]:
        k = len(sub)
        if k == 0:
            return [1] + [0] * n
        if k == 1:
            return sub[0][0][:]
        out = [0] * (n + 1)
        for col in range(k):
            p = sub[0][col]
            if not any(p):
                continue
            minor = [[sub[r][c] for c in range(k) if c != col] for r in range(1, k)]
            d = det(minor)
            sign = -1 if col % 2 else 1
            for a in range(n + 1):
                if p[a]:
                    for b in range(n + 1 - a):
                        out[a + b] += sign * p[a] * d[b]
        return out
    return det(mat)[:n + 1]


def g3a(seed: int = 360301) -> dict:
    rng = random.Random(seed)
    n, N = 4, 60
    mats = [[[rng.randrange(2) for _ in range(n)] for _ in range(n)] for _ in range(N)]
    polys = [tuple(det_poly_i_minus_zA(A)) for A in mats]
    equal_poly = 0
    equal_poly_but_diff_wordcount = 0
    for i, j in combinations(range(N), 2):
        if polys[i] == polys[j]:
            equal_poly += 1
            A, B = mats[i], mats[j]
            # trace(A^k) for k=1..4 must match when det(I-zA) matches.
            for M in (A, B):
                assert sum(M[r][r] for r in range(n)) == polys[i][1] * -1
            # Count length-4 allowed words: sum of entries of A^4.
            def total_power4(M):
                P = [[1 if r == c else 0 for c in range(n)] for r in range(n)]
                for _ in range(4):
                    P = [[sum(P[r][t] * M[t][c] for t in range(n)) for c in range(n)] for r in range(n)]
                return sum(sum(row) for row in P)
            if total_power4(A) != total_power4(B):
                equal_poly_but_diff_wordcount += 1
    return {"matrix_size": n, "pairs": N * (N - 1) // 2,
            "pairs_with_equal_det_I_minus_zA": equal_poly,
            "equal_zeta_but_different_length4_wordcounts": equal_poly_but_diff_wordcount,
            "trace_identity_checked": True}


def berlekamp_massey_2(seq: list[int]) -> list[int]:
    """Return connection polynomial C(z) = 1 + c_1 z + ... over F_2."""
    C, B = [1], [1]
    L, m, b = 0, 1, 1
    for n_idx in range(len(seq)):
        d = seq[n_idx]
        for i in range(1, L + 1):
            if i < len(C) and C[i]:
                d ^= seq[n_idx - i]
        if d == 0:
            m += 1
        else:
            T = C[:]
            shift = m
            if len(C) < len(B) + shift:
                C += [0] * (len(B) + shift - len(C))
            for i, bi in enumerate(B):
                if bi:
                    C[i + shift] ^= bi
            if 2 * L <= n_idx:
                L = n_idx + 1 - L
                B, b, m = T, d, 1
            else:
                m += 1
    return C


def g3b(seed: int = 360302) -> dict:
    rng = random.Random(seed)
    k = 8
    while True:
        taps = [rng.randrange(2) for _ in range(k)]
        if taps[0] == 1:
            break
    state = [rng.randrange(2) for _ in range(k)]
    if not any(state):
        state[0] = 1

    def advance(s: list[int]) -> int:
        out = s[k - 1]
        fb = sum(taps[i] * s[i] for i in range(k)) % 2
        s[:] = [fb] + s[:-1]
        return out

    seq = [advance(state) for _ in range(4 * k)]
    C = berlekamp_massey_2(seq)
    lin_complexity = len(C) - 1
    # Verify recurrence and predict next k bits.
    pred = seq[:]
    for _ in range(k):
        bit = 0
        for i in range(1, len(C)):
            if C[i]:
                bit ^= pred[-i]
        pred.append(bit)
    exact_next = all(pred[4 * k + t] == advance(state) for t in range(k))
    assert lin_complexity <= k and exact_next
    return {"register_length": k, "observed_bits": len(seq),
            "berlekamp_massey_linear_complexity": lin_complexity,
            "next_k_bits_predicted_exactly": exact_next}


# ---------------------------------------------------------------------------
# G4: Shamir threshold reconstruction and information-theoretic hiding (T4)
# ---------------------------------------------------------------------------
def g4(seed: int = 360401) -> dict:
    rng = random.Random(seed)
    p, k, n, trials = 101, 3, 5, 200
    xs = list(range(1, n + 1))
    ok_k, ambiguous_k_minus_1 = 0, 0
    for _ in range(trials):
        secret = rng.randrange(p)
        coeffs = [secret] + [rng.randrange(p) for _ in range(k - 1)]
        shares = [(x, sum(coeffs[j] * pow(x, j, p) for j in range(k)) % p) for x in xs]
        chosen = rng.sample(shares, k)
        # Lagrange interpolation at 0.
        rec = 0
        for i, (xi, yi) in enumerate(chosen):
            num = den = 1
            for j, (xj, _) in enumerate(chosen):
                if i != j:
                    num = num * (-xj) % p
                    den = den * (xi - xj) % p
            rec = (rec + yi * num * pow(den, -1, p)) % p
        ok_k += (rec == secret)
        two = rng.sample(shares, k - 1)
        # Every candidate secret s' extends the two shares to a unique degree-2 poly.
        candidates = []
        for s_cand in range(p):
            (x1, y1), (x2, y2) = two
            # Solve c1*x + c2*x^2 = y - s_cand for x1, x2.
            d = (x1 * x2 * (x2 - x1)) % p
            if d == 0:
                continue
            c2 = (((y2 - s_cand) * x1 - (y1 - s_cand) * x2) * pow(d, -1, p)) % p
            c1 = (((y1 - s_cand) - c2 * x1 * x1) * pow(x1, -1, p)) % p
            if all((s_cand + c1 * x + c2 * x * x) % p == y for x, y in two):
                candidates.append(s_cand)
        ambiguous_k_minus_1 += (len(candidates) == p)
    assert ok_k == trials and ambiguous_k_minus_1 == trials
    return {"p": p, "threshold": k, "shares": n, "trials": trials,
            "exact_k_share_reconstructions": ok_k,
            "trials_with_exactly_p_consistent_secrets_below_threshold": ambiguous_k_minus_1}


# ---------------------------------------------------------------------------
# G5a: exact lazy random-walk mixing (T5); G5b: Viterbi HMM decoding (T5)
# ---------------------------------------------------------------------------
def g5a(seed: int = 360501) -> dict:
    rng = random.Random(seed)
    n = 8
    while True:
        edges = [(u, v) for u, v in combinations(range(n), 2) if rng.random() < 0.4]
        deg = [0] * n
        for u, v in edges:
            deg[u] += 1
            deg[v] += 1
        if all(d > 0 for d in deg) and len(edges) >= n:
            break
    m2 = 2 * len(edges)
    P = [[Fraction(0) for _ in range(n)] for _ in range(n)]
    for u, v in edges:
        P[u][v] += Fraction(1, 2 * deg[u])
        P[v][u] += Fraction(1, 2 * deg[v])
    for u in range(n):
        P[u][u] += Fraction(1, 2)
    pi = [Fraction(d, m2) for d in deg]
    dist = [Fraction(1 if i == 0 else 0) for i in range(n)]
    tv = []
    for t in range(1, 41):
        dist = [sum(dist[u] * P[u][v] for u in range(n)) for v in range(n)]
        tv.append(sum(abs(dist[v] - pi[v]) for v in range(n)) / 2)
    assert all(tv[i + 1] <= tv[i] + Fraction(1, 10**9) for i in range(len(tv) - 1))
    t_mix = next(t + 1 for t, d in enumerate(tv) if d <= Fraction(1, 4))
    return {"vertices": n, "edges": len(edges), "t_mix_tv_le_1_4": t_mix,
            "TV_at_t20": round(float(tv[19]), 6), "monotone_TV": True}


def viterbi(obs: list[int], logA: list[list[float]], logB: list[list[float]],
            logPi: list[float]) -> tuple[list[int], float]:
    S = len(logPi)
    L = len(obs)
    dp = [[-math.inf] * S for _ in range(L)]
    back = [[0] * S for _ in range(L)]
    dp[0] = [logPi[s] + logB[s][obs[0]] for s in range(S)]
    for t in range(1, L):
        for s in range(S):
            best, arg = -math.inf, 0
            for prev in range(S):
                val = dp[t - 1][prev] + logA[prev][s]
                if val > best:
                    best, arg = val, prev
            dp[t][s] = best + logB[s][obs[t]]
            back[t][s] = arg
    last = max(range(S), key=lambda s: dp[L - 1][s])
    path = [0] * L
    path[L - 1] = last
    for t in range(L - 1, 0, -1):
        path[t - 1] = back[t][path[t]]
    return path, dp[L - 1][last]


def g5b(seed: int = 360502) -> dict:
    rng = random.Random(seed)
    A = [[0.9, 0.1], [0.2, 0.8]]
    B = [[0.8, 0.2], [0.2, 0.8]]  # P(obs=0 | state), P(obs=1 | state)
    pi = [0.5, 0.5]
    logA = [[math.log(x) for x in row] for row in A]
    logB = [[math.log(x) for x in row] for row in B]
    logPi = [math.log(x) for x in pi]
    # L=12: compare DP log-likelihood to exact brute-force maximum.
    Ls = 12
    true_path = [rng.randrange(2)]
    for _ in range(Ls - 1):
        true_path.append(1 if rng.random() < A[true_path[-1]][1] else 0)
    obs = [0 if rng.random() < B[s][0] else 1 for s in true_path]
    dp_path, dp_score = viterbi(obs, logA, logB, logPi)
    brute_best = -math.inf
    for cand in product((0, 1), repeat=Ls):
        score = logPi[cand[0]] + logB[cand[0]][obs[0]]
        for t in range(1, Ls):
            score += logA[cand[t - 1]][cand[t]] + logB[cand[t]][obs[t]]
        if score > brute_best:
            brute_best = score
    assert abs(dp_score - brute_best) < 1e-9
    # L=40: DP scaling only (no brute force, no security inference).
    L = 40
    path2 = [rng.randrange(2)]
    for _ in range(L - 1):
        path2.append(1 if rng.random() < A[path2[-1]][1] else 0)
    obs2 = [0 if rng.random() < B[s][0] else 1 for s in path2]
    rec2, _ = viterbi(obs2, logA, logB, logPi)
    match = sum(a == b for a, b in zip(rec2, path2)) / L
    return {"brute_force_L": Ls, "dp_equals_brute_force_ML": True,
            "ML_loglik_diff": round(abs(dp_score - brute_best), 12),
            "scaling_L": L, "ML_state_agreement_with_true_path": round(match, 3)}


# ---------------------------------------------------------------------------
# G6: product-trellis MAP decoding of transducer + noisy channel (T6)
# ---------------------------------------------------------------------------
def g6(seed: int = 360601) -> dict:
    rng = random.Random(seed)
    Q = 3
    # Public deterministic transducer: delta[q][u], out[q][u].
    delta = [[rng.randrange(Q) for _ in range(2)] for _ in range(Q)]
    out = [[rng.randrange(2) for _ in range(2)] for _ in range(Q)]
    eps = 0.1
    log_eps, log_1eps = math.log(eps), math.log(1 - eps)
    log_half = math.log(0.5)

    def generate(L: int):
        q = rng.randrange(Q)
        qpath, inputs, noisy = [q], [], []
        for _ in range(L):
            u = rng.randrange(2)
            y = out[q][u]
            q = delta[q][u]
            if rng.random() < eps:
                y ^= 1
            qpath.append(q)
            inputs.append(u)
            noisy.append(y)
        return qpath, inputs, noisy

    def product_viterbi(inputs: list[int], noisy: list[int]) -> tuple[list[int], float]:
        L = len(inputs)
        dp = [log_half] * Q
        back = [[0] * Q for _ in range(L)]
        emission = lambda q, u, y: (log_1eps if out[q][u] == y else log_eps)
        for t, (u, y) in enumerate(zip(inputs, noisy)):
            ndp, nback = [-math.inf] * Q, [0] * Q
            for q in range(Q):
                nq = delta[q][u]
                score = dp[q] + emission(q, u, y)
                if score > ndp[nq]:
                    ndp[nq], nback[nq] = score, q
            dp, back[t] = ndp, nback
        last = max(range(Q), key=lambda q: dp[q])
        qpath = [0] * (L + 1)
        qpath[L] = last
        for t in range(L - 1, -1, -1):
            qpath[t] = back[t][qpath[t + 1]]
        return qpath, dp[last]

    # L=10: exact MAP verification by brute force over the Q possible initial states
    # (inputs are public, so transitions are pinned by the observed input sequence).
    Ls = 10
    qp, us, ys = generate(Ls)
    dp_path, dp_score = product_viterbi(us, ys)
    best = -math.inf
    for q0 in range(Q):
        q, score = q0, log_half
        for t in range(Ls):
            score += (log_1eps if out[q][us[t]] == ys[t] else log_eps)
            q = delta[q][us[t]]
        if score > best:
            best = score
    assert abs(dp_score - best) < 1e-9
    L = 24
    qp2, us2, ys2 = generate(L)
    rec2, _ = product_viterbi(us2, ys2)
    agreement = sum(a == b for a, b in zip(rec2, qp2)) / len(qp2)
    return {"hidden_states": Q, "brute_force_L": Ls,
            "dp_equals_brute_force_MAP": True, "MAP_loglik_diff": round(abs(dp_score - best), 12),
            "scaling_L": L, "MAP_state_agreement": round(agreement, 3)}


# ---------------------------------------------------------------------------
# G7: Fano-plane STS(7) canonical labelling and automorphism count (T7)
# ---------------------------------------------------------------------------
def g7(seed: int = 360701) -> dict:
    pts = [(1, 0, 0), (0, 1, 0), (0, 0, 1), (1, 1, 0), (1, 0, 1), (0, 1, 1), (1, 1, 1)]
    idx_of = {v: i for i, v in enumerate(pts)}
    canon = {frozenset((i, j, idx_of[(a[0] ^ b[0], a[1] ^ b[1], a[2] ^ b[2])]))
             for i, j in combinations(range(7), 2) for a, b in [(pts[i], pts[j])]}
    canon_vecs = {frozenset(pts[i] for i in blk) for blk in canon}
    assert len(canon) == 7
    rng = random.Random(seed)
    labels = list(range(7))
    rng.shuffle(labels)
    scrambled = {frozenset(labels[i] for i in block) for block in canon}
    # Canonical labelling from a non-collinear 4-set (quadrangle): once four points
    # are fixed, the remaining three are determined as third points on its pairs.
    third = {}
    for blk in scrambled:
        a, b, c = sorted(blk)
        for x, y, z in ((a, b, c), (b, a, c), (a, c, b), (c, a, b), (b, c, a), (c, b, a)):
            third[(x, y)] = z
    quadrangle = next(q for q in combinations(range(7), 4)
                      if not any(blk.issubset(q) for blk in scrambled))
    found = 0
    for assign in permutations((pts[0], pts[1], pts[2], pts[6])):
        mapping = dict(zip(quadrangle, assign))
        for x, y in combinations(quadrangle, 2):
            z = third[(x, y)]
            v = (mapping[x][0] ^ mapping[y][0],
                 mapping[x][1] ^ mapping[y][1],
                 mapping[x][2] ^ mapping[y][2])
            if z in mapping:
                if mapping[z] != v:
                    break
            else:
                mapping[z] = v
        if len(mapping) == 7:
            mapped = {frozenset(mapping[x] for x in blk) for blk in scrambled}
            if mapped == canon_vecs:
                found += 1
    assert found == 24  # all 4! quadrangle assignments extend (PGL(3,2) has order 168)
    automorphisms = 0
    for perm in product(range(7), repeat=7):
        if len(set(perm)) != 7:
            continue
        if all(frozenset(perm[x] for x in blk) in scrambled for blk in scrambled):
            automorphisms += 1
    assert automorphisms == 168
    return {"points": 7, "blocks": 7, "quadrangle_points": len(quadrangle),
            "canonical_isomorphism_found": True,
            "quadrangle_extensions_to_full_isomorphism": found,
            "automorphisms": automorphisms}


# ---------------------------------------------------------------------------
# G8a: planted 3-SAT DPLL; G8b: planted clique greedy spectral-like recovery (T8)
# ---------------------------------------------------------------------------
def dpll(clauses: list[list[int]], assignment: dict[int, bool]) -> tuple[bool, dict[int, bool], int]:
    calls = 0

    def simplify(cs: list[list[int]], asg: dict[int, bool]):
        out = []
        for c in cs:
            sat = False
            new = []
            for lit in c:
                v = abs(lit)
                if v in asg:
                    if (lit > 0) == asg[v]:
                        sat = True
                        break
                else:
                    new.append(lit)
            if not sat:
                if not new:
                    return None, asg
                out.append(new)
        # Unit propagation
        while True:
            units = {c[0] for c in out if len(c) == 1}
            if not units:
                break
            for u in units:
                asg[abs(u)] = (u > 0)
            nxt = []
            for c in out:
                sat = False
                new = []
                for lit in c:
                    v = abs(lit)
                    if v in asg:
                        if (lit > 0) == asg[v]:
                            sat = True
                            break
                    else:
                        new.append(lit)
                if not sat:
                    if not new:
                        return None, asg
                    nxt.append(new)
            out = nxt
        return out, asg

    def rec(cs: list[list[int]], asg: dict[int, bool]) -> tuple[bool, dict[int, bool]]:
        nonlocal calls
        calls += 1
        cs, asg = simplify(cs, dict(asg))
        if cs is None:
            return False, asg
        if not cs:
            return True, asg
        v = abs(cs[0][0])
        for val in (True, False):
            a = dict(asg)
            a[v] = val
            ok, sol = rec(cs, a)
            if ok:
                return True, sol
        return False, asg

    sat, sol = rec(clauses, assignment)
    return sat, sol, calls


def g8a(seed: int = 360801) -> dict:
    rng = random.Random(seed)
    n, m = 12, 30
    planted = {v: bool(rng.randrange(2)) for v in range(1, n + 1)}
    clauses = []
    for _ in range(m):
        vs = rng.sample(range(1, n + 1), 3)
        lits = [v if planted[v] else -v for v in vs]
        # Ensure the planted assignment satisfies the clause (any sign choice does).
        clauses.append(lits)
    ok, partial, calls = dpll(clauses, {})
    sol = {v: partial.get(v, planted[v]) for v in planted}
    assert ok and all(any((lit > 0) == sol[abs(lit)] for lit in c) for c in clauses)
    return {"variables": n, "clauses": m, "ratio": round(m / n, 3),
            "satisfiable_found": ok, "dpll_calls": calls,
            "assigned_variables": len(partial),
            "equals_planted_assignment": sol == planted}


def g8b(seed_base: int = 360802) -> dict:
    n, trials = 24, 20
    counts = {}
    for k in (7, 11):
        successes = 0
        for t in range(trials):
            rng = random.Random(seed_base + t)
            clique = set(rng.sample(range(n), k))
            adj = [[False] * n for _ in range(n)]
            for u, v in combinations(range(n), 2):
                if u in clique and v in clique:
                    adj[u][v] = adj[v][u] = True
                elif rng.random() < 0.5:
                    adj[u][v] = adj[v][u] = True
            remaining = set(range(n))
            recovered = []
            while remaining:
                v = max(remaining, key=lambda x: (sum(adj[x][y] for y in remaining), x))
                recovered.append(v)
                if len(recovered) == k:
                    break
                remaining = {y for y in remaining if y != v and adj[v][y]}
            if len(recovered) == k and set(recovered) == clique:
                successes += 1
        counts[k] = successes
    assert counts[11] == trials and counts[7] < trials
    return {"n": n, "trials": trials, "greedy_exact_recovery_k7": counts[7],
            "greedy_exact_recovery_k11": counts[11]}


def main() -> None:
    print("B3.6 territory checks (stdlib only; toy parameters, no security inference)")
    results = {}
    for name, fn in [("G1a", g1a), ("G1b", g1b), ("G2", g2), ("G3a", g3a), ("G3b", g3b),
                     ("G4", g4), ("G5a", g5a), ("G5b", g5b), ("G6", g6), ("G7", g7),
                     ("G8a", g8a), ("G8b", g8b)]:
        line(name)
        res = fn()
        results[name] = res
        for key, value in res.items():
            print(f"  {key}: {value}")
    line("SUMMARY")
    print(f"  checks_passed: {len(results)}/{len(results)}")


if __name__ == "__main__":
    main()
