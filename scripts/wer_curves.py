#!/usr/bin/env python3
"""WER curves for the README: measure, then plot.

    # 1. Measure (slow: about an hour on an 8-core laptop). Needs the `wer` example and AFF3CT.
    cargo build --release --example wer
    python3 scripts/wer_curves.py measure --aff3ct /path/to/aff3ct/build/bin/aff3ct
    # 2. Single-thread per-block decode times at every measured point -> docs/wer/latency.csv
    #    (~30 min). Needs the `realtime` example and scripts/aff3ct_realtime built.
    cargo build --release --example realtime
    python3 scripts/wer_curves.py measure-latency --aff3ct-dir /path/to/aff3ct
    # 3. Chart both CSVs (interactive HTML + static SVG previews): see scripts/charts.py
    python3 scripts/charts.py

Every point is BPSK/AWGN with Eb/N0 on the payload rate k/n, run to 100 word errors or the
word cap, 8 threads. ecc-hypercube points come from `examples/wer.rs`; polar points from
AFF3CT v3.0.2 with the 5G construction and the same payload k plus an 11-bit CRC, as in the
README tables (n = 2048 uses the Gaussian-approximation construction, since the 5G
tables stop at 1024). A series stops once a point falls below WER 1e-4. Ag3 (512, 223) sits in the
n = 512 panel with its own k and a finer Eb/N0 grid.

Latency is timed on one thread at every (panel, series, Eb/N0) point in wer.csv, each block's
decode on its own: mean, p99 and p99.9 over about 2 s of decoding and at least 5,000 blocks, the
smallest of each over 3 runs of the same blocks (ours: `examples/realtime.rs point`; polar:
`scripts/aff3ct_realtime point`, AFF3CT's `decode_siho` alone, i.e. pure decode).
"""
import argparse
import csv
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT_DIR = os.path.join(ROOT, "docs", "wer")
CSV_PATH = os.path.join(OUT_DIR, "wer.csv")
LAT_CSV_PATH = os.path.join(OUT_DIR, "latency.csv")
LAT_BUDGET_US = 2e6  # about 2 s of decode time per point and repeat
LAT_REPEATS = 3  # keep the smallest of each statistic over 3 runs of the same blocks

# Panels: (title, n, k, Eb/N0 grid, series). Series: (label, kind, args).
PANELS = [
    ("(128, 64)", 128, 64, [2.0, 2.5, 3.0, 3.5, 4.0, 4.5], [
        ("RM ensemble 32×8", "rm", (3, 7, 32, 8)),
        ("RM ensemble 8×4", "rm", (3, 7, 8, 4)),
        ("Polar SCL8 + CRC-11", "polar", ("SCL", 8)),
        ("Polar ASCL128 + CRC-11", "polar", ("ASCL", 128)),
    ]),
    ("(256, 163)", 256, 163, [2.5, 3.0, 3.5, 4.0, 4.5], [
        ("RM ensemble 32×8", "rm", (4, 8, 32, 8)),
        ("RM ensemble 8×4", "rm", (4, 8, 8, 4)),
        ("Polar SCL8 + CRC-11", "polar", ("SCL", 8)),
        ("Polar ASCL128 + CRC-11", "polar", ("ASCL", 128)),
    ]),
    ("(512, 256)", 512, 256, [1.5, 2.0, 2.5, 3.0, 3.5], [
        ("RM ensemble 32×8", "rm", (4, 9, 32, 8)),
        ("RM ensemble 16×4", "rm", (4, 9, 16, 4)),
        ("GLDPC (512, 257)", "gldpc", (512, "1/2"), {"k": 257}),
        ("Ag3 (512, 223)", "ag3", (), {"k": 223, "grid": [1.5, 1.75, 2.0, 2.25, 2.5, 2.75]}),
        ("Polar SCL8 + CRC-11", "polar", ("SCL", 8)),
        ("Polar ASCL128 + CRC-11", "polar", ("ASCL", 128)),
    ]),
    ("(2048, 1025)", 2048, 1025, [1.5, 1.75, 2.0, 2.25, 2.5], [
        ("GLDPC (2048, 1025)", "gldpc", (2048, "1/2")),
        ("Polar SCL8 + CRC-11", "polar", ("SCL", 8)),
        ("Polar ASCL128 + CRC-11", "polar", ("ASCL", 128)),
    ]),
    ("(1024, 513)", 1024, 513, [1.5, 1.75, 2.0, 2.25, 2.5, 2.75], [
        ("GLDPC (1024, 513)", "gldpc", (1024, "1/2")),
        ("Polar SCL8 + CRC-11", "polar", ("SCL", 8)),
        ("Polar ASCL128 + CRC-11", "polar", ("ASCL", 128)),
    ]),
]

