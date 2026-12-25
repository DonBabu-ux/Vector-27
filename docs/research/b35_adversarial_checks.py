"""B3.5 adversarial checks for V27-MF01, V27-MF02, V27-MF03 (deterministic, stdlib only).

Reproduces B3.4 E1/E2/E3 by importing `b34_small_scale_checks` without modifying it,
then executes B3.5 attacks F1-F4. All experiments are finite-field algebraic checks at
toy parameters. They are NOT benchmarks, security estimates, or hardness claims.

Protocol for every experiment:
- Hypothesis: the precise structural or algorithmic claim under test.
- Model: normalized unit-cost F_q arithmetic; oracle queries counted separately where used.
- Parameters, seed, sample count: printed in the result line.
- Procedure: described in the experiment docstring and section of
  V27-DSR-B3.5-CANDIDATE_ELIMINATION_AND_HARDNESS_ASSESSMENT.md.
- Expected vs actual: asserted in code and printed.
- Limitations: toy parameters, no asymptotic runtime measurement, no security extrapolation.
"""
import itertools
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import b34_small_scale_checks as b34  # noqa: E402

P101 = 101


def inv(a, p):
    return b34.inv(a, p)


def transpose(A):
    return [[A[j][i] for j in range(len(A))] for i in range(len(A[0]))]


def mat_mul(A, B, p):
    return b34.mat_mul(A, B, p)


def mat_vec(A, v, p):
    return b34.mat_vec(A, v, p)


def det(A, p):
    return b34.det(A, p)


def rank(A, p):
    return b34.rank(A, p)


def prod(vals):
    r = 1
    for v in vals:
        r *= v
    return r


# ---------- shared algebraic helpers ----------
def pfaffian(A, p):
    """Pfaffian of an even-size skew-symmetric matrix by recursive expansion."""
    n = len(A)
    assert n % 2 == 0
    if n == 0:
        return 1
    if n == 2:
        return A[0][1] % p
    total = 0
    for j in range(1, n):
        sub = [[A[i][k] for k in range(n) if k not in (0, j)]
               for i in range(n) if i not in (0, j)]
        total = (total + (1 if j % 2 == 1 else -1) * A[0][j] * pfaffian(sub, p)) % p
    return total


def contraction(coeffs, x, n, p):
    """Skew-symmetric matrix of iota_x phi: (y,z) -> phi(x,y,z)."""
    M = [[0] * n for _ in range(n)]
    for (i, j, k), c in coeffs.items():
        for a, b, d, sgn in [(i, j, k, 1), (i, k, j, -1), (j, i, k, -1),
                             (j, k, i, 1), (k, i, j, 1), (k, j, i, -1)]:
            M[a][b] = (M[a][b] + sgn * c * x[d]) % p
    return M


def pfaffian_signed(phi, x, n, p):
    """(-1)^i Pf((iota_x phi) with row/col i deleted); adj(A) = pf pf^T."""
    M = contraction(phi, x, n, p)
    return [(-1) ** i * pfaffian([[M[r][c] for c in range(n) if c != i]
                                  for r in range(n) if r != i], p) % p for i in range(n)]


def tensor_action(phi, g, n, p):
    """(g.phi)_{abc} = sum_{i<j<k} phi_{ijk} det(g[rows i,j,k][cols a,b,c])."""
    out = {}
    for a in range(n):
        for b in range(a + 1, n):
            for c in range(b + 1, n):
                val = 0
                for (i, j, k), coeff in phi.items():
                    minor = [[g[i][a], g[i][b], g[i][c]],
                             [g[j][a], g[j][b], g[j][c]],
                             [g[k][a], g[k][b], g[k][c]]]
                    val = (val + coeff * b34.det3(minor, p)) % p
                out[(a, b, c)] = val
    return out


def sqrt_mod(a, p):
    a %= p
    for x in range(1, p):
        if (x * x) % p == a:
            return x
    return None


def nonsquare(p):
    return next(v for v in range(2, p) if sqrt_mod(v, p) is None)


def gram(B, A, p):
    return [[sum(B[i][t] * A[t][u] * B[j][u] for t in range(len(A)) for u in range(len(A))) % p
             for j in range(len(B))] for i in range(len(B))]


