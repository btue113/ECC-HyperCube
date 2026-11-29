#!/usr/bin/env python3
"""Write the parity-check matrices of EgCyclic (s = 4, 5, 6) and Ag3LineCode (512, 223) as AList
files, so standard tools such as AFF3CT can decode the same codes with their own decoders.

    python3 scripts/eg_alist.py [out_dir]      # default: target/alist

EgCyclic: n = 4^s - 1 checks, check l covers bits (l + d_j) mod n for the q = 2^s line offsets d_j
(the same construction as src/eg_cyclic.rs). Ag3: 9 Frobenius-orbit directions x 64 parallel lines
of 8 points in GF(512) seen as GF(8)^3 (src/eg_lines.rs). Stdlib only.
"""
import os
import sys

PRIM = {4: 0b10011, 6: 0b1000011, 8: 0b100011101, 10: 0b10000001001, 12: 0x1053}


def eg_checks(s):
    m, q = 2 * s, 1 << s
    n = (1 << m) - 1
    els, log, x = [0] * n, [0] * (n + 1), 1
    for i in range(n):
        els[i], log[x] = x, i
        x <<= 1
        if x & (1 << m):
            x ^= PRIM[m]
    d = []
    for i in range(q):
        c = 0 if i == 0 else els[(i - 1) * (q + 1)]
        d.append(log[1 if c == 0 else 1 ^ els[(log[c] + 1) % n]])
    return n, [sorted((l + dj) % n for dj in d) for l in range(n)]


def ag3_checks():
    exp, x = [0] * 511, 1
    for i in range(511):
        exp[i] = x
        x <<= 1
        if x & 512:
            x ^= 0x211
    lines = []
    for d in (5, 10, 20, 40, 7, 14, 28, 56, 39):
        sub = [0] + [exp[(d % 73 + 73 * u) % 511] for u in range(7)]
        used = [False] * 512
        for sh in range(512):
            if not used[sh]:
                line = sorted(sh ^ s for s in sub)
                for p in line:
                    used[p] = True
                lines.append(line)
    return 512, lines


def rank(n, checks):
    piv = {}
    for c in checks:
        row = sum(1 << b for b in c)
        while row:
            h = row.bit_length() - 1
            if h not in piv:
                piv[h] = row
                break
            row ^= piv[h]
    return len(piv)


def write_alist(path, n, checks):
    cols = [[] for _ in range(n)]
    for ci, c in enumerate(checks):
        for b in c:
            cols[b].append(ci)
    with open(path, "w") as f:
        f.write(f"{n} {len(checks)}\n{max(map(len, cols))} {max(map(len, checks))}\n")
        f.write(" ".join(str(len(c)) for c in cols) + "\n" + " ".join(str(len(c)) for c in checks) + "\n")
        for c in cols:
            f.write(" ".join(str(i + 1) for i in c) + "\n")
        for c in checks:
            f.write(" ".join(str(b + 1) for b in c) + "\n")


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "target", "alist")
    os.makedirs(out, exist_ok=True)
    codes = [(f"eg_s{s}", *eg_checks(s)) for s in (4, 5, 6)] + [("ag3", *ag3_checks())]
    for name, n, checks in codes:
        path = os.path.join(out, f"{name}.alist")
        write_alist(path, n, checks)
        print(f"{path}: n = {n}, k = {n - rank(n, checks)}, {len(checks)} checks")


if __name__ == "__main__":
    main()