STOP_BELOW = 1e-4


def ours_cmd(kind, args, db, wer_bin):
    if kind == "rm":
        r, m, copies, lst = args
        return [wer_bin, "rm", str(r), str(m), str(copies), str(lst), f"{db}"]
    if kind == "ag3":
        return [wer_bin, "ag3", f"{db}"]
    n, rate = args
    return [wer_bin, "gldpc", str(n), rate, f"{db}"]


def series_opts(entry, grid, k):
    """(label, kind, args[, opts]) -> label, kind, args, Eb/N0 grid, payload k."""
    label, kind, sargs, *rest = entry
    opts = rest[0] if rest else {}
    return label, kind, sargs, opts.get("grid", grid), opts.get("k", k)


def run_ours(kind, args, db, wer_bin):
    out = subprocess.run(ours_cmd(kind, args, db, wer_bin), capture_output=True, text=True, check=True).stdout
    m = re.search(r"errors\s+(\d+)[^/]*/\s*(\d+) words", out)
    return int(m.group(1)), int(m.group(2))


def run_polar(n, k, args, db, aff3ct):
    dec, lst = args
    cmd = [aff3ct, "-C", "POLAR", "-N", str(n), "-K", str(k + 11), "--enc-fb-gen-method", "5G" if n <= 1024 else "GA",  # 5G tables stop at 1024
           "--crc-type", "11-5G", "-D", dec, "-L", str(lst), "-m", f"{db}", "-M", f"{db}",
           "-e", "100", "-n", "1000000", "-t", "8", "--ter-freq", "0"]
    out = subprocess.run(cmd, capture_output=True, text=True).stdout
    # Result row: Es/N0 | Eb/N0 | FRA | BE | FE | BER | FER | ...
    for line in out.splitlines():
        cols = [c.strip() for c in re.split(r"\|+", line)]
        if len(cols) > 6 and re.fullmatch(r"-?\d+\.\d+", cols[0] or "x"):
            fra, fe = cols[2], cols[4]
            return int(float(fe)), int(float(fra))
    raise RuntimeError("could not parse AFF3CT output:\n" + out[-1500:])


def _point(cmd, env, cwd=None):
    """Run one harness point; returns (mean, p99, p99.9) µs from its CSV line."""
    out = subprocess.run(cmd, capture_output=True, text=True, check=True, env=env, cwd=cwd).stdout
    cols = next(csv.reader([out.strip().splitlines()[-1]]))
    return float(cols[5]), float(cols[6]), float(cols[7])


def _words(probe_us):
    """About LAT_BUDGET_US of decoding, and at least 5,000 blocks so p99.9 is not the maximum."""
    return int(min(100_000, max(5_000, LAT_BUDGET_US / max(probe_us, 1e-3))))


def time_ours(kind, sargs, db, realtime_bin):
    """Single-thread per-block decode times (examples/realtime.rs point mode)."""
    if kind == "rm":
        r, m, copies, lst = sargs
        spec = ["rm", str(r), str(m), str(copies), str(lst)]
    elif kind == "gldpc":
        spec = ["gldpc", str(sargs[0])]
    else:
        spec = ["ag3"]

    def run(words, repeats):
        env = dict(os.environ, REALTIME_REPEATS=str(repeats))
        return _point([realtime_bin, "point", *spec, f"{db}", str(words)], env)

    words = _words(run(300, 1)[0])
    return run(words, LAT_REPEATS), words


