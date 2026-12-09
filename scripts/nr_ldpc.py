#!/usr/bin/env python3
"""Build the 5G NR LDPC code that carries k bits in n channel bits, as a parity-check matrix that
standard LDPC decoders (AFF3CT) can decode directly.

    python3 scripts/nr_ldpc.py <n> <k> [out_dir]      # default out_dir: target/nr_ldpc

Writes <out_dir>/nr_<n>_<k>.alist and nr_<n>_<k>.punct (the columns that are not transmitted,
whose LLRs are 0). Columns 0..k-1 are the payload bits.

The base graphs and shift tables come from 3GPP TS 38.212 (Tables 5.3.2-2 and 5.3.2-3). They
are not stored in this repository: the first run downloads the specification from the 3GPP
archive into <out_dir> and extracts the two tables to <out_dir>/bg.json.

The construction follows TS 38.212 for one code block with redundancy version 0 and no limited
buffer: base graph 2 when k <= 292, or k <= 3824 and k/n <= 0.67, or k/n <= 0.25, else base
graph 1 (5.2.2, with the payload k as the code block); the smallest lifting size Z with
Kb*Z >= k (5.2.2); shifts V mod Z for Z's set index (5.3.2); filler bits up to Kb*Z...22Z/10Z
(5.2.2); the first 2Z systematic bits punctured (5.3.2); and bit selection from the circular
buffer, skipping filler bits, until n bits are taken (5.4.2.1).

The decodable code keeps every bit except the filler bits (known zeros: their columns are
removed) and the extension parity bits that are never transmitted (each sits in exactly one
check, which carries no information without it: column and check are removed). The punctured
systematic bits stay, as unknowns. The script checks that the result has dimension exactly k.
"""
import io
import json
import os
import re
import sys
import urllib.request
import zipfile
import xml.etree.ElementTree as ET

SPEC_URL = "https://www.3gpp.org/ftp/Specs/archive/38_series/38.212/38212-j40.zip"
W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
# Lifting sizes Z = a * 2^j, set index iLS by a (TS 38.212 Table 5.3.2-1)
SETS = {2: 0, 3: 1, 5: 2, 7: 3, 9: 4, 11: 5, 13: 6, 15: 7}
LIFTS = sorted(a << j for a in SETS for j in range(8) if a << j <= 384)


def set_index(z):
    while z % 2 == 0 and z not in SETS:
        z //= 2
    return SETS[z]


def base_graphs(out_dir):
    """{1: [(row, col, v0..v7)], 2: [...]}, from the cached JSON or the downloaded spec."""
    cache = os.path.join(out_dir, "bg.json")
    if not os.path.exists(cache):
        os.makedirs(out_dir, exist_ok=True)
        print(f"downloading {SPEC_URL}", file=sys.stderr)
        req = urllib.request.Request(SPEC_URL, headers={"User-Agent": "Mozilla/5.0"})
        outer = zipfile.ZipFile(io.BytesIO(urllib.request.urlopen(req, timeout=120).read()))
        docx = next(n for n in outer.namelist() if n.endswith(".docx"))
        xml = zipfile.ZipFile(io.BytesIO(outer.read(docx))).read("word/document.xml")
        json.dump(parse_tables(xml), open(cache, "w"))
    bg = json.load(open(cache))
    return {1: bg["5.3.2-2"], 2: bg["5.3.2-3"]}