def diag_congruence(G, p):
    """P with P G P^T diagonal and nonzero diagonal (G nonsingular symmetric)."""
    k = len(G)
    if k == 0:
        return []

    def bil(M, u, v):
        return sum(u[a] * M[a][b] * v[b] for a in range(len(M)) for b in range(len(M))) % p

    basis = [[1 if t == i else 0 for t in range(k)] for i in range(k)]
    cand = next((u for u in basis if bil(G, u, u)), None)
    if cand is None:
        for i in range(k):
            for j in range(i + 1, k):
                u = basis[i][:]
                u[j] = 1
                if bil(G, u, u):
                    cand = u
                    break
            if cand:
                break
    assert cand is not None
    eqs = [[bil(G, cand, basis[j]) for j in range(k)]]
    comp = b34.nullspace(eqs, k, p)
    comp_vec = [[sum(c[t] * basis[t][j] for t in range(k)) % p for j in range(k)] for c in comp]
    assert len(comp_vec) == k - 1
    Pc = diag_congruence(gram(comp_vec, G, p), p)
    return [cand] + [[sum(Pc[i][t] * comp_vec[t][j] for t in range(k - 1)) % p
                      for j in range(k)] for i in range(k - 1)]


def whiten_sym(A, p):
    """W with W A W^T = diag(1..1, nu..nu, 0..0) for singular symmetric A over F_p, p odd."""
    n = len(A)
    rad = b34.nullspace(A, n, p)  # A symmetric => row/column radical coincide
    s = len(rad)
    C, fixed = [], [r[:] for r in rad]
    for i in range(n):
        if len(C) == n - s:
            break
        v = [1 if t == i else 0 for t in range(n)]
        R, _ = b34.rref(fixed + [v], n, p)
        if len(R) > len(fixed):
            C.append(v)
            fixed.append(v)
    assert len(C) == n - s
    G = gram(C, A, p)
    assert det(G, p) != 0
    P = diag_congruence(G, p)
    D = [[sum(P[i][t] * C[t][j] for t in range(n - s)) % p for j in range(n)]
         for i in range(n - s)]
    W = D + [r[:] for r in rad]
    diag = [sum(W[i][a] * A[a][b] * W[i][b] for a in range(n) for b in range(n)) % p
            for i in range(n)]
    # scale rows to 1 or nu (nonsquare), then reduce pairs (nu, nu) -> (1, 1)
    nu = nonsquare(p)
    for i in range(n - s):
        d = diag[i]
        e = 0 if sqrt_mod(d, p) is not None else 1
        t = sqrt_mod(d if e == 0 else d * inv(nu, p) % p, p)
        W[i] = [x * inv(t, p) % p for x in W[i]]
        diag[i] = 1 if e == 0 else nu
    nus = [i for i in range(n - s) if diag[i] == nu]
    for a, b in zip(nus[0::2], nus[1::2]):
        target = inv(nu, p)
        found = None
        for x in range(p):
            for y in range(p):
                if (x * x + y * y) % p == target:
                    found = [[x, y], [y, (-x) % p]]
                    break
            if found:
                break
        assert found is not None
        wa, wb = W[a][:], W[b][:]
        W[a] = [(found[0][0] * wa[t] + found[0][1] * wb[t]) % p for t in range(n)]
        W[b] = [(found[1][0] * wa[t] + found[1][1] * wb[t]) % p for t in range(n)]
        diag[a] = diag[b] = 1
    nus = [i for i in range(n - s) if diag[i] == nu]
    if nus and nus[0] != 0:
        W[0], W[nus[0]] = W[nus[0]], W[0]
        diag[0], diag[nus[0]] = diag[nus[0]], diag[0]
    Wfull = [[sum(W[i][a] * A[a][b] * W[j][b] for a in range(n) for b in range(n)) % p
              for j in range(n)] for i in range(n)]
    assert Wfull == [[diag[i] if i == j else 0 for j in range(n)] for i in range(n)]
    return W, diag


