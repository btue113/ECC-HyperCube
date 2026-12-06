#!/usr/bin/env python3
"""README charts: Plotly figures from the measured CSVs in docs/wer/.

    pip install plotly kaleido      # kaleido renders the static SVGs (it uses a local Chrome)
    python3 scripts/charts.py       # writes docs/wer/<chart>.html and docs/wer/<chart>.svg

Each chart is written twice from the same figure: an interactive page (hover for exact values,
click the legend to hide a curve) and a static SVG preview that the README embeds and links to
the interactive page on GitHub Pages. Every WER panel also draws the finite-length limit for its
(n, k): the normal approximation (Polyanskiy, Poor & Verdú 2010), roughly the best any code of
that size can do, on BPSK/AWGN for the soft charts and on the BSC for the hard ones.

Data:
    wer.csv, latency.csv        soft decoding (scripts/wer_curves.py measure / measure-latency)
    realtime.csv                tail latency and worst case (cargo run --release --example realtime,
                                then scripts/aff3ct_realtime appends the polar rows)
    eg_wer.csv, eg_latency.csv  hard decoding (scripts/eg_curves.py measure / measure-latency)
"""
import csv
import math
import os
import sys
from statistics import NormalDist

import plotly.graph_objects as go
from plotly.subplots import make_subplots

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(ROOT, "docs", "wer")
sys.path.insert(0, HERE)
from normal_approx import info_density_moments  # noqa: E402  (stdlib-only helper in this folder)

INK, MUTED, GRID, LIMIT = "#18181a", "#5d5c66", "#e6e5e0", "#3c3b40"
FONT = "Inter, 'Helvetica Neue', Helvetica, Arial, sans-serif"
Q = NormalDist()

# Decoder families: colour, dash, marker. One legend entry per family across all panels.
FAMILIES = {
    "Ag3 (512, 223) line bundles": ("#c23b6e", "solid", "cross"),
    "RM ensemble 32×8": ("#2a78d6", "solid", "circle"),
    "RM ensemble, fast (8×4; 16×4 at n = 512)": ("#158f64", "solid", "square"),
    "Hypercube GLDPC": ("#6250d6", "solid", "diamond"),
    "Polar SCL8 + CRC-11 (AFF3CT)": ("#d9581f", "dash", "triangle-up"),
    "Polar ASCL128 + CRC-11 (AFF3CT)": ("#d0628e", "dash", "triangle-down"),
    "EgCyclic": ("#2a78d6", "solid", "circle"),
    "BCH, next rate below EgCyclic": ("#d9581f", "dash", "triangle-up"),
    "BCH, next rate above EgCyclic": ("#d0628e", "dash", "triangle-down"),
}
SOFT_FAMILY = {
    "Ag3 (512, 223)": "Ag3 (512, 223) line bundles",
    "RM ensemble 32×8": "RM ensemble 32×8",
    "RM ensemble 8×4": "RM ensemble, fast (8×4; 16×4 at n = 512)",
    "RM ensemble 16×4": "RM ensemble, fast (8×4; 16×4 at n = 512)",
    "GLDPC (512, 257)": "Hypercube GLDPC",
    "GLDPC (1024, 513)": "Hypercube GLDPC",
    "GLDPC (2048, 1025)": "Hypercube GLDPC",
    "Polar SCL8 + CRC-11": "Polar SCL8 + CRC-11 (AFF3CT)",
    "Polar ASCL128 + CRC-11": "Polar ASCL128 + CRC-11 (AFF3CT)",
}
HARD_FAMILY = {"EgCyclic": "EgCyclic", "BCH_lo": "BCH, next rate below EgCyclic",
               "BCH_hi": "BCH, next rate above EgCyclic"}
SOFT_PANELS = ["(128, 64)", "(256, 163)", "(512, 256)", "(1024, 513)", "(2048, 1025)"]
HARD_PANELS = ["(255, 175)", "(1023, 781)", "(4095, 3367)"]


def rows(name):
    with open(os.path.join(OUT, name), encoding="utf-8", newline="") as fh:
        return list(csv.DictReader(fh))


def awgn_limit(n, k, ebn0):
    """Normal-approximation WER of the best (n, k) code on BPSK/AWGN at Eb/N0 (dB), rate k/n."""
    sigma = math.sqrt(1.0 / (2.0 * (k / n) * 10 ** (ebn0 / 10.0)))
    c, v = info_density_moments(sigma, steps=1200)
    return 1.0 - Q.cdf((n * c - k + 0.5 * math.log2(n)) / math.sqrt(n * v))


