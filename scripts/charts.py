#!/usr/bin/env python3
"""README charts: Plotly figures from the measured CSVs in docs/wer/.

    pip install plotly kaleido      # kaleido renders the static SVGs (it uses a local Chrome)
    python3 scripts/charts.py       # writes docs/wer/<chart>.html and docs/wer/<chart>.svg
    ONLY=eg_soft,nr_ldpc python3 scripts/charts.py   # only the named charts (names as in main())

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
    eg_soft_wer.csv, eg_soft_polar.csv, eg_soft_nr_ldpc.csv, eg_soft_bch_chase.csv
                                soft EgCyclic vs. polar, 5G NR LDPC and Chase-II BCH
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
    "RM ensemble 32×8": ("#2a78d6", "solid", "circle"),
    "RM ensemble, fast (8×4; 16×4 at n = 512)": ("#158f64", "solid", "square"),
    "Hypercube GLDPC": ("#6250d6", "solid", "diamond"),
    "Polar SCL8 + CRC-11 (AFF3CT)": ("#c98a00", "dash", "triangle-up"),
    "Polar ASCL128 + CRC-11 (AFF3CT)": ("#a61e69", "dot", "triangle-down"),
    "5G NR LDPC, layered sum-product, 50 it. (AFF3CT)": ("#1b7f7a", "dash", "triangle-up"),
    "5G NR LDPC, layered min-sum ×0.75, 20 it. (AFF3CT)": ("#c98a00", "dash", "triangle-down"),
    "5G NR LDPC sum-product + CRC-16": ("#1b7f7a", "dot", "triangle-up-open"),
    "5G NR LDPC min-sum + CRC-16": ("#c98a00", "dot", "triangle-down-open"),
    "EgCyclic": ("#2a78d6", "solid", "circle"),
    "EgCyclic soft, 50 it. (no CRC)": ("#2a78d6", "solid", "circle"),
    "5G NR LDPC OMS 0.5 + CRC-16": ("#1b7f7a", "dashdot", "diamond"),
    "5G NR LDPC OMS 0.5 (no CRC)": ("#1b7f7a", "dot", "diamond-open"),
    "BCH, next rate below EgCyclic": ("#c98a00", "dash", "triangle-up"),
    "BCH, next rate above EgCyclic": ("#a61e69", "dot", "triangle-down"),
    "BCH Chase-II p=6 (lower rate)": ("#787570", "longdash", "x"),
}
SOFT_FAMILY = {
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
    is_open = symbol.endswith("-open")
    fig.add_trace(go.Scatter(
        x=xs, y=ys, mode="lines+markers", name=family, legendgroup=family, showlegend=family not in seen,
        line=dict(color=color, width=2.6, dash=dash),
        marker=dict(color=color, size=9, symbol=symbol,
                    line=dict(color=color if (symbol == "cross" or is_open) else "white",
                              width=1.8 if is_open else 1.2)),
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
                      "<br>Dashed grey: the finite-length limit for each panel's (n, k). Dotted: WER 10⁻⁴.")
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
            add_limit(fig, r, c, f"({n}, {k})", xs, [awgn_limit(n, k, x) for x in xs], seen, dash="longdash")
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
                         "setting is 1.9–4.3× faster than SCL8 on average but 1.6–3.3× slower at p99.9. "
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
    order = ["RM", "GLDPC", "Polar SCL8", "Polar ASCL128"]
    family = {"RM": "RM ensemble, fast (8×4; 16×4 at n = 512)", "GLDPC": "Hypercube GLDPC",
              "Polar SCL8": "Polar SCL8 + CRC-11 (AFF3CT)",
              "Polar ASCL128": "Polar ASCL128 + CRC-11 (AFF3CT)"}
    short = {"RM": None, "GLDPC": "GLDPC", "Polar SCL8": "SCL8", "Polar ASCL128": "ASCL128"}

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
                        "construction (GA at n = 2048), timed per decode_siho call.<br>Pure noise makes GLDPC "
                        "run all 50 iterations, the RM ensemble every copy, and ASCL128 its full L = 128 list.<br>"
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

def pareto():
    """Gap to the finite-length limit vs. decode time, every soft decoder at WER 1e-4 (pareto.csv)."""
    data = rows("pareto.csv")
    height = 700
    fig = make_subplots(rows=1, cols=2, shared_yaxes=True, horizontal_spacing=0.05,
                        subplot_titles=["Mean decode time", "p99.9 decode time (1 word in 1,000 is slower)"])
    fig.update_layout(
        width=1200, height=height, template="plotly_white", paper_bgcolor="white", plot_bgcolor="white",
        font=dict(family=FONT, size=14, color=INK), hovermode="closest",
        hoverlabel=dict(font=dict(family=FONT, size=13)),
        title=dict(text="<b>Error rate vs. speed at WER 10⁻⁴: distance from the finite-length limit and decode time</b>"
                        f"<br><span style='font-size:13px;color:{MUTED}'>Each point is one decoder at one block length "
                        "(labelled n), at the Eb/N0 where its WER is 10⁻⁴. Up: dB above the normal-approximation limit "
                        "for its (n, k).<br>Across: µs per word, timed one word at a time on one Apple M3 Pro core "
                        "(software). Lower left is better on both. Polar: AFF3CT, 5G construction + CRC-11.</span>",
                   x=0.01, xanchor="left", y=1, yanchor="top", pad=dict(t=16), font=dict(size=20)),
        margin=dict(l=80, r=24, t=190, b=70),
        legend=dict(orientation="h", x=0.0, xanchor="left", yref="container", y=1 - 112 / height,
                    yanchor="top", font=dict(size=13), entrywidth=0),
    )
    for a in fig.layout.annotations:
        a.update(x=a.x - 0.25 + 0.012, xanchor="left", font=dict(size=15, color=INK))
    seen = set()
    for col, key, name in ((1, "mean_us", "mean"), (2, "p999_us", "p99.9")):
        by_family = {}
        for d in data:
            by_family.setdefault(SOFT_FAMILY[d["series"]], []).append(d)
        for fam in FAMILIES:
            ds = sorted(by_family.get(fam, []), key=lambda d: int(d["n"]))
            if not ds:
                continue
            color, dash, symbol = FAMILIES[fam]
            fig.add_trace(go.Scatter(
                x=[float(d[key]) for d in ds], y=[float(d["gap_db"]) for d in ds], mode="lines+markers+text",
                name=fam, legendgroup=fam, showlegend=fam not in seen,
                text=[d["n"] for d in ds], textfont=dict(size=11, color=color),
                # below the marker: ASCL128's labels otherwise land on the RM ones
                textposition="bottom center" if fam.startswith("Polar ASCL") else "top center",
                line=dict(color=color, width=1.6, dash=dash), opacity=0.95,
                marker=dict(color=color, size=11, symbol=symbol,
                            line=dict(color="white" if symbol != "cross" else color, width=1.2)),
                customdata=[[d["series"], d["n"], d["k"], float(d["ebn0_1e4"]), float(d["limit_ebn0"])] for d in ds],
                hovertemplate=(f"<b>%{{customdata[0]}}</b> (%{{customdata[1]}}, %{{customdata[2]}})<br>"
                               f"{name} %{{x:,.1f}} µs per word<br>WER 10⁻⁴ at %{{customdata[3]:.2f}} dB, "
                               "limit %{customdata[4]:.2f} dB: %{y:.2f} dB above<extra></extra>"),
            ), row=1, col=col)
            seen.add(fam)
    fig.update_xaxes(type="log", exponentformat="none", gridcolor=GRID, linecolor=MUTED, color=MUTED, showline=True,
                     ticks="outside", tickcolor=MUTED, title_text="µs per word (1 thread)",
                     minor=dict(showgrid=True, gridcolor="#f1f0ec"))
    fig.update_yaxes(gridcolor=GRID, zeroline=False, linecolor=MUTED, color=MUTED, showline=True, range=[0.4, 1.3])
    fig.update_yaxes(title_text="dB above the finite-length limit at WER 10⁻⁴", col=1)
    return fig


def simple_figure(panels, title, subtitle, height=620):
    fig = make_subplots(rows=1, cols=len(panels), shared_yaxes=True, horizontal_spacing=0.04,
                        subplot_titles=panels)
    fig.update_layout(
        width=1200, height=height, template="plotly_white", paper_bgcolor="white", plot_bgcolor="white",
        font=dict(family=FONT, size=14, color=INK), hovermode="closest",
        hoverlabel=dict(font=dict(family=FONT, size=13)),
        title=dict(text=f"<b>{title}</b><br><span style='font-size:13px;color:{MUTED}'>{subtitle}</span>",
                   x=0.01, xanchor="left", y=1, yanchor="top", pad=dict(t=16), font=dict(size=20)),
        margin=dict(l=80, r=24, t=185, b=70),
        legend=dict(orientation="h", x=0.0, xanchor="left", yref="container", y=1 - 112 / height,
                    yanchor="top", font=dict(size=13), entrywidth=0),
    )
    for a in fig.layout.annotations:
        a.update(x=a.x - 0.5 / len(panels) + 0.012, xanchor="left", font=dict(size=15, color=INK))
    fig.update_xaxes(gridcolor=GRID, zeroline=False, linecolor=MUTED, ticks="outside", tickcolor=MUTED,
                     color=MUTED, showline=True, title_text="Eb/N0 (dB)")
    fig.update_yaxes(gridcolor=GRID, zeroline=False, linecolor=MUTED, color=MUTED, showline=True, type="log",
                     exponentformat="power", dtick=1, minor=dict(showgrid=True, gridcolor="#f1f0ec"))
    fig.update_yaxes(title_text="Word error rate", col=1)
    return fig


def mismatch():
    """WER when the receiver's noise estimate is off by delta dB (mismatch.csv)."""
    data = rows("mismatch.csv")
    # each blind-scale variant ("<code> + ...") right after its plain code
    codes = sorted(dict.fromkeys(d["decoder"] for d in data), key=lambda c: (not c.startswith("GLDPC"), c))
    fig = simple_figure(codes, "Sensitivity to a wrong noise estimate",
                        "Word error rate when the receiver's σ̂² is off by Δ dB, which scales every LLR by 10^(−Δ/10): "
                        "+3 dB halves them, −3 dB doubles them.<br>BPSK/AWGN, Eb/N0 of the true channel. The RM "
                        "ensemble ignores LLR scale; GLDPC's exact tanh-domain update does not,<br>unless the LLRs "
                        "are first rescaled blindly (middle: LlrScaleEstimator, tracked over recent blocks).")
    deltas = sorted({float(d["delta_db"]) for d in data})
    palette = {-6.0: "#b2182b", -3.0: "#ef8a62", 0.0: INK, 3.0: "#67a9cf", 6.0: "#2166ac"}
    for c, code in enumerate(codes, start=1):
        for dl in deltas:
            ds = sorted((d for d in data if d["decoder"] == code and float(d["delta_db"]) == dl and int(d["errors"]) > 0),
                        key=lambda d: float(d["ebn0"]))
            name = "Δ = 0 (exact σ²)" if dl == 0 else f"Δ = {dl:+g} dB ({'LLRs ×' + format(10 ** (-dl / 10), '.2g')})"
            fig.add_trace(go.Scatter(
                x=[float(d["ebn0"]) for d in ds], y=[float(d["wer"]) for d in ds], mode="lines+markers",
                name=name, legendgroup=name, showlegend=c == 1,
                line=dict(color=palette.get(dl, MUTED), width=3 if dl == 0 else 2, dash="solid" if dl <= 0 else "dash"),
                marker=dict(size=8, color=palette.get(dl, MUTED)),
                hovertemplate=f"<b>{code}</b>, {name}<br>%{{x:.2f}} dB: WER %{{y:.2e}}<extra></extra>",
            ), row=1, col=c)
        ref_line(fig, 1, c)
    fig.update_yaxes(range=[-6, 0])
    return fig


