#!/usr/bin/env python3
"""Speed vs. gap to the finite-length limit, every soft decoder at WER 1e-4 -> docs/wer/pareto.csv.

For each (panel, series) in docs/wer/wer.csv it finds the Eb/N0 where the WER curve crosses 1e-4
(log-WER interpolated linearly in dB between the two measured points around it), takes the gap to
the normal approximation for the same (n, k) at 1e-4 (scripts/normal_approx.py), and times the
decoder at that Eb/N0 one word at a time with the same harnesses as `wer_curves.py measure-latency`
(mean and p99.9, smallest of 3 runs). The p99.9 is measured there rather than interpolated: near
WER 1e-3 it jumps by up to 6x within a quarter of a dB, as failures stop filling the slowest 0.1%.

    cargo build --release --example realtime            # and scripts/aff3ct_realtime/build.sh
    python3 scripts/pareto.py --aff3ct-dir /path/to/aff3ct
    python3 scripts/charts.py                            # draws docs/wer/pareto.{html,svg}

Run it on an otherwise idle machine: the times are single-thread latency.
"""
import argparse
import csv
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from normal_approx import required_ebn0  # noqa: E402
import wer_curves as wc  # noqa: E402

TARGET = 1e-4
OUT = os.path.join(wc.OUT_DIR, "pareto.csv")


def crossing(points):
    """Eb/N0 where log10(WER) crosses log10(TARGET), from sorted (dB, WER) points; None if never."""
    for (x0, w0), (x1, w1) in zip(points, points[1:]):
        if w0 >= TARGET >= w1 > 0:
            t = (math.log10(w0) - math.log10(TARGET)) / (math.log10(w0) - math.log10(w1))
            return x0 + t * (x1 - x0)
    return None


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--realtime", default=os.path.join(wc.ROOT, "target", "release", "examples", "realtime"))
    p.add_argument("--harness", default=os.path.join(HERE, "aff3ct_realtime", "aff3ct_realtime"))
    p.add_argument("--aff3ct-dir", required=True, help="AFF3CT source checkout (holds the 5G frozen-bit tables)")
    args = p.parse_args()

    meta = {}
    for title, n, k, grid, ser in wc.PANELS:
        for entry in ser:
            label, kind, sargs, _, kk = wc.series_opts(entry, grid, k)
            meta[(title, label)] = (n, kk, kind, sargs)
    wer = list(csv.DictReader(open(wc.CSV_PATH, encoding="utf-8")))
    with open(OUT, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["panel", "series", "n", "k", "ebn0_1e4", "limit_ebn0", "gap_db", "words", "mean_us", "p999_us"])
        for (title, label), (n, k, kind, sargs) in meta.items():
            pts = sorted((float(d["ebn0"]), float(d["wer"])) for d in wer
                         if d["panel"] == title and d["series"] == label)
            db = crossing(pts)
            if db is None:
                print(f"{title:<12} {label:<24} no WER 1e-4 crossing measured; skipped", flush=True)
                continue
            db = round(db, 3)
            limit = required_ebn0(n, k, TARGET)
            if kind == "polar":
                (mean, _, p999), words = wc.time_polar(n, k, sargs, db, args.harness, args.aff3ct_dir)
            else:
                (mean, _, p999), words = wc.time_ours(kind, sargs, db, args.realtime)
            w.writerow([title, label, n, k, db, f"{limit:.3f}", f"{db - limit:.3f}", words, f"{mean:.3f}", f"{p999:.3f}"])
            fh.flush()
            print(f"{title:<12} {label:<24} {db:5.2f} dB, {db - limit:4.2f} dB from the limit: "
                  f"mean {mean:8.2f}  p99.9 {p999:8.2f} µs", flush=True)


if __name__ == "__main__":
    main()