def bsc_limit(n, k, p):
    """Normal-approximation WER of the best (n, k) code on the BSC with flip probability p."""
    h = -p * math.log2(p) - (1 - p) * math.log2(1 - p)
    v = p * (1 - p) * math.log2((1 - p) / p) ** 2
    return 1.0 - Q.cdf((n * (1 - h) - k + 0.5 * math.log2(n)) / math.sqrt(n * v))


def base_figure(panels, cols, height, title, subtitle):
    fig = make_subplots(rows=math.ceil(len(panels) / cols), cols=cols, shared_yaxes=True,
                        subplot_titles=[f"n, k = {p}" for p in panels],
                        horizontal_spacing=0.04, vertical_spacing=0.13)
    fig.update_layout(
        width=1200, height=height, template="plotly_white", paper_bgcolor="white", plot_bgcolor="white",
        font=dict(family=FONT, size=14, color=INK),
        title=dict(text=f"<b>{title}</b><br><span style='font-size:13px;color:{MUTED}'>{subtitle}</span>",
                   x=0.01, xanchor="left", y=1, yanchor="top", pad=dict(t=16), font=dict(size=20)),
        margin=dict(l=80, r=24, t=215, b=70),
        legend=dict(orientation="h", x=0.0, xanchor="left", yref="container", y=1 - 122 / height,
                    yanchor="top", font=dict(size=13),
                    itemclick="toggle", itemdoubleclick="toggleothers", entrywidth=0, tracegroupgap=4),
        hovermode="closest", hoverlabel=dict(font=dict(family=FONT, size=13)),
    )
    for a in fig.layout.annotations:  # panel titles
        a.update(x=a.x - 0.5 / cols + 0.012, xanchor="left", font=dict(size=15, color=INK))
    fig.update_xaxes(gridcolor=GRID, zeroline=False, linecolor=MUTED, ticks="outside", tickcolor=MUTED,
                     color=MUTED, showline=True)
    fig.update_yaxes(gridcolor=GRID, zeroline=False, linecolor=MUTED, color=MUTED, showline=True,
                     type="log", exponentformat="power", minor=dict(showgrid=True, gridcolor="#f1f0ec"))
    return fig


def add_series(fig, row, col, family, label, xs, ys, hover, seen, xunit):
    color, dash, symbol = FAMILIES[family]
    fig.add_trace(go.Scatter(
        x=xs, y=ys, mode="lines+markers", name=family, legendgroup=family, showlegend=family not in seen,
        line=dict(color=color, width=2.6, dash=dash),
        marker=dict(color=color, size=9, symbol=symbol, line=dict(color="white" if symbol != "cross" else color,
                                                                   width=1.2)),
        customdata=hover, hovertemplate=f"<b>{label}</b><br>{xunit}<br>%{{customdata}}<extra></extra>",
    ), row=row, col=col)
    seen.add(family)


def add_limit(fig, row, col, label, xs, ys, seen, dash="longdash"):
    pts = [(x, y) for x, y in zip(xs, ys) if 1e-8 < y < 0.97]
    name = "Finite-length limit (normal approximation)"
    fig.add_trace(go.Scatter(
        x=[p[0] for p in pts], y=[p[1] for p in pts], mode="lines", name=name, legendgroup="limit",
        showlegend="limit" not in seen, line=dict(color=LIMIT, width=1.6, dash=dash),
        hovertemplate=f"<b>Limit {label}</b><br>%{{x:.3g}}<br>WER %{{y:.2e}}<extra></extra>",
    ), row=row, col=col)
    seen.add("limit")


def ref_line(fig, row, col):
    fig.add_hline(y=1e-4, line=dict(color=MUTED, width=1, dash="dot"), row=row, col=col)


