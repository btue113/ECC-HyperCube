# Contributing to ECC-HyperCube

Thanks for your interest in contributing!

## Scope and design principles

This crate is intentionally small, portable, and self-contained:

- **Zero external runtime dependencies** and **no `unsafe` code**.
- **Published hypercube techniques only** in the library (`src/`): Reed–Muller codes and majority-logic decoding (1954), the Green fast Hadamard transform (1966), Dumer's recursive and list decoding (1999–2006), automorphism-ensemble decoding, Euclidean-geometry codes (1966–2001), and Tanner/GLDPC codes. Patent-encumbered constructions (PAC, the 5G NR polar construction, and RM with a CRC on the parity shell) appear only as comparison baselines in `benches/polar_5g.rs`, never in `src/`; see the README's Prior art section.
- **Bit-exact compatibility** for the hard-decision majority-vote decoder (`CubeCode::decode`), verified against the 2013 C++ reference in `tests/reference.rs` and `tests/cli.rs`.

## Development workflow

```sh
# Run the full test suite (release mode is much faster for reference & roundtrip tests)
cargo test --release

# Build examples and benchmarks
cargo build --release --examples --benches

# Optional: build for the host CPU (gains vary by CPU; measure before relying on it)
RUSTFLAGS="-C target-cpu=native" cargo test --release

# Check lints before opening a PR
cargo clippy --lib --bins --tests
```

## Testing and benchmarking

Every number in the README and in [`docs/RESULTS.md`](docs/RESULTS.md) comes from a script in this repository and a CSV in `docs/wer/`. The exact commands are in the [Reproduce](docs/RESULTS.md#reproduce) section of the results page; this section explains the process and its rules.

### 1. Correctness: `cargo test --release`

Required for every change. It covers the 2013 C++ reference output (bit-exact), encode/decode round trips, guaranteed-correction checks, ML-certificate soundness, and pure-noise rejection for the soft decoders. CI (`.github/workflows/ci.yml`) runs it on every push to `main` and every pull request.

### 2. Error rates and speed: the measurement scripts

| What | Measure | Data |
| :--- | :--- | :--- |
| Soft decoding (RM, GLDPC, Ag3) vs. polar | `scripts/wer_curves.py measure` / `measure-latency` (runs `examples/wer.rs` and AFF3CT) | `docs/wer/wer.csv`, `latency.csv` |
| `EgCyclic` vs. BCH, hard decision | `scripts/eg_curves.py measure` / `measure-latency` / `linux-bch-latency` | `docs/wer/eg_wer.csv`, `eg_latency.csv` |
| `EgCyclic` on AFF3CT's own decoders | `scripts/aff3ct_eg.sh /path/to/aff3ct` (matrices from `scripts/eg_alist.py`) | `docs/wer/aff3ct_eg.csv` |
| `EgCyclic` at very low WER | `examples/eg_weight.rs`, then `scripts/eg_lowwer.py` | `docs/wer/eg_weight.csv` |
| Finite-length limit (normal approximation) | `scripts/normal_approx.py` | computed, not stored |
| Charts | `scripts/charts.py` | `docs/wer/*.svg` (README previews) and `*.html` (interactive) |

Rules that keep the numbers comparable:

- **WER:** random messages, BPSK/AWGN with Eb/N0 on the payload rate `k/n` (BSC for the hard-decision codes), about 100 word errors per point (200 for `EgCyclic`), 8 threads. Points with fewer errors are marked as rough.
- **Decode time:** decode call only. The latency charts (`latency.csv`, `eg_latency.csv`) use one thread (`WER_THREADS=1` for `examples/wer.rs`); the README's soft-decision head-to-head tables report µs per word per thread on 8 threads, as their captions say. Compare only numbers taken the same way. For AFF3CT, use the `--sim-stats` `decode_siho` average, never `threads · K / Mbps` (its aggregate throughput turned into µs per word), which counts the whole simulated frame and overstated `ASCL128` by 3–5×.
- **Warm-up before timing:** on Apple Silicon a fresh process can start on an efficiency core. `scripts/linux_bch/bench.c` spins for 0.3 s before timing; without that, its first point read twice as slow.
- **Same machine, same session** for any two numbers you compare, and say which CPU in the README (currently an Apple M3 Pro).
- **Prefer standard tools and reference implementations to custom baselines.** Polar codes come from AFF3CT; BCH timing comes from the Linux kernel's own `lib/bch.c`; AFF3CT's LDPC decoders run on our exact parity-check matrices as a cross-check. Where no standard tool exists (the low-WER extrapolation), use a published method and cite it (Xiao & Banihashemi, 2007).
- **Check claims against the data before writing them.** For example, run `scripts/eg_lowwer.py` and quote both crossover figures, not the more favourable one.
- **Update data, charts and text together:** re-run the measurement, commit the CSV, run `scripts/charts.py`, and update the README sentences that quote those numbers in the same commit.

### 3. External tools and licences

Nothing below is needed for `cargo test` or to use the crate. The repository itself stays MIT OR Apache-2.0.

| Tool | Used for | Licence | How it is used |
| :--- | :--- | :--- | :--- |
| [AFF3CT](https://github.com/aff3ct/aff3ct) v3.0.2 | Polar baselines; LDPC and BCH decoders on our codes | MIT | Built separately ([Reproduce](docs/RESULTS.md#reproduce)); path passed to the scripts |
| Linux kernel `lib/bch.c` (v6.12) | BCH decode-time baseline | **GPL-2.0-only** | `scripts/linux_bch/run.sh` downloads it into a temporary directory, builds it unmodified with the shims in `scripts/linux_bch/compat.h`, runs the benchmark and deletes it |
| Python 3 | All measurement scripts | PSF | Standard library only |
| `plotly`, `kaleido` | Charts only (`pip install plotly kaleido`; kaleido uses a local Chrome) | MIT | Optional |

GPL code must never be committed or vendored. Only our own harness (`scripts/linux_bch/bench.c`, `compat.h`, `run.sh`) lives in the repository; it calls `lib/bch.c` through its public API and is MIT OR Apache-2.0. If you benchmark against another GPL implementation, follow the same pattern: fetch at run time into a temporary directory, never into the tree, and delete it afterwards. Check `git status` before committing to make sure no downloaded source slipped in.

### 4. Publishing the charts

The README embeds the static `docs/wer/*.svg` previews and links each one to its interactive page at `https://btue113.github.io/ECC-HyperCube/wer/<chart>.html`. After regenerating the charts, copy the four `docs/wer/*.html` files to `wer/` on the `gh-pages` branch, or the interactive pages will lag behind the README.

## Good places to contribute

- **Performance:** `Subtree::Spc` (Wagner 1954 single-parity-check) fast-node.
- **Features:** `no_std` + `alloc` support; puncturing/shortening helpers; fading-channel evaluation in `examples/wer.rs`; Python bindings (`PyO3` / `maturin`); WebAssembly interactive demo.
- **Reproducibility & docs:** a script that rebuilds the README's head-to-head tables from the CSVs; tighter low-WER bounds for `EgCyclic` at `n = 4095` (more samples at 33–57 errors, or exact enumeration of the smallest failing patterns); an LDPC baseline (5G NR or Wi-Fi matrices in AFF3CT) for the soft-decision tables.

## License

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this repository shall be dual-licensed under the MIT and Apache-2.0 licenses, as stated in `README.md`, without any additional terms or conditions.