def ml_bound():
    """RM ensemble WER vs. its simulated ML lower bound and the finite-length limit (ml_bound.csv)."""
    # A lower bound resting on a handful of events says little; keep codes where it has 10+ per point.
    data = rows("ml_bound.csv")
    good = {d["n"] for d in data if int(d["ml_errors"]) >= 10}
    data = [d for d in data if d["n"] in good and (int(d["ml_errors"]) >= 10 or int(d["errors"]) < 10)]
    panels = list(dict.fromkeys(f"({d['n']}, {d['k']})" for d in data))
    fig = simple_figure(panels, "How close the RM ensemble is to maximum likelihood",
                        "Solid: the 32×8 ensemble's word error rate. Dotted: a simulated lower bound on the ML word "
                        "error rate (words where the decoded codeword fits the received word at least as well as the "
                        "sent one,<br>so ML would fail too). Dashed grey: the finite-length limit. Decoder → ML bound "
                        "is the decoder's loss; ML bound → limit is the code's.<br>At (512, 256) almost none of the decoder's errors are ML errors (3 of 292), so the bound is too loose to draw: the gap there is mostly the decoder's.")
    color = FAMILIES["RM ensemble 32×8"][0]
    seen = set()
    for c, panel in enumerate(panels, start=1):
        ds = sorted((d for d in data if f"({d['n']}, {d['k']})" == panel), key=lambda d: float(d["ebn0"]))
        n, k = int(ds[0]["n"]), int(ds[0]["k"])
        xs = [float(d["ebn0"]) for d in ds]
        for key, name, dash, sym in (("wer", "RM ensemble 32×8", "solid", "circle"),
                                     ("ml_lower_bound", "ML lower bound (genie)", "dot", "circle-open")):
            pts = [(x, float(d[key])) for x, d in zip(xs, ds) if float(d[key]) > 0]
            fig.add_trace(go.Scatter(
                x=[p[0] for p in pts], y=[p[1] for p in pts], mode="lines+markers", name=name, legendgroup=name,
                showlegend=name not in seen, line=dict(color=color, width=2.6, dash=dash),
                marker=dict(size=9, symbol=sym, color=color),
                customdata=[[int(d["errors"]), int(d["ml_errors"]), int(d["words"])] for x, d in zip(xs, ds) if float(d[key]) > 0],
                hovertemplate=(f"<b>{name}</b> {panel}<br>%{{x:.2f}} dB: %{{y:.2e}}<br>"
                               "%{customdata[1]} of %{customdata[0]} errors are ML errors, %{customdata[2]:,} words"
                               "<extra></extra>"),
            ), row=1, col=c)
            seen.add(name)
        lx = [x / 20 for x in range(int((min(xs) - 1.0) * 20), int(max(xs) * 20) + 1)]
        add_limit(fig, 1, c, panel, lx, [awgn_limit(n, k, x) for x in lx], seen)
        ref_line(fig, 1, c)
    fig.update_yaxes(range=[-6, 0])
    return fig