def soft_wer(panels=SOFT_PANELS, cols=3, height=1000, keep=None, title=None, subtitle=None):
    """WER vs. Eb/N0 per panel, with each code's finite-length limit. `keep` filters series names."""
    data = [d for d in rows("wer.csv") if keep is None or keep(d["series"])]
    fig = base_figure(panels, cols, height,
                      title or "Soft decision: ecc-hypercube vs. 5G polar codes, BPSK/AWGN",
                      subtitle or "Word error rate vs. Eb/N0 on the payload rate k/n, 8 threads, ~100 word errors per point. "
                      "Polar: AFF3CT (5G construction; Gaussian approximation at n = 2048), same payload k plus CRC-11."
                      "<br>Dashed grey: the finite-length limit for each panel's (n, k); Ag3 has k = 223, so its limit "
                      "sits left of the rate-½ one. Dotted: WER 10⁻⁴.")
    seen = set()
    nrows = math.ceil(len(panels) / cols)
    for i, panel in enumerate(panels):
        r, c = i // cols + 1, i % cols + 1
        series = sorted({d["series"] for d in data if d["panel"] == panel}, key=list(SOFT_FAMILY).index)
        limits = {}
        for s_ in series:
            pts = sorted((float(d["ebn0"]), int(d["errors"]), int(d["words"]), int(d["n"]), int(d["k"]))
                         for d in data if d["panel"] == panel and d["series"] == s_ and int(d["errors"]) > 0)
            n, k = pts[0][3], pts[0][4]
            limits[(n, k)] = True
            add_series(fig, r, c, SOFT_FAMILY[s_], f"{s_}", [p[0] for p in pts], [p[1] / p[2] for p in pts],
                       [f"WER {e / w:.2e}  ({e:,} / {w:,} words)" for _, e, w, _, _ in pts], seen,
                       "Eb/N0 %{x:.2f} dB")
        xs = [0.5 + j * 0.025 for j in range(170)]
        drawn = []
        for (n, k) in sorted(limits, key=lambda nk: -nk[1]):
            if any(abs(k - kd) <= 2 for kd in drawn):  # e.g. GLDPC (512, 257) next to (512, 256): same curve
                continue
            drawn.append(k)
            add_limit(fig, r, c, f"({n}, {k})", xs, [awgn_limit(n, k, x) for x in xs], seen,
                      dash="longdash" if k != 223 else "dashdot")
        ref_line(fig, r, c)
        lo = min(float(d["ebn0"]) for d in data if d["panel"] == panel)
        hi = max(float(d["ebn0"]) for d in data if d["panel"] == panel)
        fig.update_xaxes(range=[lo - 0.75, hi + 0.15], dtick=0.5, row=r, col=c)
        fig.update_xaxes(title_text="Eb/N0 (dB)" if r == nrows else None, row=r, col=c)
    fig.update_yaxes(range=[-6, 0], dtick=1)
    fig.update_yaxes(title_text="Word error rate", col=1)
    return fig


def two_row(top, bottom, panels, title, subtitle, x_title, x_ranges, top_y, bottom_y, top_range, bottom_range,
            ref=True, height=960, third=None):
    """Stack a 1-row figure of error rates (`top`) over a 1-row figure of decode times (`bottom`), same panels.
    `third` = (figure, y title, y range) adds a third row under `bottom`."""
    cols = len(panels)
    nrows = 3 if third else 2
    fig = make_subplots(rows=nrows, cols=cols, shared_xaxes=True, shared_yaxes=True,
                        vertical_spacing=0.06 if third else 0.08, horizontal_spacing=0.04,
                        row_heights=[0.46, 0.27, 0.27] if third else [0.6, 0.4])
    fig.update_layout(
        width=1200, height=height, template="plotly_white", paper_bgcolor="white", plot_bgcolor="white",
        font=dict(family=FONT, size=14, color=INK), hovermode="closest", hoverlabel=dict(font=dict(family=FONT, size=13)),
        legend=dict(orientation="h", x=0.0, xanchor="left", yref="container", y=1 - 132 / height, yanchor="top",
                    font=dict(size=13), itemclick="toggle", itemdoubleclick="toggleothers"),
        title=dict(text=f"<b>{title}</b><br><span style='font-size:13px;color:{MUTED}'>{subtitle}</span>",
                   x=0.01, xanchor="left", y=1, yanchor="top", pad=dict(t=16), font=dict(size=20)),
        margin=dict(l=80, r=24, t=250, b=70))
    axis_col = lambda name: 1 if name in ("x", None) else int(name[1:])
    for tr in top.data:
        fig.add_trace(tr, row=1, col=axis_col(tr.xaxis))
    for r, part in enumerate([bottom] + ([third[0]] if third else []), start=2):
        for tr in part.data:
            tr.showlegend = False
            fig.add_trace(tr, row=r, col=axis_col(tr.xaxis))
    for i, p in enumerate(panels):
        ax = "" if i == 0 else str(i + 1)
        fig.add_annotation(text=f"n, k = {p}", xref=f"x{ax} domain", yref=f"y{ax} domain", x=0.0, y=1.06,
                           xanchor="left", yanchor="bottom", showarrow=False, font=dict(size=15, color=INK))
        if ref:
            ref_line(fig, 1, i + 1)
        for r in range(1, nrows + 1):
            fig.update_xaxes(range=x_ranges[i], row=r, col=i + 1)
        fig.update_xaxes(title_text=x_title, row=nrows, col=i + 1)
    fig.update_xaxes(gridcolor=GRID, zeroline=False, linecolor=MUTED, ticks="outside", tickcolor=MUTED, color=MUTED,
                     showline=True)
    fig.update_yaxes(gridcolor=GRID, zeroline=False, linecolor=MUTED, color=MUTED, showline=True, type="log",
                     exponentformat="power", minor=dict(showgrid=True, gridcolor="#f1f0ec"))
    fig.update_yaxes(range=top_range, dtick=1, row=1)
    fig.update_yaxes(range=bottom_range, dtick=1, row=2, exponentformat="none")
    fig.update_yaxes(title_text=top_y, row=1, col=1)
    fig.update_yaxes(title_text=bottom_y, row=2, col=1)
    if third:
        fig.update_yaxes(range=third[2], dtick=1, row=3, exponentformat="none")
        fig.update_yaxes(title_text=third[1], row=3, col=1)
    return fig