def moments_nd(points, n, p):
    m = len(points)
    mu = [sum(pt[i] for pt in points) * inv(m, p) % p for i in range(n)]
    centered = [[(pt[i] - mu[i]) % p for i in range(n)] for pt in points]
    M2 = [[sum(v[i] * v[j] for v in centered) % p for j in range(n)] for i in range(n)]
    M3 = [[[sum(v[i] * v[j] * v[k] for v in centered) % p for k in range(n)]
           for j in range(n)] for i in range(n)]
    return mu, M2, M3


def apply_tensor3(T, M3, n, p):
    return [[[sum(T[i][a] * T[j][b] * T[k][c] * M3[a][b][c]
                  for a in range(n) for b in range(n) for c in range(n)) % p
              for k in range(n)] for j in range(n)] for i in range(n)]


def affine_span_dim(points, n, p):
    v0 = points[0]
    diffs = [[(pt[i] - v0[i]) % p for i in range(n)] for pt in points[1:]]
    return len(b34.rref(diffs, n, p)[0])


def ortho_group_2d(J, p):
    """All A with A diag(J,1) A^T = diag(J,1) (canonical whitened moments convention)."""
    out = []
    ij = inv(J, p)
    for a in range(p):
        for b in range(p):
            if (J * a * a + b * b) % p == J:
                for eps in (1, -1):
                    out.append([[a, b], [eps * b * ij % p, (-eps * a) % p]])
    uniq = []
    for A in out:
        G = [[sum(A[i][t] * ([J, 1][t]) * A[j][t] for t in range(2)) % p
              for j in range(2)] for i in range(2)]
        if G == [[J, 0], [0, 1]] and A not in uniq:
            uniq.append(A)
    return uniq


def cube_roots(a, p):
    return [x for x in range(p) if x * x * x % p == a]


def eval_poly(coeffs, x, q):
    return sum(c * prod(pow(x[i], a[i], q) for i in range(len(x)))
               for a, c in coeffs.items()) % q