def time_polar(n, k, sargs, db, harness, aff3ct_dir):
    """Single-thread per-frame decode_siho times (scripts/aff3ct_realtime point mode)."""
    dec, _ = sargs
    env = dict(os.environ, AFF3CT_CLI_PATH=aff3ct_dir)

    def run(words, repeats):
        cmd = [harness, "point", str(n), str(k), f"{db}", dec, "1" if n > 1024 else "0", str(words), str(repeats)]
        return _point(cmd, env, aff3ct_dir)

    words = _words(run(300, 1)[0])
    return run(words, LAT_REPEATS), words


def measure_latency(args):
    points = [(r["panel"], r["series"], float(r["ebn0"])) for r in csv.DictReader(open(CSV_PATH))]
    done = set()
    if os.path.exists(LAT_CSV_PATH):
        for row in csv.DictReader(open(LAT_CSV_PATH)):
            done.add((row["panel"], row["series"], float(row["ebn0"])))
    new = not os.path.exists(LAT_CSV_PATH)
    meta = {}
    for t, n, k, grid, ser in PANELS:
        for entry in ser:
            lab, kind, sargs, _, kk = series_opts(entry, grid, k)
            meta[(t, lab)] = (n, kk, kind, sargs)
    with open(LAT_CSV_PATH, "a", newline="") as fh:
        w = csv.writer(fh)
        if new:
            w.writerow(["panel", "series", "n", "k", "ebn0", "words", "us", "p99_us", "p999_us"])
        for title, label, db in points:
            if (title, label, db) in done:
                continue
            n, k, kind, sargs = meta[(title, label)]
            if kind == "polar":
                (us, p99, p999), words = time_polar(n, k, sargs, db, args.harness, args.aff3ct_dir)
            else:
                (us, p99, p999), words = time_ours(kind, sargs, db, args.realtime)
            w.writerow([title, label, n, k, db, words, f"{us:.3f}", f"{p99:.3f}", f"{p999:.3f}"])
            fh.flush()
            print(f"{title:<12} {label:<24} {db:5.2f} dB  mean {us:9.2f}  p99.9 {p999:9.2f} µs  ({words} words)",
                  flush=True)


def measure(args):
    os.makedirs(OUT_DIR, exist_ok=True)
    done = {}  # (panel, series, Eb/N0) -> WER already measured
    if os.path.exists(CSV_PATH):
        for row in csv.DictReader(open(CSV_PATH)):
            done[(row["panel"], row["series"], float(row["ebn0"]))] = float(row["wer"])
    new = not os.path.exists(CSV_PATH)
    with open(CSV_PATH, "a", newline="") as fh:
        w = csv.writer(fh)
        if new:
            w.writerow(["panel", "series", "n", "k", "ebn0", "errors", "words", "wer"])
        for title, n, k0, grid0, series in PANELS:
            for entry in series:
                label, kind, sargs, grid, k = series_opts(entry, grid0, k0)
                for db in grid:
                    if (title, label, db) in done:
                        if done[(title, label, db)] < STOP_BELOW:  # resume: this series already stopped here
                            break
                        continue
                    if kind == "polar":
                        errs, words = run_polar(n, k, sargs, db, args.aff3ct)
                    else:
                        errs, words = run_ours(kind, sargs, db, args.wer)
                    wer = errs / words
                    w.writerow([title, label, n, k, db, errs, words, f"{wer:.3e}"])
                    fh.flush()
                    print(f"{title:<12} {label:<24} {db:5.2f} dB  WER {wer:.2e} ({errs}/{words})", flush=True)
                    if wer < STOP_BELOW:
                        break


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    m = sub.add_parser("measure")
    m.add_argument("--wer", default=os.path.join(ROOT, "target", "release", "examples", "wer"))
    m.add_argument("--aff3ct", required=True)
    lm = sub.add_parser("measure-latency")
    lm.add_argument("--realtime", default=os.path.join(ROOT, "target", "release", "examples", "realtime"))
    lm.add_argument("--harness", default=os.path.join(HERE, "aff3ct_realtime", "aff3ct_realtime"))
    lm.add_argument("--aff3ct-dir", required=True, help="AFF3CT source checkout (holds the 5G frozen-bit tables)")
    args = p.parse_args()
    {"measure": measure, "measure-latency": measure_latency}[args.cmd](args)


if __name__ == "__main__":
    sys.exit(main())