def soft_overview(panels, keep, title, subtitle):
    wer = rows("wer.csv")
    ranges = []
    for p in panels:
        xs = [float(d["ebn0"]) for d in wer if d["panel"] == p]
        ranges.append([min(xs) - 0.75, max(xs) + 0.15])
    lat = [d for d in rows("latency.csv") if d["panel"] in panels and keep(d["series"])]
    lo = math.floor(math.log10(min(float(d["us"]) for d in lat)) * 2) / 2
    hi = math.ceil(math.log10(max(float(d["p999_us"]) for d in lat)) * 2) / 2
    return two_row(soft_wer(panels, cols=len(panels), height=620, keep=keep),
                   soft_latency(panels, cols=len(panels), keep=keep), panels, title, subtitle, "Eb/N0 (dB)", ranges,
                   "Word error rate", "Mean µs per word", [-6, 0], [lo, hi], height=1180,
                   third=(soft_latency(panels, cols=len(panels), keep=keep, stat="p999_us"), "p99.9 µs per word",
                          [lo, hi]))


def rm_overview():
    return soft_overview(["(128, 64)", "(256, 163)"], lambda s_: s_.startswith(("RM", "Polar")),
                         "RM ensemble vs. 5G polar codes on short messages",
                         "Top: word error rate, BPSK/AWGN, same payload k. Middle and bottom: mean and p99.9 decode time per word, "
                         "each word timed on its own<br>on one Apple M3 Pro core, at the same points. Polar: AFF3CT, 5G "
                         "construction plus CRC-11. The RM ensemble has the lowest error rate;<br>near WER 10⁻⁴ its 8×4 "
                         "setting is 2.6–4.3× faster than SCL8 on average but 1.3–2.2× slower at p99.9. "
                         "Dashed grey: finite-length limit. Dotted: WER 10⁻⁴.")


def gldpc_overview():
    return soft_overview(["(512, 256)", "(1024, 513)", "(2048, 1025)"], lambda s_: s_.startswith(("GLDPC", "Polar")),
                         "Hypercube GLDPC vs. 5G polar codes on medium blocks",
                         "Top: word error rate, BPSK/AWGN, rate ½. Middle and bottom: mean and p99.9 decode time per word, each word "
                         "timed on its own on one Apple M3 Pro core.<br>Polar: AFF3CT plus CRC-11 (5G construction; "
                         "Gaussian approximation at n = 2048). Near WER 10⁻⁴ GLDPC is 2.7–6.1× faster than SCL8 on "
                         "average<br>and 1.3–2.6× at p99.9; above WER 10⁻³ its p99.9 is the full 50 iterations. "
                         "Dashed grey: finite-length limit. Dotted: WER 10⁻⁴.")


