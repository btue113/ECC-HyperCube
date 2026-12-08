#!/usr/bin/env python3
"""Regenerate tests/fixtures/cpp2013_{input,expected}: the original 2013 C++ program's output on
1,080 jobs, which tests/cli.rs compares the Rust `cubecode` binary against line for line.

    git clone https://github.com/bomot113/ECC-HyperCube /tmp/ecc2013 && make -C /tmp/ecc2013
    python3 scripts/cpp2013_fixture.py /tmp/ecc2013/cubecode

Jobs (fixed seeds), for every RM(r, m) with m = 2..8 and all three cache modes (n, p, f), and
for every third r at m = 9 and 10 without cache:
- encode two random messages;
- decode two random words (far beyond the error bound, where only an exact reimplementation of
  the voting gives the same answer);
- decode each encoded message with `t`, `t + 1` and `t + 2` random flips, `t` the program's own
  "Bit error tolerance".

Timing lines ("... in:") and "Cached:" lines are dropped from the stored output; the test ignores
them anyway.
"""
import math
import os
import random
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FIX = os.path.join(ROOT, "tests", "fixtures")


def keep(r, m, c):
    return m <= 8 or (m <= 10 and c == "n" and r % 3 == 1)


def run(binary, jobs):
    text = f"{len(jobs)}\n" + "\n".join(jobs) + "\n"
    return subprocess.run([binary], input=text, capture_output=True, text=True, check=True).stdout


def main():
    binary = sys.argv[1]
    rng = random.Random(2013)
    first = []
    for m in range(2, 11):
        for r in range(m):
            n, k = 2 ** m, sum(math.comb(m, i) for i in range(r + 1))
            for c in "npf":
                for _ in range(2 if m <= 8 else 1):
                    first.append(f"{r} {m} e {c} {''.join(rng.choice('01') for _ in range(k))}")
                    first.append(f"{r} {m} d {c} {''.join(rng.choice('01') for _ in range(n))}")
    # flips around the error bound, on the program's own codewords
    blocks = run(binary, first).split("--------------------------------\n")
    rng = random.Random(7)
    near = []
    for job, out in zip(first, blocks):
        r, m, e, c, _ = job.split()
        if e != "e":
            continue
        cw = re.search(r"encoded:(\S+)", out).group(1)
        t = int(re.search(r"tolerance:(\d+)", out).group(1))
        for flips in sorted({t, t + 1, t + 2}):
            if flips > len(cw):
                continue
            w = list(cw)
            for i in rng.sample(range(len(cw)), flips):
                w[i] = "1" if w[i] == "0" else "0"
            near.append(f"{r} {m} d {c} {''.join(w)}")
    jobs = [j for j in first + near if keep(int(j.split()[0]), int(j.split()[1]), j.split()[3])]
    expected = [l for l in run(binary, jobs).splitlines() if " in:" not in l and not l.startswith("Cached:")]
    with open(os.path.join(FIX, "cpp2013_input"), "w") as f:
        f.write(f"{len(jobs)}\n" + "\n".join(jobs) + "\n")
    with open(os.path.join(FIX, "cpp2013_expected"), "w") as f:
        f.write("\n".join(expected) + "\n")
    print(f"{len(jobs)} jobs", file=sys.stderr)


if __name__ == "__main__":
    main()
