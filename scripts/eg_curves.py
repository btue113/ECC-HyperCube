#!/usr/bin/env python3
"""Hard-decision EG(2, 2^s) vs. equal-rate BCH WER curves for the README: measure, then plot.

    # 1. Measure docs/wer/eg_wer.csv using `examples/eg_cyclic_bench` (fast: ~15-30s on 8 cores)
    cargo build --release --example eg_cyclic_bench
    python3 scripts/eg_curves.py measure
    # 2. Measure docs/wer/eg_latency.csv: single-thread decode µs per block (~1 min)
    python3 scripts/eg_curves.py measure-latency
    # 3. Replace the BCH timings with the Linux kernel's lib/bch.c (downloaded at run time, ~1 min)
    python3 scripts/eg_curves.py linux-bch-latency
    # 4. Chart both CSVs (interactive HTML + static SVG previews): see scripts/charts.py
    python3 scripts/charts.py

Each EG point runs multi-threaded `EgCyclic::decode_packed` over BSC random bit flips until
200 word errors or the frame cap (up to 2,000,000 blocks). BCH curves are the exact binomial
tail P(errors > t) for the two bracketing equal-rate primitive BCH codes (verified against
AFF3CT's algebraic BCH decoder).

Latency is measured on one thread: for each point, a pool of 4,096 noisy blocks per code is
decoded repeatedly and the median of 7 runs of the mean µs per block is kept (buffer copy
subtracted). `measure-latency` times BCH with the in-file `lib/bch.c`-style scalar decoder in the bench;
`linux-bch-latency` then replaces those rows with the Linux kernel's own lib/bch.c, the published numbers.
"""
import argparse
import csv
import math
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT_DIR = os.path.join(ROOT, "docs", "wer")
CSV_PATH = os.path.join(OUT_DIR, "eg_wer.csv")
LAT_CSV_PATH = os.path.join(OUT_DIR, "eg_latency.csv")

# Panels: (title, s, n, k, t_hi, k_hi, t_lo, k_lo, p_pct_grid, x_ticks, max_frames)
PANELS = [
    (
        "(255, 175)",
        4,
        255,
        175,
        10,
        179,
        11,
        171,
        [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5],
        [1.0, 1.5, 2.0, 2.5],
        2_000_000,
    ),
    (
        "(1023, 781)",
        5,
        1023,
        781,
        24,
        788,
        25,
        778,
        [1.0, 1.25, 1.5, 1.75, 2.0],
        [1.0, 1.25, 1.5, 1.75, 2.0],
        2_000_000,
    ),
    (
        "(4095, 3367)",
        6,
        4095,
        3367,
        61,
        3369,
        62,
        3357,
        [0.9, 1.0, 1.125, 1.25, 1.375, 1.5],
        [0.9, 1.1, 1.3, 1.5],
        500_000,
    ),
]

TARGET_ERRORS = 200


def bch_wer_exact(n, t, p):
    if p <= 0.0:
        return 0.0
    lp = math.log(p)
    lq = math.log(1.0 - p)
    lc = 0.0
    ok = 0.0
    for i in range(t + 1):
        if i > 0:
            lc += math.log(n - i + 1) - math.log(i)
        ok += math.exp(lc + i * lp + (n - i) * lq)
    return max(0.0, 1.0 - ok)


def measure(args):
    os.makedirs(OUT_DIR, exist_ok=True)
    bench_bin = args.bench
    if not os.path.exists(bench_bin):
        subprocess.run(
            ["cargo", "build", "--release", "--example", "eg_cyclic_bench"],
            cwd=ROOT,
            check=True,
        )
    rows = []
    for title, s, n, k, t_hi, k_hi, t_lo, k_lo, grid, _, max_frames in PANELS:
        for p_pct in grid:
            p = p_pct / 100.0
            cmd = [bench_bin, "point", str(s), f"{p:.8f}", str(args.errors), str(max_frames)]
            out = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout.strip()
            m = re.search(r"errors\s+(\d+)\s*/\s*(\d+)\s+words\s+mis=(\d+)", out)
            if not m:
                raise RuntimeError(f"unexpected output from eg_cyclic_bench: {out}")
            errs, words, mis = int(m.group(1)), int(m.group(2)), int(m.group(3))
            eg_wer = errs / words
            bch_hi_wer = bch_wer_exact(n, t_hi, p)
            bch_lo_wer = bch_wer_exact(n, t_lo, p)
            rows.append(
                [title, "EgCyclic", n, k, f"{p_pct:g}", errs, words, mis, f"{eg_wer:.4e}"]
            )
            rows.append(
                [
                    title,
                    "BCH_hi",
                    n,
                    k_hi,
                    f"{p_pct:g}",
                    "",
                    "",
                    "",
                    f"{bch_hi_wer:.4e}",
                ]
            )
            rows.append(
                [
                    title,
                    "BCH_lo",
                    n,
                    k_lo,
                    f"{p_pct:g}",
                    "",
                    "",
                    "",
                    f"{bch_lo_wer:.4e}",
                ]
            )
            print(
                f"{title:<13} p={p_pct:5.3g}%  EG {eg_wer:.2e} ({errs}/{words}, mis={mis})  "
                f"BCH({t_hi}/{t_lo}) {bch_hi_wer:.2e} / {bch_lo_wer:.2e}",
                flush=True,
            )

    with open(CSV_PATH, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["panel", "series", "n", "k", "p_pct", "errors", "words", "misdecodes", "wer"])
        w.writerows(rows)
    print(f"wrote {CSV_PATH} ({len(rows)} rows)")


