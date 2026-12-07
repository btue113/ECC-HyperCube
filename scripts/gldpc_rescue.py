#!/usr/bin/env python3
"""GLDPC floor with and without rescue: replay the saved failures -> docs/wer/gldpc_rescue.csv.

    cargo build --release --example gldpc_traps --example gldpc_rescue
    T=target/release/examples/gldpc_traps; mkdir -p target/traps
    $T 512 3.5 400000000 150 512 target/traps/llr_512_3.5.bin > target/traps/traps_512_3.5.txt  # etc.
    python3 scripts/gldpc_rescue.py target/traps          # idle machine: max_us is a timing

Every `traps_<n>_<db>.txt` / `llr_<n>_<db>.bin` pair holds every failure of plain BP in `words`
words. The rescue runs only on those blocks, so with it the WER over the same stream is
`(failures it leaves) / words`. For each pair and each budget it records the failures left, how
many of the rescues converged to a wrong codeword (undetected), and the mean and longest decode
time of a failed block (single thread). Pure-noise rows (`noise`) decode 2,000 noise blocks at the LLR scale of the same Eb/N0:
every one runs the whole budget, so their mean_us is the worst case without timing jitter, and `undetected` counts
noise blocks accepted as codewords.
"""
import csv
import glob
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOOL = os.path.join(ROOT, "target", "release", "examples", "gldpc_rescue")
BUDGETS = [(16, 20), (32, 20)]


def run(n, source, attempts, iters):
    out = subprocess.run([TOOL, str(n), source, f"lib:{attempts}", str(iters)], capture_output=True, text=True,
                         check=True).stdout.strip()
    _, blocks, fixed, failed, wrong, mean_re, _, max_us, mean_us = out.split(",")
    return int(blocks), int(fixed), int(failed), int(wrong), float(mean_re), float(max_us), float(mean_us)


def main():
    d = sys.argv[1]
    out = os.path.join(ROOT, "docs", "wer", "gldpc_rescue.csv")
    with open(out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["n", "k", "ebn0", "source", "words", "plain_errors", "attempts", "attempt_iters", "errors",
                    "undetected", "wer_plain", "wer", "mean_redecodes", "mean_us", "max_us"])
        pairs = sorted(glob.glob(os.path.join(d, "traps_*.txt")),
                       key=lambda p: tuple(float(x) for x in re.findall(r"traps_(\d+)_([\d.]+)\.txt", p)[0]))
        for txt in pairs:
            n, db = re.findall(r"traps_(\d+)_([\d.]+)\.txt", txt)[0]
            n, k = int(n), int(n) // 2 + 1
            words = int(open(txt).read().strip().splitlines()[-1].split()[1])
            llr = os.path.join(d, f"llr_{n}_{db}.bin")
            for a, it in BUDGETS:
                blocks, fixed, failed, wrong, mean_re, max_us, mean_us = run(n, llr, a, it)
                left = failed + wrong
                w.writerow([n, k, db, "awgn", words, blocks, a, it, left, wrong, f"{blocks / words:.3e}",
                            f"{left / words:.3e}", f"{mean_re:.2f}", f"{mean_us:.0f}", f"{max_us:.0f}"])
                print(f"n={n} {db} dB {a}x{it}: {blocks} -> {left} ({wrong} wrong), max {max_us:.0f} us",
                      file=sys.stderr)
                f.flush()
        for n, db in ((512, 3.5), (1024, 2.75), (2048, 2.5)):
            for a, it in [(0, 20)] + BUDGETS:  # 0 attempts: plain BP, the baseline worst case
                blocks, fixed, failed, wrong, mean_re, max_us, mean_us = run(n, f"noise:{db}:2000", a, it)
                w.writerow([n, n // 2 + 1, db, "noise", blocks, blocks, a, it, blocks, wrong, "", "",
                            f"{mean_re:.2f}", f"{mean_us:.0f}", f"{max_us:.0f}"])
                print(f"noise n={n} {a}x{it}: {wrong} of {blocks} accepted, max {max_us:.0f} us", file=sys.stderr)
                f.flush()


if __name__ == "__main__":
    main()
