#!/usr/bin/env python3
"""Hard-decision EG(2, 2^s) vs. equal-rate BCH WER curves for the README: measure, then plot.

    # 1. Measure docs/wer/eg_wer.csv using `examples/eg_cyclic_bench` (fast: ~15-30s on 8 cores)
    cargo build --release --example eg_cyclic_bench
    python3 scripts/eg_curves.py measure
    # 2. Plot docs/wer/eg_wer_curves.svg from docs/wer/eg_wer.csv (stdlib only, no matplotlib needed)
    python3 scripts/eg_curves.py plot

Each EG point runs multi-threaded `EgCyclic::decode_packed` over BSC random bit flips until
200 word errors or the frame cap (up to 2,000,000 blocks). BCH curves are the exact binomial
tail P(errors > t) for the two bracketing equal-rate primitive BCH codes (verified against
AFF3CT's algebraic BCH decoder).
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
SVG_PATH = os.path.join(OUT_DIR, "eg_wer_curves.svg")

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


def marker_svg(kind, cx, cy, color):
    # Matches wer_curves.svg: ms=6 (radius 3), white edge mew=1.2
    if kind == "o":
        return f'<circle cx="{cx:.2f}" cy="{cy:.2f}" r="3.2" fill="{color}" stroke="#ffffff" stroke-width="1.2"/>'
    if kind == "^":
        pts = f"{cx:.2f},{cy - 3.6:.2f} {cx - 3.4:.2f},{cy + 2.8:.2f} {cx + 3.4:.2f},{cy + 2.8:.2f}"
        return f'<polygon points="{pts}" fill="{color}" stroke="#ffffff" stroke-width="1.1" stroke-linejoin="round"/>'
    # "v"
    pts = f"{cx:.2f},{cy + 3.6:.2f} {cx - 3.4:.2f},{cy - 2.8:.2f} {cx + 3.4:.2f},{cy - 2.8:.2f}"
    return f'<polygon points="{pts}" fill="{color}" stroke="#ffffff" stroke-width="1.1" stroke-linejoin="round"/>'


def plot(_args):
    with open(CSV_PATH, encoding="utf-8") as fh:
        rows = list(csv.DictReader(fh))

    # Match docs/wer/wer_curves.svg exact palette & dimensions (width = 720pt).
    ink, muted, grid_c = "#0b0b0b", "#52514e", "#e2e1dc"
    font = "'DejaVu Sans', 'Helvetica', 'Arial', sans-serif"
    width, height = 720.0, 322.0

    # Layout: 3 equal panels in one row, shared Y axis on left.
    left_margin, right_margin = 56.0, 16.0
    top_plot, bottom_plot = 98.0, 274.0
    gap = 22.0
    panel_w = (width - left_margin - right_margin - 2 * gap) / 3.0
    panel_h = bottom_plot - top_plot

    y_min_exp, y_max_exp = -7, 0  # 1e-7 .. 1e0

    def y_map(val):
        lv = math.log10(val)
        frac = (lv - y_min_exp) / (y_max_exp - y_min_exp)
        return bottom_plot - frac * panel_h

    series_meta = [
        ("BCH_hi", "#eb6834", "6.5,3.0", "^"),
        ("BCH_lo", "#e87ba4", "6.5,3.0", "v"),
        ("EgCyclic", "#2a78d6", "", "o"),
    ]

    out = [
        '<?xml version="1.0" encoding="utf-8" standalone="no"?>',
        f'<svg width="{int(width)}pt" height="{int(height)}pt" viewBox="0 0 {int(width)} {int(height)}" '
        'xmlns="http://www.w3.org/2000/svg" version="1.1">',
        f'<rect width="{int(width)}" height="{int(height)}" fill="#ffffff"/>',
        # Title & subtitle (aligned with wer_curves.svg)
        f'<text x="46" y="24" font-family="{font}" font-size="13" font-weight="bold" fill="{ink}">'
        "EgCyclic vs. equal-rate BCH codes, hard-decision BSC</text>",
        f'<text x="46" y="40" font-family="{font}" font-size="9" fill="{muted}">'
        "Solid: ecc-hypercube EgCyclic (single block, 64–256 B table). Dashed: bracketing equal-rate BCH codes. Dotted: WER 1e-4.</text>",
    ]

    # Shared legend row
    legend_items = [
        ("EgCyclic (ecc-hypercube)", "#2a78d6", "", "o", 46.0),
        ("BCH, higher rate (t₁)", "#eb6834", "6.5,3.0", "^", 242.0),
        ("BCH, lower rate (t₂)", "#e87ba4", "6.5,3.0", "v", 418.0),
    ]
    ly = 58.0
    for label, color, dash, mk, lx in legend_items:
        da = f' stroke-dasharray="{dash}"' if dash else ""
        out.append(
            f'<line x1="{lx:.1f}" y1="{ly:.1f}" x2="{lx + 24:.1f}" y2="{ly:.1f}" '
            f'stroke="{color}" stroke-width="2"{da}/>'
        )
        out.append(marker_svg(mk, lx + 12.0, ly, color))
        out.append(
            f'<text x="{lx + 30:.1f}" y="{ly + 3.5:.1f}" font-family="{font}" font-size="9" fill="{ink}">'
            f"{label}</text>"
        )

    # Clip paths for each panel
    out.append("<defs>")
    for idx in range(len(PANELS)):
        x0 = left_margin + idx * (panel_w + gap)
        out.append(
            f'<clipPath id="clip_{idx}"><rect x="{x0:.2f}" y="{top_plot:.2f}" '
            f'width="{panel_w:.2f}" height="{panel_h:.2f}"/></clipPath>'
        )
    out.append("</defs>")

    # Shared Y axis label
    y_mid = (top_plot + bottom_plot) / 2.0
    out.append(
        f'<text x="15" y="{y_mid:.1f}" font-family="{font}" font-size="10" fill="{ink}" '
        f'text-anchor="middle" transform="rotate(-90 15 {y_mid:.1f})">Word error rate</text>'
    )

    for idx, (title, _s, n, k, t_hi, k_hi, t_lo, k_lo, grid, x_ticks, _) in enumerate(PANELS):
        x0 = left_margin + idx * (panel_w + gap)
        x1 = x0 + panel_w
        xmin, xmax = min(grid), max(grid)
        pad = (xmax - xmin) * 0.06
        x_lo, x_hi = xmin - pad, xmax + pad

        def x_map(val, x0=x0, x_lo=x_lo, x_hi=x_hi):
            return x0 + (val - x_lo) / (x_hi - x_lo) * panel_w

        # Panel title & compact rate/BCH subtitle
        rate_pct = 100.0 * k / n
        out.append(
            f'<text x="{x0:.2f}" y="{top_plot - 16:.2f}" font-family="{font}" font-size="10.5" '
            f'font-weight="bold" fill="{ink}">n, k = {title} ({rate_pct:.1f}%)</text>'
        )
        out.append(
            f'<text x="{x0:.2f}" y="{top_plot - 5:.2f}" font-family="{font}" font-size="8" fill="{muted}">'
            f"BCH t = {t_hi} (k={k_hi}) / t = {t_lo} (k={k_lo})</text>"
        )

        # Minor horizontal log grid lines
        for exp in range(y_min_exp, y_max_exp):
            for mult in (2, 3, 4, 5, 6, 7, 8, 9):
                ym = y_map(mult * (10.0 ** exp))
                out.append(
                    f'<line x1="{x0:.2f}" y1="{ym:.2f}" x2="{x1:.2f}" y2="{ym:.2f}" '
                    f'stroke="{grid_c}" stroke-width="0.4" opacity="0.6"/>'
                )

        # Major horizontal log grid lines + Y ticks on leftmost panel
        for exp in range(y_min_exp, y_max_exp + 1):
            ym = y_map(10.0 ** exp)
            out.append(
                f'<line x1="{x0:.2f}" y1="{ym:.2f}" x2="{x1:.2f}" y2="{ym:.2f}" '
                f'stroke="{grid_c}" stroke-width="0.8"/>'
            )
            if idx == 0:
                out.append(
                    f'<line x1="{x0 - 3.5:.2f}" y1="{ym:.2f}" x2="{x0:.2f}" y2="{ym:.2f}" '
                    f'stroke="{muted}" stroke-width="0.8"/>'
                )
                exp_str = f"−{abs(exp)}" if exp < 0 else f"{exp}"
                out.append(
                    f'<text x="{x0 - 6.5:.2f}" y="{ym + 3.4:.2f}" font-family="{font}" '
                    f'font-size="9.5" fill="{muted}" text-anchor="end">'
                    f'10<tspan dy="-4.0" font-size="6.8">{exp_str}</tspan></text>'
                )

        # Vertical major grid lines & X ticks
        for xt in x_ticks:
            xm = x_map(xt)
            out.append(
                f'<line x1="{xm:.2f}" y1="{top_plot:.2f}" x2="{xm:.2f}" y2="{bottom_plot:.2f}" '
                f'stroke="{grid_c}" stroke-width="0.8"/>'
            )
            out.append(
                f'<line x1="{xm:.2f}" y1="{bottom_plot:.2f}" x2="{xm:.2f}" y2="{bottom_plot + 3.5:.2f}" '
                f'stroke="{muted}" stroke-width="0.8"/>'
            )
            out.append(
                f'<text x="{xm:.2f}" y="{bottom_plot + 14.5:.2f}" font-family="{font}" '
                f'font-size="9.5" fill="{muted}" text-anchor="middle">{xt:g}</text>'
            )

        # Dotted 1e-4 reference line
        y_ref = y_map(1e-4)
        out.append(
            f'<line x1="{x0:.2f}" y1="{y_ref:.2f}" x2="{x1:.2f}" y2="{y_ref:.2f}" '
            f'stroke="{muted}" stroke-width="0.8" stroke-dasharray="1.5,2.2"/>'
        )

        # Plot curves (clipped to axes)
        out.append(f'<g clip-path="url(#clip_{idx})">')
        for sname, color, dash, mk in series_meta:
            pts = sorted(
                (float(r["p_pct"]), float(r["wer"]))
                for r in rows
                if r["panel"] == title and r["series"] == sname and float(r["wer"]) > 0.0
            )
            if not pts:
                continue
            da = f' stroke-dasharray="{dash}"' if dash else ""
            path_d = " ".join(
                f'{"M" if i == 0 else "L"} {x_map(px):.2f} {y_map(py):.2f}'
                for i, (px, py) in enumerate(pts)
            )
            out.append(
                f'<path d="{path_d}" fill="none" stroke="{color}" stroke-width="2" '
                f'stroke-linejoin="round" stroke-linecap="round"{da}/>'
            )
            for px, py in pts:
                if py >= 10.0 ** y_min_exp * 0.85:
                    out.append(marker_svg(mk, x_map(px), y_map(py), color))
        out.append("</g>")

        # Left and bottom spines only (top and right hidden, matching wer_curves.svg)
        out.append(
            f'<line x1="{x0:.2f}" y1="{top_plot:.2f}" x2="{x0:.2f}" y2="{bottom_plot:.2f}" '
            f'stroke="{muted}" stroke-width="0.8"/>'
        )
        out.append(
            f'<line x1="{x0:.2f}" y1="{bottom_plot:.2f}" x2="{x1:.2f}" y2="{bottom_plot:.2f}" '
            f'stroke="{muted}" stroke-width="0.8"/>'
        )

        # X axis label under each panel
        out.append(
            f'<text x="{(x0 + x1) / 2.0:.2f}" y="{bottom_plot + 32:.2f}" font-family="{font}" '
            f'font-size="10" fill="{ink}" text-anchor="middle">Bit flip rate (%)</text>'
        )

    out.append("</svg>\n")
    os.makedirs(OUT_DIR, exist_ok=True)
    with open(SVG_PATH, "w", encoding="utf-8") as fh:
        fh.write("\n".join(out))
    print(f"wrote {SVG_PATH}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    m = sub.add_parser("measure")
    m.add_argument(
        "--bench",
        default=os.path.join(ROOT, "target", "release", "examples", "eg_cyclic_bench"),
    )
    m.add_argument("--errors", type=int, default=TARGET_ERRORS)
    sub.add_parser("plot")
    args = p.parse_args()
    measure(args) if args.cmd == "measure" else plot(args)


if __name__ == "__main__":
    sys.exit(main())
