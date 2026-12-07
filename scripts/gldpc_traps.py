#!/usr/bin/env python3
"""Group HypercubeGldpc floor failures into structures.

    cargo run --release --example gldpc_traps -- <n> wiring > wiring_<n>.txt
    cargo run --release --example gldpc_traps -- <n> <db> <words> <fails> > traps.txt
    python3 scripts/gldpc_traps.py wiring_<n>.txt traps.txt [traps2.txt ...]

Every bit sits in one Group-A cube (16 bits, extended Hamming (16, 11)) and one Group-B cube
(32 bits, (32, 26)). A component is satisfied by the wrong bits inside it when they form one of its
codewords: even count and the XOR of their in-cube slot numbers is 0. For each failure it reports
the trapping-set class (a, b) = (wrong bits, unsatisfied components), how many wrong bits are
covered on both sides by satisfied components (the core that keeps BP stuck), and how often the
same positions and the same satisfied local patterns recur across failures.
"""
import collections
import random
import sys


def load_failures(path):
    fails, words = [], None
    for line in open(path):
        if line.startswith("#"):
            words = int(line.split()[1])
            continue
        f = line.split()
        fails.append((f[0] == "1", tuple(int(x) for x in f[2:])))
    return fails, words


def main():
    order = [int(x) for x in open(sys.argv[1]).read().split()]
    n = len(order)
    where_b = [None] * n
    for pos, bit in enumerate(order):
        where_b[bit] = (pos // 32, pos % 32)

    def comps(bit):
        return (("A", bit // 16), bit % 16), (("B",) + (where_b[bit][0],), where_b[bit][1])

    for path in sys.argv[2:]:
        fails, words = load_failures(path)
        print(f"== {path}: {len(fails)} failures in {words} words, n = {n}")
        classes = collections.Counter()
        exact = collections.Counter()
        patterns = collections.Counter()
        bit_freq = collections.Counter()
        core_sizes = collections.Counter()
        unsat_per_bit = collections.Counter()
        converged = 0
        for conv, bits in fails:
            converged += conv
            exact[bits] += 1
            bit_freq.update(bits)
            members = collections.defaultdict(list)
            for b in bits:
                for comp, slot in comps(b):
                    members[comp].append((slot, b))
            sat = {}
            for comp, slots in members.items():
                x = 0
                for s, _ in slots:
                    x ^= s
                sat[comp] = len(slots) % 2 == 0 and x == 0
                if sat[comp]:
                    patterns[(comp, tuple(sorted(b for _, b in slots)))] += 1
            unsat = sum(1 for v in sat.values() if not v)
            classes[(len(bits), unsat)] += 1
            core = 0
            for b in bits:
                u = sum(1 for comp, _ in comps(b) if not sat[comp])
                unsat_per_bit[u] += 1
                core += u == 0
            core_sizes[core] += 1

        total_bits = sum(bit_freq.values())
        print(f"  converged to a wrong codeword: {converged}")
        print("  (a, b) = (wrong bits, unsatisfied components), most common:",
              ", ".join(f"({a},{b})x{c}" for (a, b), c in classes.most_common(12)))
        bs = collections.Counter()
        for (a, b), c in classes.items():
            bs[b] += c
        print("  unsatisfied components per failure: " + ", ".join(f"{b}: {c}" for b, c in sorted(bs.items())))
        print("  unsatisfied components per wrong bit: "
              + ", ".join(f"{u}: {100 * c / total_bits:.1f}%" for u, c in sorted(unsat_per_bit.items())))
        print("  core (wrong bits with both components satisfied) size:",
              ", ".join(f"{s}x{c}" for s, c in sorted(core_sizes.items())))
        dup = [(c, bits) for bits, c in exact.items() if c > 1]
        print(f"  distinct position sets: {len(exact)} of {len(fails)}; repeated: "
              + (", ".join(f"{c}x w{len(b)}" for c, b in sorted(dup, reverse=True)[:10]) or "none"))
        rep = [(c, k) for k, c in patterns.items() if c > 1]
        print(f"  satisfied local patterns (component holding a nonzero local codeword): "
              f"{sum(patterns.values())} in total, {len(patterns)} distinct, {len(rep)} seen more than once")
        for c, (comp, bits) in sorted(rep, reverse=True)[:8]:
            print(f"    {c}x {comp[0]}{comp[1]} bits {bits}")
        top = bit_freq.most_common(10)
        share = sum(c for _, c in bit_freq.most_common(n // 32)) / total_bits
        # the same share for random position sets of the same sizes
        rng, base = random.Random(1), []
        for _ in range(20):
            f = collections.Counter()
            for _, bits in fails:
                f.update(rng.sample(range(n), len(bits)))
            base.append(sum(c for _, c in f.most_common(n // 32)) / total_bits)
        uniform = sum(base) / len(base)
        print(f"  bits ever wrong: {len(bit_freq)} of {n}; the top {n // 32} bits carry {100 * share:.1f}% "
              f"of wrong-bit occurrences (random sets of the same sizes: {100 * uniform:.1f}%); top: "
              + ", ".join(f"{b}x{c}" for b, c in top))


if __name__ == "__main__":
    main()