def eg_overview():
    top = hard("wer", "", "", "", True)
    bottom = hard("us", "", "", "", False)
    data = rows("eg_wer.csv")
    ranges = []
    for p in HARD_PANELS:
        ps = sorted({float(d["p_pct"]) for d in data if d["panel"] == p})
        ranges.append([ps[0] - 0.45, ps[-1] + 0.1])
    return two_row(top, bottom, HARD_PANELS, "EgCyclic vs. equal-rate BCH codes, hard decision",
                   "Top: word error rate on the binary symmetric channel vs. bit flip rate; BCH is the exact tail "
                   "P(errors > t) of the two equal-rate<br>BCH codes just below and above EgCyclic's rate. Bottom: decode "
                   "time per block on one Apple M3 Pro core; BCH is the Linux kernel's lib/bch.c.<br>EgCyclic has the "
                   "lower error rate and is faster on noisy blocks. Dashed grey: finite-length limit on the BSC. "
                   "Dotted: WER 10⁻⁴.", "Bit flip rate (%)", ranges, "Word error rate", "µs per block (1 thread)",
                   [-7, 0], [-0.7, 2.3])


def soft_latency(panels=SOFT_PANELS, cols=3, keep=None, stat="us"):
    data = [d for d in rows("latency.csv") if keep is None or keep(d["series"])]
    wer = rows("wer.csv")
    which = "Mean" if stat == "us" else "p99.9 (1 word in 1,000 is slower)"
    fig = base_figure(panels, cols, 980, f"Decode time, {which.split()[0]}: ecc-hypercube vs. 5G polar codes, one thread",
                      f"{which} pure-decode µs per word on one Apple M3 Pro core, each word timed on its own, at the "
                      "same points as the WER chart. Polar: AFF3CT decode_siho.")
    seen = set()
    for i, panel in enumerate(panels):
        r, c = i // cols + 1, i % cols + 1
        series = sorted({d["series"] for d in data if d["panel"] == panel}, key=list(SOFT_FAMILY).index)
        for s in series:
            pts = sorted((float(d["ebn0"]), float(d[stat])) for d in data if d["panel"] == panel and d["series"] == s)
            werat = {float(w["ebn0"]): float(w["wer"]) for w in wer if w["panel"] == panel and w["series"] == s}
            add_series(fig, r, c, SOFT_FAMILY[s], s, [p[0] for p in pts], [p[1] for p in pts],
                       [f"{'mean' if stat == 'us' else 'p99.9'} {us:,.1f} µs per word  "
                        f"(WER {werat.get(x, float('nan')):.1e})" for x, us in pts], seen,
                       "Eb/N0 %{x:.2f} dB")
        fig.update_xaxes(dtick=0.5, title_text="Eb/N0 (dB)" if r == 2 else None, row=r, col=c)
    fig.update_yaxes(dtick=1)
    fig.update_yaxes(title_text=f"{which.split()[0]} decode time per word (µs)", col=1)
    return fig


def hard(value_key, title, subtitle, y_title, with_limit):
    data = rows("eg_wer.csv" if value_key == "wer" else "eg_latency.csv")
    fig = base_figure(HARD_PANELS, 3, 700, title, subtitle)
    seen = set()
    for i, panel in enumerate(HARD_PANELS):
        c = i + 1
        for s in ("EgCyclic", "BCH_lo", "BCH_hi"):
            ds = sorted((d for d in data if d["panel"] == panel and d["series"] == s), key=lambda d: float(d["p_pct"]))
            ds = [d for d in ds if float(d[value_key]) > 0]
            if not ds:
                continue
            n, k = int(ds[0]["n"]), int(ds[0]["k"])
            label = f"EgCyclic ({n}, {k})" if s == "EgCyclic" else f"BCH ({n}, {k})"
            if value_key == "wer":
                hover = [(f"WER {float(d['wer']):.2e}  ({int(d['errors']):,} / {int(d['words']):,} blocks)"
                          if d["errors"] else f"WER {float(d['wer']):.2e}  (exact)") for d in ds]
            else:
                hover = [f"{float(d['us']):,.2f} µs per block" for d in ds]
            add_series(fig, 1, c, HARD_FAMILY[s], label, [float(d["p_pct"]) for d in ds],
                       [float(d[value_key]) for d in ds], hover, seen, "flip rate %{x:.3g}%")
        if with_limit:
            eg = [d for d in data if d["panel"] == panel and d["series"] == "EgCyclic"]
            n, k = int(eg[0]["n"]), int(eg[0]["k"])
            ps = sorted({float(d["p_pct"]) for d in data if d["panel"] == panel})
            xs = [ps[0] - 0.4 + j * (ps[-1] - ps[0] + 0.55) / 120 for j in range(121)]
            add_limit(fig, 1, c, f"({n}, {k})", xs, [bsc_limit(n, k, x / 100) for x in xs], seen)
            ref_line(fig, 1, c)
        ps = sorted({float(d["p_pct"]) for d in data if d["panel"] == panel})
        fig.update_xaxes(range=[ps[0] - (0.45 if with_limit else 0.1), ps[-1] + 0.1], title_text="Bit flip rate (%)",
                         row=1, col=c)
    if value_key == "wer":
        fig.update_yaxes(range=[-7, 0], dtick=1)
    else:
        fig.update_yaxes(dtick=1)
    fig.update_yaxes(title_text=y_title, col=1)
    return fig


