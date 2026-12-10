#!/usr/bin/env python3
"""Single-thread decode times for the head-to-head tables in docs/RESULTS.md -> docs/wer/h2h_timing.csv.

    cargo build --release --example realtime
    AFF3CT=<aff3ct> scripts/aff3ct_realtime/build.sh
    python3 scripts/h2h_timing.py --aff3ct-dir <aff3ct>        # idle machine

Each row of the tables is timed one word at a time on one core, at the row's Eb/N0 (the decoder's
WER 1e-4 point), with the same harnesses and settings as scripts/pareto.py (mean, p99, p99.9; the
smallest of 3 runs). Software polar SCL8 + CRC-11 is timed at the same (n, k) and Eb/N0: its cost
does not depend on Eb/N0.
"""
import argparse
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import wer_curves as wc  # noqa: E402

ROWS = [
    # (code, n, k payload, examples/realtime.rs point spec, Eb/N0)
    ("(128, 64)", 128, 64, ["rm", "3", "7", "8", "4"], 3.51),
    ("(256, 93)", 256, 93, ["rm", "3", "8", "32", "8"], 2.41),
    ("(256, 163)", 256, 163, ["rm", "4", "8", "32", "8"], 3.24),
    ("(512, 256)", 512, 256, ["rm", "4", "9", "32", "8"], 2.28),
    ("(1024, 386)", 1024, 386, ["rm", "4", "10", "32", "8"], 2.35),
    ("(256, 97)", 256, 97, ["gldpc38", "256"], 3.49),
    ("(512, 193)", 512, 193, ["gldpc38", "512"], 2.79),
    ("(512, 257)", 512, 257, ["gldpc", "512"], 2.95),
    ("(1024, 385)", 1024, 385, ["gldpc38", "1024"], 2.28),
    ("(1024, 513)", 1024, 513, ["gldpc", "1024"], 2.46),
]


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--realtime", default=os.path.join(wc.ROOT, "target", "release", "examples", "realtime"))
    p.add_argument("--harness", default=os.path.join(HERE, "aff3ct_realtime", "aff3ct_realtime"))
    p.add_argument("--aff3ct-dir", required=True, help="AFF3CT source checkout (holds the 5G frozen-bit tables)")
    args = p.parse_args()
    out = os.path.join(wc.OUT_DIR, "h2h_timing.csv")
    with open(out, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["code", "decoder", "ebn0", "words", "mean_us", "p99_us", "p999_us"])
        for code, n, k, spec, db in ROWS:
            def run(words, repeats):
                env = dict(os.environ, REALTIME_REPEATS=str(repeats))
                return wc._point([args.realtime, "point", *spec, f"{db}", str(words)], env)

            words = wc._words(run(300, 1)[0])
            w.writerow([code, " ".join(spec), db, words, *run(words, wc.LAT_REPEATS)])
            (pm, pp, p9), pw = wc.time_polar(n, k, ("SCL", 8), db, args.harness, args.aff3ct_dir)
            w.writerow([code, "Polar SCL8 + CRC-11", db, pw, pm, pp, p9])
            fh.flush()
            print(f"{code} {' '.join(spec)} done", file=sys.stderr)


if __name__ == "__main__":
    main()