def primitive_root(p):
    phi = p - 1
    factors, x = set(), 2
    while x * x <= phi:
        if phi % x == 0:
            factors.add(x)
            while phi % x == 0:
                phi //= x
        x += 1
    if phi > 1:
        factors.add(phi)
    return next(g for g in range(2, p) if all(pow(g, (p - 1) // f, p) != 1 for f in factors))


def berlekamp_massey(seq, p):
    C, B = [1], [1]
    L, m, b = 0, 1, 1
    for n in range(len(seq)):
        d = (seq[n] + sum(C[i] * seq[n - i] for i in range(1, min(L, len(C) - 1) + 1))) % p
        if d == 0:
            m += 1
        elif 2 * L <= n:
            T = C[:]
            coef = d * inv(b, p) % p
            if len(B) + m > len(C):
                C += [0] * (len(B) + m - len(C))
            for i in range(len(B)):
                C[i + m] = (C[i + m] - coef * B[i]) % p
            L, B, b, m = n + 1 - L, T, d, 1
        else:
            coef = d * inv(b, p) % p
            if len(B) + m > len(C):
                C += [0] * (len(B) + m - len(C))
            for i in range(len(B)):
                C[i + m] = (C[i + m] - coef * B[i]) % p
            m += 1
    return C[:L + 1]


def prony_sparse(oracle, alpha, beta, lam, s, q):
    """Ben-Or/Tiwari/Prony sparse interpolation of a black-box polynomial over F_q."""
    n = len(beta)
    seq = [oracle([beta[i] * pow(alpha, j * lam[i], q) % q for i in range(n)])
           for j in range(2 * s)]
    C = berlekamp_massey(seq, q)
    L = len(C) - 1
    assert L <= s
    dlog = {pow(alpha, e, q): e for e in range(q - 1)}
    roots = [(dlog[X], X) for X in range(1, q)
             if sum(C[k] * pow(X, L - k, q) for k in range(L + 1)) % q == 0]
    assert len(roots) == L
    A = [[pow(X, j, q) for (_, X) in roots] for j in range(L)]
    R, piv = b34.rref([A[i][:] + [seq[i]] for i in range(L)], L + 1, q)
    assert piv == list(range(L))
    coeffs = [R[i][L] for i in range(L)]
    out = {}
    for (e, X), c in zip(roots, coeffs):
        rem, exponent = e, [0] * n
        for i in reversed(range(n)):
            exponent[i], rem = divmod(rem, lam[i])
        assert rem == 0
        # g(z) = F(beta_i z^{lam_i}) has coefficient c_alpha * beta^alpha
        out[tuple(exponent)] = c * inv(prod(pow(beta[i], exponent[i], q) for i in range(n)), q) % q
    return out, seq, L


# ---------- B3.4 reproduction ----------
def reproduce_b34():
    print("B3.4 reproduction (imported b34_small_scale_checks, unchanged):")
    b34.e1()
    b34.e2()
    b34.e3()


# ---------- F1: MF01 Pfaffian covariant, rank locus, n=3 collapse ----------
def f1_mf01():
    """Hypothesis: submaximal Pfaffian vector is a polynomial GL-covariant whose zero
    locus is the rank<=(n-3) contraction locus; at n=3 MF01 orbit inversion is trivial."""
    rng = random.Random(3501)
    n, p = 5, P101
    phi = {(i, j, k): rng.randrange(p) for i in range(n)
           for j in range(i + 1, n) for k in range(j + 1, n)}
    g = b34.rand_invertible(rng, n, p)
    phi2 = tensor_action(phi, g, n, p)
    d, gi = det(g, p), b34.inverse(g, p)
    ratios, zero_rhs = set(), 0
    for _ in range(200):
        x = [rng.randrange(p) for _ in range(n)]
        P1 = pfaffian_signed(phi, mat_vec(g, x, p), n, p)
        P2 = pfaffian_signed(phi2, x, n, p)
        rhs = [d * sum(gi[i][j] * P1[j] for j in range(n)) % p for i in range(n)]
        if all(rhs):
            ratios.add(tuple(P2[i] * inv(rhs[i], p) % p for i in range(n)))
        else:
            assert P2 == rhs
            zero_rhs += 1
    assert ratios == {(1, 1, 1, 1, 1)}
    print(f"F1a (MF01 covariant): n={n}, q={p}, seed=3501, 200 samples: "
          f"pf_s(g.phi)(x) = det(g) g^-1 pf_s(phi)(gx) exact: True; "
          f"ratio vectors={ratios}; zero-vector samples={zero_rhs}")

    rng2 = random.Random(3511)
    hist, agree = {}, 0
    for _ in range(400):
        x = [rng2.randrange(p) for _ in range(n)]
        r = rank(contraction(phi, x, n, p), p)
        z = all(v == 0 for v in pfaffian_signed(phi, x, n, p))
        assert z == (r <= n - 3)
        agree += 1
        hist[r] = hist.get(r, 0) + 1
    print(f"F1b (MF01 rank locus): n={n}, q={p}, seed=3511, 400 samples: "
          f"pf_s(x)=0 iff rank(iota_x phi)<=n-3: {agree}/400; rank histogram={dict(sorted(hist.items()))}")

    p3, n3, ok3 = P101, 3, 0
    for seed in range(3502, 3512):
        r3 = random.Random(seed)
        c0 = r3.randrange(1, p3)
        phi0 = {(0, 1, 2): c0}
        h = b34.rand_invertible(r3, n3, p3)
        phi_h = tensor_action(phi0, h, n3, p3)
        c1 = phi_h[(0, 1, 2)]
        lam = c1 * inv(c0, p3) % p3
        cand = [[lam if i == j == 0 else (1 if i == j else 0) for j in range(n3)]
                for i in range(n3)]
        assert det(cand, p3) != 0 and tensor_action(phi0, cand, n3, p3) == phi_h
        ok3 += 1
    print(f"F1c (MF01 n=3 collapse): q={p3}, seeds=3502..3511, 10 instances: "
          f"{ok3}/10 recovered by h=diag(phi_012/phi0_012,1,1); "
          f"Lambda^3 F_q^3 is 1-dimensional => O(n^3) recovery")


# ---------- F2: MF02 generalized whitening + parabolic recovery ----------
def f2_mf02_recovery():
    """Hypothesis: singular M2 yields a canonical radical flag; whitening reduces congruence
    to a parabolic stabilizer, and third moments recover (A,E,B) exactly in the toy case."""
    rng = random.Random(3521)
    p, n, m, r = P101, 3, 7, 2
    for _ in range(10000):
        pts = set()
        while len(pts) < m:
            pts.add((rng.randrange(p), rng.randrange(p), rng.randrange(p)))
        V = [list(pt) for pt in sorted(pts)]
        mu, M2, M3 = moments_nd(V, n, p)
        if rank(M2, p) == r and affine_span_dim(V, n, p) == n:
            break
    else:
        raise AssertionError("no V with full affine span and rank M2 < n")
    T = b34.rand_invertible(rng, n, p)
    b = [rng.randrange(p) for _ in range(n)]
    Vp = [[(mat_vec(T, pt, p)[i] + b[i]) % p for i in range(n)] for pt in V]
    mup, M2p, M3p = moments_nd(Vp, n, p)
    W, diag = whiten_sym(M2, p)
    Wp, diagp = whiten_sym(M2p, p)
    assert diag == diagp
    J = diag[0]
    N, Np = apply_tensor3(W, M3, n, p), apply_tensor3(Wp, M3p, n, p)
    Ctrue = mat_mul(mat_mul(Wp, T, p), b34.inverse(W, p), p)
    assert Ctrue[r][:r] == [0] * r
    Atrue = [[Ctrue[i][j] for j in range(r)] for i in range(r)]
    Btrue = Ctrue[0][r]
    Etrue = Ctrue[r][r]
    for i in range(r):
        for j in range(r):
            assert sum(Atrue[i][t] * diag[t] * Atrue[j][t] for t in range(r)) % p == \
                (diag[i] if i == j else 0)
    assert Np[r][r][r] == Etrue ** 3 * N[r][r][r] % p
    assert apply_tensor3(Ctrue, N, n, p) == Np

    # public-data-only recovery
    denom = N[r][r][r]
    assert denom != 0
    OJ = ortho_group_2d(J, p)
    solutions = []
    for A in OJ:
        for E in cube_roots(Np[r][r][r] * inv(denom, p) % p, p):
            bcol = [(Np[i][r][r] - E * E * sum(A[i][t] * N[t][r][r] for t in range(r))) % p
                    * inv(E * E * denom, p) % p for i in range(r)]
            C = [[A[i][j] if j < r else bcol[i] for j in range(n)] for i in range(r)] + \
                [[0] * r + [E]]
            if apply_tensor3(C, N, n, p) == Np:
                Trec = mat_mul(mat_mul(b34.inverse(Wp, p), C, p), W, p)
                brec = [(mup[i] - mat_vec(Trec, mu, p)[i]) % p for i in range(n)]
                image = {tuple((mat_vec(Trec, pt, p)[i] + brec[i]) % p for i in range(n))
                         for pt in V}
                solutions.append((bcol[0] == Btrue, image == set(map(tuple, Vp))))
    print(f"F2 (MF02 parabolic recovery): n={n}, r={r}, q={p}, m={m}, seed=3521: "
          f"affine span={affine_span_dim(V,n,p)}, rank M2={rank(M2,p)}, "
          f"canonical J={diag}, |O_J|={len(OJ)}; "
          f"parabolic group order |O_J|*(q-1)*q^r={len(OJ)*(p-1)*p**r}; "
          f"exact (A,E,B) solutions={len(solutions)}, true B recovered={solutions[0][0]}, "
          f"all map V onto V'={all(ok for _, ok in solutions)}")
    assert len(solutions) == 1 and solutions[0] == (True, True)


# ---------- F3: MF02 distributional leak, flag equivariance, rank-drop projection ----------
def f3_mf02_leak():
    """Hypothesis: canonical J and the M2 radical flag are AGL invariants, giving a zero-error
    distinguisher and a canonical parabolic reduction; affine-rank drop enables recursion."""
    rng = random.Random(3531)
    p, n, m, r = P101, 3, 7, 2
    for _ in range(10000):
        pts = set()
        while len(pts) < m:
            pts.add((rng.randrange(p), rng.randrange(p), rng.randrange(p)))
        V = [list(pt) for pt in sorted(pts)]
        mu, M2, M3 = moments_nd(V, n, p)
        if rank(M2, p) == r and affine_span_dim(V, n, p) == n:
            break
    T = b34.rand_invertible(rng, n, p)
    b = [rng.randrange(p) for _ in range(n)]
    Vp = [[(mat_vec(T, pt, p)[i] + b[i]) % p for i in range(n)] for pt in V]
    _, M2p, _ = moments_nd(Vp, n, p)
    W, diag = whiten_sym(M2, p)
    Wp, diagp = whiten_sym(M2p, p)
    assert diag == diagp
    rad, radp = b34.nullspace(M2, n, p), b34.nullspace(M2p, n, p)
    Tti = b34.inverse(transpose(T), p)
    assert b34.rref([mat_vec(Tti, v, p) for v in rad], n, p)[0] == b34.rref(radp, n, p)[0]
    C = mat_mul(mat_mul(Wp, T, p), b34.inverse(W, p), p)
    assert C[r][:r] == [0] * r
    Vgen, seen = [], set()
    while len(Vgen) < m:
        pt = (rng.randrange(p), rng.randrange(p), rng.randrange(p))
        if pt not in seen:
            seen.add(pt)
            Vgen.append(list(pt))
    _, M2gen, _ = moments_nd(Vgen, n, p)
    assert rank(M2gen, p) == n
    print(f"F3a/b (MF02 invariant leak + distinguisher): n={n}, r={r}, q={p}, m={m}, seed=3531: "
          f"J={diag} AGL-invariant; rad(M2(Vp))=T^-T rad(M2(V)): True; "
          f"whitened C parabolic: True; rank(M2) degenerate={rank(M2,p)} vs "
          f"generic={rank(M2gen,p)} (zero-error O(n^3) distinguisher)")

    # rank-drop projection: V in an affine r-subspace of F_p^n
    rng2 = random.Random(3541)
    p2, n2, r2, m2 = P101, 4, 2, 6
    basis = [[rng2.randrange(p2) for _ in range(n2)] for _ in range(r2)]
    origin = [rng2.randrange(p2) for _ in range(n2)]
    coords = set()
    while len(coords) < m2:
        coords.add((rng2.randrange(p2), rng2.randrange(p2)))
    V2 = [[(origin[j] + sum(c[a] * basis[a][j] for a in range(r2))) % p2 for j in range(n2)]
          for c in sorted(coords)]
    assert affine_span_dim(V2, n2, p2) == r2
    T2 = b34.rand_invertible(rng2, n2, p2)
    b2 = [rng2.randrange(p2) for _ in range(n2)]
    V2p = [[(mat_vec(T2, pt, p2)[i] + b2[i]) % p2 for i in range(n2)] for pt in V2]
    assert affine_span_dim(V2p, n2, p2) == r2

    def coords_in(pts, org, D):
        k = len(D)
        out = []
        for pt in pts:
            rhs = [(pt[i] - org[i]) % p2 for i in range(n2)]
            A = [[D[t][i] for t in range(k)] + [rhs[i]] for i in range(n2)]
            R, piv = b34.rref(A, k + 1, p2)
            assert piv == list(range(k))
            out.append([R[i][k] for i in range(k)])
        return out

    o1, D1 = V2[0], b34.rref([[x - v for x, v in zip(pt, V2[0])] for pt in V2[1:]], n2, p2)[0]
    o2, D2 = V2p[0], b34.rref([[x - v for x, v in zip(pt, V2p[0])] for pt in V2p[1:]], n2, p2)[0]
    C1, C2 = coords_in(V2, o1, D1), coords_in(V2p, o2, D2)
    _, M2_1, _ = moments_nd(C1, r2, p2)
    _, M2_2, _ = moments_nd(C2, r2, p2)
    _, d1 = whiten_sym(M2_1, p2)
    _, d2 = whiten_sym(M2_2, p2)
    assert d1 == d2 and rank(M2_1, p2) == r2
    print(f"F3c (MF02 rank-drop projection): n={n2}, affine span r={r2}, q={p2}, m={m2}, "
          f"seed=3541: span recovered from public points; projected J={d1} matches; "
          f"recursion in dim r to nondegenerate orthogonal congruence")


# ---------- F4: MF03 interpolation collapse, grading non-identifiability ----------
def f4_mf03():
    """Hypothesis: for q>d and bounded sparsity s, oracle access admits exact Prony/BM sparse
    interpolation in O(s) queries per output, collapsing P3-orc to P3-pub and MQ."""
    q, n, d = 101, 3, 3
    w = (1, 1, 2)
    alpha = primitive_root(q)
    lam = [(d + 1) ** i for i in range(n)]
    assert sum(lam[i] * d for i in range(n)) < q - 1
    rng = random.Random(3551)
    S = [[(1, 0, 0), (1, 0, 1), (0, 2, 0)],
         [(0, 1, 0), (2, 0, 0), (0, 1, 1)],
         [(0, 0, 1), (1, 1, 0), (3, 0, 0)]]
    s = max(len(si) for si in S)
    coeffs = [{a: rng.randrange(1, q) for a in si} for si in S]
    x0 = [rng.randrange(1, q) for _ in range(n)]
    target = [eval_poly(Fi, x0, q) for Fi in coeffs]
    beta = [rng.randrange(1, q) for _ in range(n)]
    queries = 0
    for Fi in coeffs:
        rec, seq, L = prony_sparse(lambda x, F=Fi: eval_poly(F, x, q), alpha, beta, lam, s, q)
        assert rec == Fi
        queries += 2 * s
    print(f"F4a (MF03 Prony/BM): q={q}, n={n}, d={d}, s={s}, m={len(S)}, seed=3551: "
          f"recovered all {sum(len(F) for F in coeffs)} monomials/coefficients exactly; "
          f"{2*s} queries/output ({queries} total), BM order L={s}")

    def grid_interpolate(oracle):
        pts = list(itertools.product(range(d + 1), repeat=n))
        monos = list(itertools.product(range(d + 1), repeat=n))
        A = [[prod(pow(pt[i], a[i], q) for i in range(n)) for a in monos] for pt in pts]
        ys = [oracle(list(pt)) for pt in pts]
        R, piv = b34.rref([A[i][:] + [ys[i]] for i in range(len(pts))], len(monos) + 1, q)
        assert piv == list(range(len(monos)))
        return {a: R[i][len(monos)] for i, a in enumerate(monos) if R[i][len(monos)]}

    assert grid_interpolate(lambda x: eval_poly(coeffs[0], x, q)) == coeffs[0]
    print(f"F4b (MF03 dense grid): q>{d}, n={n}, d={d}: exact recovery without sparsity "
          f"in (d+1)^n={(d+1)**n} queries")

    W = 3
    all_supports = [a for si in S for a in si]
    feas = [ww for ww in itertools.product(range(1, W + 1), repeat=n)
            if all(sum(ww[t] * a[t] for t in range(n)) <= d for a in all_supports)]
    assert w in feas and len(feas) > 1
    print(f"F4c (MF03 grading): w={w} is one of {len(feas)} feasible gradings in "
          f"{{1..{W}}}^n for the recovered supports; hidden grading is not identifiable; "
          f"at d=2 every linear/quadratic monomial forces all weights to 1 (R2 -> MQ)")

    # toy preimage recovery after P3-orc -> P3-pub
    q2, n2, d2 = 31, 2, 3
    lam2 = [(d2 + 1) ** i for i in range(n2)]
    alpha2 = primitive_root(q2)
    rng2 = random.Random(3552)
    F2poly = {(1, 0): rng2.randrange(1, q2), (0, 1): rng2.randrange(1, q2),
              (1, 1): rng2.randrange(1, q2)}
    x02 = [rng2.randrange(1, q2) for _ in range(n2)]
    t2 = eval_poly(F2poly, x02, q2)
    beta2 = [rng2.randrange(1, q2) for _ in range(n2)]
    rec2, _, _ = prony_sparse(lambda x: eval_poly(F2poly, x, q2), alpha2, beta2, lam2, 3, q2)
    assert rec2 == F2poly
    hits = [list(x) for x in itertools.product(range(q2), repeat=n2)
            if eval_poly(rec2, list(x), q2) == t2]
    assert x02 in hits
    print(f"F4d (MF03 toy preimage): q={q2}, n={n2}, d={d2}, seed=3552: after interpolation, "
          f"direct enumeration found {len(hits)} preimages including x0={x02}; "
          f"toy-only, no security estimate")


if __name__ == "__main__":
    reproduce_b34()
    f1_mf01()
    f2_mf02_recovery()
    f3_mf02_leak()
    f4_mf03()