def parse_tables(document_xml):
    def text(el):
        return "".join(t.text or "" for t in el.iter(W + "t")).strip()

    body = ET.fromstring(document_xml).find(W + "body")
    caption, rows = "", {}
    for el in body:
        if el.tag == W + "p" and text(el).startswith("Table"):
            caption = text(el)
        elif el.tag == W + "tbl":
            m = re.match(r"Table (5\.3\.2-[23])", caption)
            if m:
                rows.setdefault(m.group(1), []).extend(
                    [text(tc) for tc in tr.findall(W + "tc")] for tr in el.iter(W + "tr"))
    out = {}
    for name, table in rows.items():
        entries = set()
        cur = [None, None]
        for r in table:  # each table row holds two entries side by side: i, j, V for 8 sets
            if not r or len(r) % 10:
                continue
            for h in range(len(r) // 10):
                cells = r[10 * h:10 * h + 10]
                if not all(re.fullmatch(r"\d+", c) for c in cells[1:]):
                    continue
                if re.fullmatch(r"\d+", cells[0]):
                    cur[h] = int(cells[0])
                if cur[h] is not None:
                    entries.add(tuple([cur[h]] + [int(c) for c in cells[1:]]))
        out[name] = sorted(entries)
    expected = {"5.3.2-2": 316, "5.3.2-3": 197}
    for name, count in expected.items():
        if len(out.get(name, [])) != count:
            raise SystemExit(f"table {name}: parsed {len(out.get(name, []))} entries, expected {count}")
    return out


def build(n, k, out_dir):
    rate = k / n
    bg = 2 if (k <= 292 or (k <= 3824 and rate <= 0.67) or rate <= 0.25) else 1
    rows, cols, info_cols = (46, 68, 22) if bg == 1 else (42, 52, 10)
    kb = 22 if bg == 1 else (10 if k > 640 else 9 if k > 560 else 8 if k > 192 else 6)
    z = next(z for z in LIFTS if kb * z >= k)
    ils = set_index(z)
    shifts = {(e[0], e[1]): e[2 + ils] % z for e in base_graphs(out_dir)[bg]}

    # bits of the lifted code: column c, offset t -> c*z + t; payload first, then filler
    total = cols * z
    filler = set(range(k, info_cols * z))
    # circular buffer starts after the 2z punctured bits; take n bits, skipping filler
    sent, pos = [], 2 * z
    while len(sent) < n:
        if pos >= total:
            raise SystemExit("n is larger than the mother code (repetition is not modelled)")
        if pos not in filler:
            sent.append(pos)
        pos += 1
    sent = set(sent)
    # extension parity bit of row i >= 4 sits at column info_cols + i, offset t (shift 0)
    dropped_rows, dropped_bits = set(), set(filler)
    for i in range(4, rows):
        for t in range(z):
            b = (info_cols + i) * z + t
            if b not in sent:
                dropped_rows.add(i * z + t)
                dropped_bits.add(b)
    keep_bits = [b for b in range(total) if b not in dropped_bits]
    col_of = {b: c for c, b in enumerate(keep_bits)}
    checks = []
    for i in range(rows):
        for t in range(z):
            if i * z + t in dropped_rows:
                continue
            row = [col_of[c * z + (t + v) % z] for (r, c), v in shifts.items()
                   if r == i and c * z + (t + v) % z in col_of]
            checks.append(sorted(row))
    punct = [col_of[b] for b in keep_bits if b not in sent]
    nn = len(keep_bits)
    dim = nn - gf2_rank(checks)
    assert all(col_of[b] == b for b in range(k)), "payload columns must come first"
    if dim != k or nn - len(punct) != n:
        raise SystemExit(f"construction error: dimension {dim} (want {k}), sent {nn - len(punct)} (want {n})")

    os.makedirs(out_dir, exist_ok=True)
    stem = os.path.join(out_dir, f"nr_{n}_{k}")
    write_alist(stem + ".alist", nn, checks)
    with open(stem + ".punct", "w") as f:
        f.write(" ".join(map(str, punct)) + "\n")
    print(f"{stem}.alist: 5G NR BG{bg}, Z = {z} (set {ils}), Kb = {kb}, {len(filler)} filler bits; "
          f"{nn} columns ({len(punct)} punctured, {n} sent), {len(checks)} checks, dimension {dim}")


def gf2_rank(checks):
    piv, rank = {}, 0
    for c in checks:
        r = 0
        for b in c:
            r ^= 1 << b
        while r:
            h = r.bit_length() - 1
            if h in piv:
                r ^= piv[h]
            else:
                piv[h] = r
                rank += 1
                break
    return rank


def write_alist(path, n, checks):
    vcols = [[] for _ in range(n)]
    for ci, c in enumerate(checks):
        for b in c:
            vcols[b].append(ci)
    with open(path, "w") as f:
        f.write(f"{n} {len(checks)}\n{max(map(len, vcols))} {max(map(len, checks))}\n")
        f.write(" ".join(str(len(c)) for c in vcols) + "\n" + " ".join(str(len(c)) for c in checks) + "\n")
        for c in vcols:
            f.write(" ".join(str(i + 1) for i in c) + "\n")
        for c in checks:
            f.write(" ".join(str(b + 1) for b in c) + "\n")


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    n, k = int(sys.argv[1]), int(sys.argv[2])
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    build(n, k, sys.argv[3] if len(sys.argv) > 3 else os.path.join(root, "target", "nr_ldpc"))


if __name__ == "__main__":
    main()
