#!/usr/bin/env python3
"""Finite-length reference for the README tables: the normal approximation (Polyanskiy, Poor &
Verdú, 2010) on the BPSK/AWGN channel, stdlib only.

For blocklength n and word error rate eps, the largest achievable message length is about

    k ≈ n·C − sqrt(n·V)·Q⁻¹(eps) + ½·log2(n)

with C and V the capacity and dispersion (bits per channel use) of BPSK over AWGN. This script
solves that for the Eb/N0 at which an (n, k) code can reach `eps`, with Eb/N0 on the payload
rate k/n as in the README (unit-energy BPSK, noise variance 1 / (2·(k/n)·Eb/N0)).

    python3 scripts/normal_approx.py 128,64 1024,513     # Eb/N0 (dB) at WER 1e-4
    python3 scripts/normal_approx.py --wer 1e-3 256,128

It is an approximation, not a strict bound (the RCU achievability and meta-converse bounds
bracket it); at these lengths it is within a few tenths of a dB of both.
"""
import argparse
import math
from statistics import NormalDist


def info_density_moments(sigma, steps=4000, span=10.0):
    """Mean and variance (bits) of i(x;y) = 1 - log2(1 + exp(-2xy/sigma^2)) for BPSK on AWGN.

    By symmetry take x = +1, y ~ N(1, sigma^2); Simpson's rule over 1 ± span·sigma.
    """
    lo, hi = 1.0 - span * sigma, 1.0 + span * sigma
    h = (hi - lo) / steps
    m1 = m2 = 0.0
    for j in range(steps + 1):
        y = lo + j * h
        w = 1 if j in (0, steps) else (4 if j % 2 else 2)
        pdf = math.exp(-((y - 1.0) ** 2) / (2 * sigma * sigma)) / (sigma * math.sqrt(2 * math.pi))
        a = -2.0 * y / (sigma * sigma)
        # log2(1 + e^a), computed without overflow
        sp = (a + math.log1p(math.exp(-a))) / math.log(2) if a > 0 else math.log1p(math.exp(a)) / math.log(2)
        i = 1.0 - sp
        m1 += w * pdf * i
        m2 += w * pdf * i * i
    m1 *= h / 3
    m2 *= h / 3
    return m1, m2 - m1 * m1


def achievable_k(n, ebn0_db, rate, eps):
    sigma = math.sqrt(1.0 / (2.0 * rate * 10 ** (ebn0_db / 10.0)))
    c, v = info_density_moments(sigma)
    return n * c - math.sqrt(n * v) * NormalDist().inv_cdf(1.0 - eps) + 0.5 * math.log2(n)


def required_ebn0(n, k, eps=1e-4):
    """Smallest Eb/N0 (dB) at which the normal approximation admits k bits in n uses at `eps`."""
    rate = k / n
    lo, hi = -2.0, 12.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if achievable_k(n, mid, rate, eps) >= k:
            hi = mid
        else:
            lo = mid
    return hi


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("codes", nargs="+", help="n,k pairs, e.g. 1024,513")
    p.add_argument("--wer", type=float, default=1e-4)
    args = p.parse_args()
    for code in args.codes:
        n, k = (int(x) for x in code.split(","))
        print(f"({n}, {k})  rate {k / n:.3f}  normal approximation at WER {args.wer:g}: "
              f"{required_ebn0(n, k, args.wer):.2f} dB Eb/N0")


if __name__ == "__main__":
    main()
