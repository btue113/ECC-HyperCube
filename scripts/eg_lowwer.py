"""Low-WER extrapolation for EgCyclic vs. equal-rate BCH on the BSC (Xiao & Banihashemi 2007 style).

WER_EG(p) = sum_w C(n,w) p^w (1-p)^(n-w) f(w), with f(w) measured per weight (0 at or below the
guaranteed q/2 flips, 1 beyond the measured range). Upper band: weights with no observed failure
use f <= 3/N (95% one-sided). BCH (bounded-distance, exact): WER = P(errors > t).

    cargo run --release --example eg_weight -- 5 17 60 20000000 300 > docs/wer/eg_weight.csv  # see the example
    python3 scripts/eg_lowwer.py [docs/wer/eg_weight.csv]

Method: Xiao & Banihashemi, "Estimation of bit and frame error rates of finite-length low-density
parity-check codes on binary symmetric channels", IEEE Trans. Commun. 55(12), 2007.
"""
import csv, math, os, sys

def logpmf(n, w, p):
    return math.lgamma(n + 1) - math.lgamma(w + 1) - math.lgamma(n - w + 1) + w * math.log(p) + (n - w) * math.log1p(-p)

def tail(n, t, p):  # P(errors > t)
    return sum(math.exp(logpmf(n, w, p)) for w in range(t + 1, min(n, t + 400) + 1))

path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "docs", "wer", "eg_weight.csv")
rows = [r for r in csv.reader(open(path)) if r and r[0] != "s"]
codes = {}
for s, n, w, ns, nd, nu in rows:
    codes.setdefault((int(s), int(n)), {})[int(w)] = (int(ns), int(nd), int(nu))

BCH = {255: (10, 11), 1023: (24, 25), 4095: (61, 62)}
GUAR = {255: 8, 1023: 16, 4095: 32}

for (s, n), f in sorted(codes.items()):
    wmax = max(f)
    def wer(p, upper=False, undetected=False):
        tot = 0.0
        for w in range(GUAR[n] + 1, min(n, wmax + 400) + 1):
            if w in f:
                ns, nd, nu = f[w]
                fails = nu if undetected else nd + nu
                fw = fails / ns if fails else (3.0 / ns if upper else 0.0)
            else:
                fw = 0.0 if undetected else 1.0
            if fw:
                tot += math.exp(logpmf(n, w, p)) * fw
        return tot
    t_hi, t_lo = BCH[n]
    print(f"\n== EgCyclic s={s} n={n} (guaranteed {GUAR[n]} flips) vs BCH t={t_hi} (higher rate) / t={t_lo} (lower rate)")
    lowest = min(w for w in f if f[w][1] + f[w][2] > 0)
    print("   lowest weight with a failure: w =", lowest, " f(w) = %.2e  (%d/%d, %d undetected)" %
          ((f[lowest][1] + f[lowest][2]) / f[lowest][0], f[lowest][1] + f[lowest][2], f[lowest][0], f[lowest][2]))
    print("   p (%)     EgCyclic WER [upper]        undetected     BCH t_hi       BCH t_lo")
    for p in [0.0002, 0.0005, 0.001, 0.002, 0.003, 0.005, 0.0075, 0.01, 0.0125, 0.015, 0.02]:
        print("   %-8.3f  %.2e [%.2e]      %.2e      %.2e       %.2e" %
              (100 * p, wer(p), wer(p, True), wer(p, undetected=True), tail(n, t_hi, p), tail(n, t_lo, p)))
    for t in (t_hi, t_lo):
        # largest p (scanning down from 2%) where BCH becomes better than EgCyclic's upper estimate
        ps = [10 ** (-5 + i * 0.01) for i in range(int(3.3 / 0.01))]
        cross = [(p, wer(p, True), tail(n, t, p)) for p in ps]
        below = [c for c in cross if c[2] < c[1]]
        if below:
            p, we, wb = max(below, key=lambda c: c[0])
            print(f"   BCH t={t} beats EgCyclic (upper band) for p < {100 * p:.3f}% where WER is about {wb:.1e}")
        else:
            print(f"   BCH t={t} never beats EgCyclic (upper band) for p in [1e-5, 2e-2]")