def floor_words(floor):
    return sum(int(d["words"]) for d in floor)


def gldpc_floor():
    """GLDPC WER down to the error floor region: wer.csv plus long runs at high Eb/N0 (gldpc_floor.csv)."""
    wer = [d for d in rows("wer.csv") if d["series"].startswith("GLDPC")]
    floor = rows("gldpc_floor.csv")
    fig = simple_figure(["n = 512, 1024, 2048, rate ½"], "Hypercube GLDPC at low error rates: looking for an error floor",
                        "Filled: measured word error rate. Open: no error in that many words, plotted at the 95% upper "
                        "bound 3 / words. Dashed grey: finite-length limits.<br>Long runs: up to 3×10⁸ words per point, "
                        f"{floor_words(floor) / 1e9:.2f}×10⁹ in all; {sum(int(d['undetected']) for d in floor)} "
                        "undetected errors (every failure ended unconverged).", height=700)
    colors = {512: "#2a78d6", 1024: "#6250d6", 2048: "#c23b6e"}
    seen = set()
    for n in (512, 1024, 2048):
        pts = [(float(d["ebn0"]), int(d["errors"]), int(d["words"]), 0) for d in wer if int(d["n"]) == n]
        pts += [(float(d["ebn0"]), int(d["errors"]), int(d["words"]), int(d["undetected"])) for d in floor
                if int(d["n"]) == n]
        pts.sort()
        hit = [(x, e / w, e, w, u) for x, e, w, u in pts if e > 0]
        miss = [(x, 3 / w, e, w, u) for x, e, w, u in pts if e == 0]
        for group, sym, show in ((hit, "circle", True), (miss, "circle-open", False)):
            fig.add_trace(go.Scatter(
                x=[p[0] for p in group], y=[p[1] for p in group], mode="lines+markers" if show else "markers",
                name=f"GLDPC n = {n}", legendgroup=str(n), showlegend=show,
                line=dict(color=colors[n], width=2.6), marker=dict(size=10, symbol=sym, color=colors[n]),
                customdata=[[p[2], p[3], p[4]] for p in group],
                hovertemplate=(f"<b>GLDPC n = {n}</b><br>%{{x:.2f}} dB: WER %{{y:.2e}}<br>%{{customdata[0]}} errors "
                               "(%{customdata[2]} undetected) in %{customdata[1]:,} words<extra></extra>"),
            ), row=1, col=1)
        k = n // 2 + 1
        lx = [x / 20 for x in range(10, 80)]
        add_limit(fig, 1, 1, f"({n}, {k})", lx, [awgn_limit(n, k, x) for x in lx], seen)
    fig.update_yaxes(range=[-9, 0])
    fig.update_xaxes(range=[0.5, 4.0])
    return fig