def realtime():
    """Tail latency and worst case, one block at a time on one thread: examples/realtime.rs for
    ecc-hypercube, scripts/aff3ct_realtime for AFF3CT's polar decoders."""
    data = rows("realtime.csv")
    order = ["RM", "GLDPC", "Ag3", "Polar SCL8", "Polar ASCL128"]
    family = {"RM": "RM ensemble, fast (8×4; 16×4 at n = 512)", "GLDPC": "Hypercube GLDPC",
              "Ag3": "Ag3 (512, 223) line bundles", "Polar SCL8": "Polar SCL8 + CRC-11 (AFF3CT)",
              "Polar ASCL128": "Polar ASCL128 + CRC-11 (AFF3CT)"}
    short = {"RM": None, "GLDPC": "GLDPC", "Ag3": "Ag3", "Polar SCL8": "SCL8", "Polar ASCL128": "ASCL128"}

    def kind(d):
        return next(o for o in reversed(order) if d["decoder"].startswith(o))

    data.sort(key=lambda d: (int(d["n"]), order.index(kind(d))))
    stats = [("mean", "Mean", "circle"), ("p99", "p99", "diamond"), ("p999", "p99.9", "x-thin")]
    height = 1160
    fig = make_subplots(rows=2, cols=1, shared_xaxes=False, vertical_spacing=0.14,
                        subplot_titles=["At the operating point (each decoder near its own WER 10⁻⁴)",
                                        "Worst case: pure noise, full iteration, copy or list budget"])
    fig.update_layout(
        width=1200, height=height, template="plotly_white", paper_bgcolor="white", plot_bgcolor="white",
        font=dict(family=FONT, size=14, color=INK),
        title=dict(text="<b>Decode time per block: mean, p99 and p99.9, one thread (software, not hardware)</b><br>"
                        f"<span style='font-size:13px;color:{MUTED}'>One Apple M3 Pro core, one block at a time, "
                        "smallest of 6 repeats over the same blocks. Polar: AFF3CT v3.0.2 fast decoders, 5G "
                        "construction (GA at n = 2048), timed per decode_siho call.<br>Pure noise makes GLDPC and "
                        "Ag3 run all 50 iterations, the RM ensemble every copy, and ASCL128 its full L = 128 list.<br>"
                        "Maximum times (in realtime.csv) are left out: they mostly measure operating-system "
                        "preemption.<br><b>Software times: hardware polar list decoders (L = 8) are about 100× faster, "
                        "and no hardware version of these ecc-hypercube decoders exists yet.</b></span>",
                   x=0.01, xanchor="left", y=1, yanchor="top", pad=dict(t=16), font=dict(size=20)),
        margin=dict(l=80, r=24, t=295, b=70),
        legend=dict(orientation="h", x=0.0, xanchor="left", yref="container", y=1 - 175 / height,
                    yanchor="top", font=dict(size=13), entrywidth=0),
        hovermode="closest", hoverlabel=dict(font=dict(family=FONT, size=13)),
    )
    for a in fig.layout.annotations:
        a.update(x=0.012, xanchor="left", font=dict(size=15, color=INK))
    labels = []
    for d in data:
        name = short[kind(d)] or d["decoder"].split(" (")[0].replace("RM ensemble", "RM")
        labels.append(f"{name}<br>n = {d['n']}")
    seen = set()
    for row, prefix in ((1, ""), (2, "noise_")):
        for d, lab in zip(data, labels):
            fam = family[kind(d)]
            color, dash, _ = FAMILIES[fam]
            vals = {key: float(d[f"{prefix}{key}_us"]) for key, _, _ in stats}
            fig.add_trace(go.Scatter(x=[lab, lab], y=[vals["mean"], vals["p999"]], mode="lines",
                                     line=dict(color=color, width=3, dash="dot" if dash != "solid" else "solid"),
                                     opacity=0.45, showlegend=False, hoverinfo="skip"), row=row, col=1)
            extra = (f"<br>noise accepted as valid: {d['noise_accepted']} of {d['noise_words']}" if prefix
                     else f"<br>Eb/N0 {d['ebn0']} dB, {d['errors']} errors in {d['words']} blocks")
            for key, name, symbol in stats:
                fig.add_trace(go.Scatter(
                    x=[lab], y=[vals[key]], mode="markers", name=fam, legendgroup=fam,
                    showlegend=key == "mean" and fam not in seen,
                    marker=dict(color=color, size=12 if key != "p999" else 13, symbol=symbol,
                                line=dict(color="white" if symbol != "x-thin" else color, width=2)),
                    hovertemplate=f"<b>{d['decoder']}</b><br>{name}: %{{y:,.1f}} µs{extra}<extra></extra>",
                ), row=row, col=1)
                if key == "mean":
                    seen.add(fam)
    for key, name, symbol in stats:  # legend entries for the marker shapes
        fig.add_trace(go.Scatter(x=[None], y=[None], mode="markers", name=name,
                                 marker=dict(color=MUTED, size=11, symbol=symbol,
                                             line=dict(color="white" if symbol != "x-thin" else MUTED, width=2))),
                      row=1, col=1)
    fig.update_xaxes(gridcolor=GRID, linecolor=MUTED, color=MUTED, showline=True, tickfont=dict(size=11),
                     tickangle=0, categoryorder="array", categoryarray=labels)
    fig.update_yaxes(gridcolor=GRID, zeroline=False, linecolor=MUTED, color=MUTED, showline=True,
                     type="log", exponentformat="power", dtick=1, minor=dict(showgrid=True, gridcolor="#f1f0ec"),
                     title_text="Decode time per block (µs)")
    return fig

