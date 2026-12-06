#!/usr/bin/env python3
"""Time the 5G NR LDPC baseline at its own WER 1e-4 point, like scripts/pareto.py does for the
other decoders: docs/wer/nr_ldpc.csv (WER sweeps) -> docs/wer/nr_ldpc_timing.csv.

    python3 scripts/nr_ldpc.py <n> <k>                 # once per code (writes target/nr_ldpc/)
    AFF3CT=<aff3ct> scripts/aff3ct_ldpc/build.sh
    scripts/aff3ct_ldpc/aff3ct_ldpc wer ... >> docs/wer/nr_ldpc.csv   # see docs/RESULTS.md
    python3 scripts/nr_ldpc_bench.py                   # idle machine: single-thread latency

For every (code, decoder) series it interpolates the Eb/N0 where log WER crosses 1e-4, takes the
gap to the normal approximation for the same (n, k), and runs the harness's point mode there:
mean, p99 and p99.9 decode time per frame (smallest of 3 runs over the same frames), then pure
noise at the same LLR scale (the worst case) and how many noise frames came out as codewords.
"""
import csv
import math
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts"))
from normal_approx import required_ebn0  # noqa: E402

HARNESS = os.path.join(ROOT, "scripts", "aff3ct_ldpc", "aff3ct_ldpc")
CODES = os.path.join(ROOT, "target", "nr_ldpc")


def crossing(points, target=1e-4):
    pts = sorted((float(p["ebn0"]), float(p["wer"])) for p in points if float(p["wer"]) > 0)
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        if y0 >= target >= y1:
            return x0 + math.log(y0 / target) / math.log(y0 / y1) * (x1 - x0)
    return None


def main():
    rows = list(csv.DictReader(open(os.path.join(ROOT, "docs", "wer", "nr_ldpc.csv"))))
    series = {}
    for r in rows:
        series.setdefault(r["decoder"], []).append(r)
    out = os.path.join(ROOT, "docs", "wer", "nr_ldpc_timing.csv")
    with open(out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["decoder", "n", "k", "ebn0_1e4", "limit_ebn0", "gap_db", "words", "mean_us", "p99_us", "p999_us",
                    "max_us", "errors", "undetected", "noise_words", "noise_mean_us", "noise_p99_us",
                    "noise_p999_us", "noise_max_us", "noise_accepted"])
        for name, pts in series.items():
            n, k = int(pts[0]["n"]), int(pts[0]["k"])
            spec = name.split()[3]
            # "... + CRC-16": the code carries k + 16 bits; Eb/N0 stays per payload bit
            crc = int(name.rsplit("CRC-", 1)[1]) if "+ CRC-" in name else 0
            code, k_arg = f"nr_{n}_{k + crc}", (f"{k + crc}/{k}" if crc else str(k))
            x = crossing(pts)
            if x is None:
                print(f"{name}: no 1e-4 crossing in the sweep, skipped", file=sys.stderr)
                continue
            limit = required_ebn0(n, k, 1e-4)
            words = 20000 if n <= 1024 else 10000
            cmd = [HARNESS, "point", f"{CODES}/{code}.alist", f"{CODES}/{code}.punct", k_arg, spec,
                   f"{x:.3f}", str(words), "2000", "3"]
            line = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout.strip()
            fields = next(csv.reader([line]))
            w.writerow([name, n, k, f"{x:.3f}", f"{limit:.3f}", f"{x - limit:.3f}"] + fields[4:])
            print(f"{name}: {x:.2f} dB, {x - limit:.2f} dB from the limit; mean {fields[5]} p99.9 {fields[7]} us; "
                  f"noise p99.9 {fields[14]} us, accepted {fields[16]} of {fields[11]}", file=sys.stderr)
            f.flush()


if __name__ == "__main__":
    main()