def nr_ldpc():
    """Hypercube GLDPC against 5G NR LDPC at the same (n, k): nr_ldpc.csv, with GLDPC from wer.csv
    (rate 1/2) and blind_scale.csv (rate 3/8, exact sigma rows)."""
    codes = [(256, 97), (512, 193), (1024, 385), (512, 257), (1024, 513), (2048, 1025)]
    ldpc = rows("nr_ldpc.csv")
    gldpc = [d for d in rows("wer.csv") if d["series"].startswith("GLDPC")]
    gldpc += [dict(d, series=d["decoder"]) for d in rows("blind_scale.csv") if "+" not in d["decoder"]]

    def fam(name):
        crc = "+ CRC" in name
        if name.startswith("5G NR LDPC spa"):
            return "5G NR LDPC sum-product + CRC-16" if crc else "5G NR LDPC, layered sum-product, 50 it. (AFF3CT)"
        return "5G NR LDPC min-sum + CRC-16" if crc else "5G NR LDPC, layered min-sum ×0.75, 20 it. (AFF3CT)"

    panels = [f"({n}, {k})" for n, k in codes]
    fig = base_figure(panels, 3, 1060, "Hypercube GLDPC vs. 5G NR LDPC at the same (n, k), BPSK/AWGN",
                      "Word error rate vs. Eb/N0 on the payload rate k/n, ~100 word errors per point. 5G NR LDPC: base "
                      "graph 2 rate-matched per TS 38.212<br>(2Z punctured, filler bits, circular-buffer selection), "
                      "decoded by AFF3CT v3.0.2's layered decoders. Dashed: the LDPC code carries the payload "
                      "alone (no CRC;<br>its syndrome check passes 0.2–22% of its errors as valid). Dotted: the payload "
                      "plus the CRC-16 5G attaches at these sizes, inside the same n. GLDPC carries no CRC<br>and "
                      "passed no error as valid. Dashed grey: the finite-length limit.")
    seen = set()
    for i, (n, k) in enumerate(codes):
        r, c = i // 3 + 1, i % 3 + 1
        pts = sorted((float(d["ebn0"]), int(d["errors"]), int(d["words"])) for d in gldpc
                     if int(d["n"]) == n and int(d["k"]) == k and int(d["errors"]) > 0)
        add_series(fig, r, c, "Hypercube GLDPC", f"GLDPC ({n}, {k})", [p[0] for p in pts], [p[1] / p[2] for p in pts],
                   [f"WER {e / w:.2e}  ({e:,} / {w:,} words)" for _, e, w in pts], seen, "Eb/N0 %{x:.2f} dB")
        for name in dict.fromkeys(d["decoder"] for d in ldpc if int(d["n"]) == n and int(d["k"]) == k):
            pts = sorted((float(d["ebn0"]), int(d["errors"]), int(d["words"]), int(d["undetected"])) for d in ldpc
                         if d["decoder"] == name and int(d["errors"]) > 0)
            add_series(fig, r, c, fam(name), name, [p[0] for p in pts], [p[1] / p[2] for p in pts],
                       [f"WER {e / w:.2e}  ({e:,} / {w:,} words, {u} passed as valid)" for _, e, w, u in pts], seen,
                       "Eb/N0 %{x:.2f} dB")
        xs = [0.5 + j * 0.025 for j in range(170)]
        add_limit(fig, r, c, f"({n}, {k})", xs, [awgn_limit(n, k, x) for x in xs], seen)
        ref_line(fig, r, c)
        lo = min(float(d["ebn0"]) for d in ldpc if int(d["n"]) == n and int(d["k"]) == k)
        fig.update_xaxes(range=[lo - 0.6, lo + 2.2], dtick=0.5, row=r, col=c)
    return fig