def measure_latency(args):
    os.makedirs(OUT_DIR, exist_ok=True)
    if not os.path.exists(args.bench):
        subprocess.run(
            ["cargo", "build", "--release", "--example", "eg_cyclic_bench"], cwd=ROOT, check=True
        )
    rows = []
    for title, s, n, k, t_hi, k_hi, t_lo, k_lo, grid, _, _ in PANELS:
        for p_pct in grid:
            cmd = [args.bench, "latency", str(s), f"{p_pct / 100.0:.8f}"]
            out = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout.strip()
            m = re.search(r"eg_us=([\d.]+) bch_hi_us=([\d.]+) bch_lo_us=([\d.]+)", out)
            if not m:
                raise RuntimeError(f"unexpected output from eg_cyclic_bench: {out}")
            eg_us, hi_us, lo_us = (float(x) for x in m.groups())
            rows.append([title, "EgCyclic", n, k, f"{p_pct:g}", f"{eg_us:.4f}"])
            rows.append([title, "BCH_hi", n, k_hi, f"{p_pct:g}", f"{hi_us:.4f}"])
            rows.append([title, "BCH_lo", n, k_lo, f"{p_pct:g}", f"{lo_us:.4f}"])
            print(
                f"{title:<13} p={p_pct:5.3g}%  EG {eg_us:8.3f} µs  BCH(t={t_hi}) {hi_us:8.3f} µs  "
                f"BCH(t={t_lo}) {lo_us:8.3f} µs",
                flush=True,
            )
    with open(LAT_CSV_PATH, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["panel", "series", "n", "k", "p_pct", "us"])
        w.writerows(rows)
    print(f"wrote {LAT_CSV_PATH} ({len(rows)} rows)")


def linux_bch_latency(_args):
    """Replace the BCH rows of eg_latency.csv with the Linux kernel's lib/bch.c decoder.

    Runs scripts/linux_bch/run.sh (downloads lib/bch.c into a temp dir; see that script) and keeps
    the EgCyclic rows. lib/bch.c works on whole data bytes, so each BCH code is shortened slightly,
    e.g. (252, 176) for t = 10 at n = 255; the rows record the shortened (n, k).
    """
    out = subprocess.run([os.path.join(HERE, "linux_bch", "run.sh")], capture_output=True, text=True,
                         check=True).stdout
    timed = {}
    for line in out.splitlines():
        m = re.search(r"BCH\(m=(\d+),t=(\d+)\) shortened \((\d+),(\d+)\) p=([\d.]+)% \| ([\d.]+) us/block", line)
        if m:
            mm, t, n, k, p, us = m.groups()
            timed[(int(t), round(float(p), 4))] = (int(n), int(k), float(us))
    with open(LAT_CSV_PATH, encoding="utf-8", newline="") as fh:
        rows = list(csv.reader(fh))
    header, body = rows[0], rows[1:]
    t_of = {}
    for title, s_, n, k, t_hi, k_hi, t_lo, k_lo, *_ in PANELS:
        t_of[(title, "BCH_hi")], t_of[(title, "BCH_lo")] = t_hi, t_lo
    new = []
    for r in body:
        if r[1] in ("BCH_hi", "BCH_lo"):
            n, k, us = timed[(t_of[(r[0], r[1])], round(float(r[4]), 4))]
            r = [r[0], r[1], n, k, r[4], f"{us:.4f}"]
        new.append(r)
    with open(LAT_CSV_PATH, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(header)
        w.writerows(new)
    print(f"wrote {LAT_CSV_PATH}: BCH rows now Linux lib/bch.c ({len(timed)} points)")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    m = sub.add_parser("measure")
    m.add_argument(
        "--bench",
        default=os.path.join(ROOT, "target", "release", "examples", "eg_cyclic_bench"),
    )
    m.add_argument("--errors", type=int, default=TARGET_ERRORS)
    lm = sub.add_parser("measure-latency")
    lm.add_argument(
        "--bench",
        default=os.path.join(ROOT, "target", "release", "examples", "eg_cyclic_bench"),
    )
    sub.add_parser("linux-bch-latency")
    args = p.parse_args()
    {"measure": measure, "measure-latency": measure_latency, "linux-bch-latency": linux_bch_latency}[args.cmd](args)


if __name__ == "__main__":
    sys.exit(main())