def save(fig, name):
    html = os.path.join(OUT, f"{name}.html")
    fig.write_html(html, include_plotlyjs="cdn", full_html=True,
                   config={"displaylogo": False, "responsive": True,
                           "modeBarButtonsToRemove": ["select2d", "lasso2d"]},
                   default_width="100%", default_height=f"{fig.layout.height}px")
    fig.write_image(os.path.join(OUT, f"{name}.svg"), format="svg")
    if os.environ.get("CHARTS_PNG"):  # optional full-size PNGs for checking the layout
        fig.write_image(os.path.join(os.environ["CHARTS_PNG"], f"{name}.png"), format="png")
    print(f"wrote {html} and {name}.svg")


def main():
    save(soft_wer(), "wer_curves")
    save(rm_overview(), "rm_overview")
    save(gldpc_overview(), "gldpc_overview")
    save(eg_overview(), "eg_overview")
    save(soft_latency(), "latency_curves")
    save(soft_latency(stat="p999_us"), "latency_p999")
    save(realtime(), "realtime")
    save(hard("wer", "Hard decision: EgCyclic vs. equal-rate BCH, binary symmetric channel",
              "Word error rate vs. bit flip rate, single-block decoding. BCH: exact tail P(errors > t) of the "
              "two equal-rate BCH codes just below and above EgCyclic's rate.<br>Dashed grey: finite-length "
              "limit on the BSC for EgCyclic's (n, k). Dotted: WER 10⁻⁴.",
              "Word error rate", True), "eg_wer_curves")
    save(hard("us", "Decode time: EgCyclic vs. equal-rate BCH, one thread",
              "Mean µs per block on one Apple M3 Pro core, same flip rates as the WER chart. "
              "BCH: the Linux kernel's lib/bch.c (v6.12), shortened to whole data bytes.",
              "Decode time per block (µs)", False), "eg_latency")


if __name__ == "__main__":
    main()