def eg_soft():
    """Soft-decision EgCyclic vs. equal-rate 5G Polar, 5G NR LDPC (BG1) and Chase-II BCH."""
    codes = [(255, 175), (1023, 781), (4095, 3367)]
    panels = [f"({n}, {k})" for n, k in codes]
    fig = base_figure(
        panels, 3, 700,
        "Soft decision: EgCyclic vs. 5G polar, 5G NR LDPC and Chase-II BCH, BPSK/AWGN",
        "Word error rate vs. Eb/N0 on the payload rate k/n, ~100 word errors per point (400k-word cap at n = 4095). "
        "Polar: AFF3CT + CRC-11 (n = 256, 1024).<br>5G NR LDPC: BG1 at (1023, 781), offset min-sum 0.5, 50 it. "
        "Dashed grey: finite-length limit for each (n, k). Dotted: WER 10⁻⁴.",
    )
    eg_data = rows("eg_soft_wer.csv")
    polar_data = rows("eg_soft_polar.csv")
    ldpc_data = rows("eg_soft_nr_ldpc.csv")
    bch_data = rows("eg_soft_bch_chase.csv")
    x_ranges = {255: [2.65, 4.15], 1023: [2.45, 4.15], 4095: [2.55, 4.15]}
    seen = set()
    for i, (n, k) in enumerate(codes):
        c = i + 1
        pts = sorted(
            (float(d["ebn0"]), int(d["errors"]), int(d["words"]), int(d["undetected"]))
            for d in eg_data
            if int(d["n"]) == n and int(d["max_iters"]) == 50 and int(d["errors"]) > 0
        )
        add_series(
            fig, 1, c, "EgCyclic soft, 50 it. (no CRC)", f"EgCyclic ({n}, {k})",
            [p[0] for p in pts], [p[1] / p[2] for p in pts],
            [f"WER {e / w:.2e}  ({e:,} / {w:,} words, {u} undetected)" for _, e, w, u in pts],
            seen, "Eb/N0 %{x:.2f} dB",
        )
        if n in (255, 1023):
            for s in ("Polar SCL8 + CRC-11", "Polar ASCL128 + CRC-11"):
                pts = sorted(
                    (float(d["ebn0"]), int(d["errors"]), int(d["words"]))
                    for d in polar_data
                    if int(d["k"]) == k and d["series"] == s and int(d["errors"]) > 0
                )
                add_series(
                    fig, 1, c, SOFT_FAMILY[s], f"{s} ({n + 1}, {k})",
                    [p[0] for p in pts], [p[1] / p[2] for p in pts],
                    [f"WER {e / w:.2e}  ({e:,} / {w:,} words)" for _, e, w in pts],
                    seen, "Eb/N0 %{x:.2f} dB",
                )
        if n == 1023:
            for crc, fam in ((16, "5G NR LDPC OMS 0.5 + CRC-16"), (0, "5G NR LDPC OMS 0.5 (no CRC)")):
                pts = sorted(
                    (float(d["ebn0"]), int(d["errors"]), int(d["words"]), int(d["undetected"]))
                    for d in ldpc_data
                    if d["decoder"] == "oms:0.5:50" and int(d["crc"]) == crc and int(d["errors"]) > 0
                )
                add_series(
                    fig, 1, c, fam, fam,
                    [p[0] for p in pts], [p[1] / p[2] for p in pts],
                    [f"WER {e / w:.2e}  ({e:,} / {w:,} words, {u} undetected)" for _, e, w, u in pts],
                    seen, "Eb/N0 %{x:.2f} dB",
                )
        if n in (255, 1023):
            bch_code = "(255,171,t=11)" if n == 255 else "(1023,778,t=25)"
            pts = sorted(
                (float(d["ebn0"]), int(d["errors"]), int(d["blocks"]), int(d["undetected"]))
                for d in bch_data
                if d["code"] == bch_code and d["decoder"] == "BCH-Chase(p=6)"
                and float(d["ebn0"]) >= 3.0 and int(d["errors"]) > 0
            )
            add_series(
                fig, 1, c, "BCH Chase-II p=6 (lower rate)", f"BCH {bch_code} Chase-II p=6",
                [p[0] for p in pts], [p[1] / p[2] for p in pts],
                [f"WER {e / w:.2e}  ({e:,} / {w:,} blocks, {u} undetected)" for _, e, w, u in pts],
                seen, "Eb/N0 %{x:.2f} dB",
            )
        xs = [2.2 + j * 0.025 for j in range(90)]
        add_limit(fig, 1, c, f"({n}, {k})", xs, [awgn_limit(n, k, x) for x in xs], seen)
        ref_line(fig, 1, c)
        fig.update_xaxes(range=x_ranges[n], dtick=0.5, title_text="Eb/N0 (dB)", row=1, col=c)
    fig.update_yaxes(range=[-5.5, 0], dtick=1)
    fig.update_yaxes(title_text="Word error rate", col=1)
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
    only = {s.strip() for s in os.environ.get("ONLY", "").split(",") if s.strip()}
    charts = [
        ("wer_curves", soft_wer),
        ("rm_overview", rm_overview),
        ("gldpc_overview", gldpc_overview),
        ("eg_overview", eg_overview),
        ("latency_curves", soft_latency),
        ("latency_p999", lambda: soft_latency(stat="p999_us")),
        ("realtime", realtime),
        ("pareto", pareto),
        ("mismatch", mismatch),
        ("ml_bound", ml_bound),
        ("gldpc_floor", gldpc_floor),
        ("nr_ldpc", nr_ldpc),
        ("eg_soft", eg_soft),
        ("eg_wer_curves", lambda: hard(
            "wer", "Hard decision: EgCyclic vs. equal-rate BCH, binary symmetric channel",
            "Word error rate vs. bit flip rate, single-block decoding. BCH: exact tail P(errors > t) of the "
            "two equal-rate BCH codes just below and above EgCyclic's rate.<br>Dashed grey: finite-length "
            "limit on the BSC for EgCyclic's (n, k). Dotted: WER 10⁻⁴.",
            "Word error rate", True)),
        ("eg_latency", lambda: hard(
            "us", "Decode time: EgCyclic vs. equal-rate BCH, one thread",
            "Mean µs per block on one Apple M3 Pro core, same flip rates as the WER chart. "
            "BCH: the Linux kernel's lib/bch.c (v6.12), shortened to whole data bytes.",
            "Decode time per block (µs)", False)),
    ]
    for name, build in charts:
        if not only or name in only:
            save(build(), name)


if __name__ == "__main__":
    main()
