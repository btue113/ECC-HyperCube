# ECC-HyperCube

[![CI](https://github.com/btue113/ECC-HyperCube/actions/workflows/ci.yml/badge.svg)](https://github.com/btue113/ECC-HyperCube/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/ecc-hypercube.svg)](https://crates.io/crates/ecc-hypercube)
[![docs.rs](https://docs.rs/ecc-hypercube/badge.svg)](https://docs.rs/ecc-hypercube)
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24456001.svg)](https://doi.org/10.5281/zenodo.24456001)

Error-correcting codes built on one shape, the Boolean hypercube, in dependency-free, `#![forbid(unsafe_code)]` Rust. Three codes cover three jobs:

| Code | Use it for | Sizes | In one line |
| :--- | :--- | :--- | :--- |
| [`EgCyclic`](#egcyclic-hard-decision-codes-where-bch-is-used-today) | Bits only, no soft information | `n = 255, 1023, 4095`, rate 0.69–0.82 | Lower error rate than equal-rate BCH, and faster than the Linux kernel's BCH decoder |
| [`ReedMuller` ensemble](#rm-ensemble-short-messages) | Short messages with soft information | `n = 128–512` | Lower error rate than 5G polar codes of the same size |
| [`HypercubeGldpc`](#hypercubegldpc-medium-blocks-that-know-when-they-failed) | Medium blocks with soft information | `n = 256–2048`, rate 3/8–1/2 | Fast, predictable, and detects its own failures without a CRC |

```sh
cargo add ecc-hypercube
# no_std (needs alloc), e.g. for microcontrollers:
cargo add ecc-hypercube --no-default-features
```

Without the default `std` feature the library is `no_std` + `alloc` (Rust 1.84+), and CI builds it for a bare-metal Arm Cortex-M target. The decoders are the same; only `CubeCode`/`ReedMuller` lose their thread-safe shared tables, so they are not `Sync` (give each thread or interrupt handler its own, or use your own lock; `HypercubeGldpc`, `Ag3LineCode` and `EgCyclic` stay `Sync`), and the `cubecode` tool needs `std`. Speeds on microcontrollers have not been measured: the RM ensemble takes `f64` input, which chips with a single-precision FPU (Cortex-M4F/M33) run in software.

**[Full results →](docs/RESULTS.md)** every table, latency chart, comparison against standard tools (AFF3CT, the Linux kernel's `lib/bch.c`), low error-rate analysis, and how to reproduce each number. The library uses only published, unpatented techniques ([prior art](docs/RESULTS.md#prior-art)).

> **All speeds in this README are software on one CPU core** (Apple M3 Pro), for `ecc-hypercube` and for the reference decoders alike (AFF3CT, the Linux kernel's `lib/bch.c`). They compare software with software. Dedicated hardware is far faster: published ASIC polar list decoders (`L = 8`) decode a 1024-bit block in roughly 0.15–0.5 µs, about 100× faster than the software `SCL8` timed here, and `ecc-hypercube` has no hardware implementation yet. Error rates do not depend on the platform.

## `EgCyclic`: hard-decision codes where BCH is used today

**Where it fits:** receivers that only see bits, with no confidence values: low-power sensor and telemetry links, simple radios, and storage or memory controllers that run a BCH decoder at rates around 0.7–0.8.

[![Word error rate and single-thread decode time vs. bit flip rate for EgCyclic and equal-rate BCH codes at n = 255, 1023 and 4095](docs/wer/eg_overview.svg)](https://btue113.github.io/ECC-HyperCube/wer/eg_overview.html)

- **Fewer failures:** 1.5–2× lower word error rate than equal-rate BCH at `n = 255`, and 3.5–24× lower at `n = 1023` and `4095`.
- **Faster:** 1.2–2.6× faster than the Linux kernel's `lib/bch.c` on noisy blocks (bottom row), using 64–256 bytes of tables and no heap allocation. At `n = 4095` above 1.25% flips (WER above `10⁻²`) the kernel decoder is faster.
- **Knows when it failed** at `n ≥ 1023`: 1 undetected wrong word out of 7,715 failures.
- **Trade-offs:** three fixed rates (68.6%, 76.3%, 82.2%). At `n = 255` a lower-rate BCH code wins below a word error rate of about `10⁻⁶`, and the kernel decoder is faster on error-free blocks.

```rust
use ecc_hypercube::EgCyclic;

let eg = EgCyclic::new(5)?;                 // (1023, 781), 76.3% rate
let mut rx = eg.encode(&vec![true; eg.message_len()])?;
rx[41] ^= true;                             // a bit flip
let decision = eg.decode(&rx)?;             // or the zero-allocation decode_packed
assert!(decision.converged);
```

## RM ensemble: short messages

**Where it fits:** short control and signalling messages of up to a few hundred bits, the job polar codes do on 5G control channels, as well as telecommands and short IoT or low-latency packets, where every tenth of a dB counts.

[![Word error rate and single-thread decode time vs. Eb/N0 for the RM ensemble and 5G polar codes at n = 128 and 256](docs/wer/rm_overview.svg)](https://btue113.github.io/ECC-HyperCube/wer/rm_overview.html)

- **Lower error rate:** 0.49–0.61 dB better than 5G polar codes with list decoding (`SCL8` + CRC-11), and 0.12–0.29 dB better than adaptive list decoding (`ASCL128`), at `n ≤ 256`; 0.45–0.59 dB from the theoretical limit.
- **Fast on average, slower in the tail:** near WER `10⁻⁴` the `8×4` ensemble averages 2.1 µs per word at `(128, 64)` and 6.6 µs at `(256, 163)` on one thread, 4.3× and 2.6× faster than `SCL8` (middle row). Its slowest words take longer, though: its p99.9 (1 word in 1,000 is slower) is 1.3× and 2.2× `SCL8`'s, which does the same work on every word (bottom row).
- **Can prove its answer:** it certifies when no other codeword is closer to what was received.
- **Trade-offs:** adaptive `ASCL128` decodes faster on average near WER `10⁻⁴` (1.6–3× faster than the `8×4` setting, 2–7× faster than `32×8`), though at higher error rates its p99.9 jumps to 0.4–0.9 ms; no built-in error detection; and at `n ≥ 512` decoding takes about 0.1 ms on average and over 1 ms at p99.9.

```rust
use ecc_hypercube::ReedMuller;

let rm = ReedMuller::new(3, 7)?;            // (128, 64)
let codeword = rm.encode(&vec![true; rm.message_len()])?;
let llrs: Vec<f64> = codeword.iter().map(|&b| if b { 1.0 } else { -1.0 }).collect();
let decision = rm.decode_soft_ensemble_checked(&llrs, 4, 8)?; // the 8×4 setting: list size 4, 8 copies
if decision.certified { /* provably the maximum-likelihood message */ }
```

## `HypercubeGldpc`: medium blocks that know when they failed

**Where it fits:** blocks of 512–2048 bits where the receiver needs a predictable decode time and a reliable "this failed" signal without spending bits on a CRC: blind decoding of control messages, retransmission (ARQ/HARQ) decisions, and packet or storage links.

[![Word error rate and single-thread decode time vs. Eb/N0 for Hypercube GLDPC and 5G polar codes at n = 512, 1024 and 2048](docs/wer/gldpc_overview.svg)](https://btue113.github.io/ECC-HyperCube/wer/gldpc_overview.html)

- **Detects its own failures:** no undetected errors in about 30 million decoded words, and no false accepts in millions of noise-only trials, with no CRC. A list decoder with an 11-bit CRC, by comparison, accepts roughly 8 × 2⁻¹¹ ≈ 0.4% of noise-only inputs (an estimate: each of its 8 candidates passes the CRC by chance with probability 2⁻¹¹).
- **Fast, with a bounded tail:** near WER `10⁻⁴`, 2.7–6.1× faster than `SCL8` on average (middle row) and 1.3–2.6× faster at p99.9 (bottom row). A word that fails runs all 50 iterations, so once WER rises above about `10⁻³` the p99.9 is that full budget: 0.14, 0.27 and 0.54 ms at `n = 512`, 1024 and 2048, 2.7–4× `SCL8`'s. The budget is also the worst case.
- **Close on error rate:** within 0.27 dB of `SCL8` + CRC-11 at `n = 512`, within 0.12 dB at `n = 1024`, and slightly ahead of it at `n = 2048`.
- **Trade-offs:** adaptive `ASCL128` is 1.3–2.9× faster on average near WER `10⁻⁴` and 0.06–0.6 dB better, but its p99.9 is higher and its worst case is milliseconds ([Real-time behaviour](#real-time-behaviour)); GLDPC sits 1.1–1.4 dB from the theoretical limit.

```rust
use ecc_hypercube::{GldpcRate, HypercubeGldpc};

let code = HypercubeGldpc::new(1024, GldpcRate::Rate1_2)?; // (1024, 513)
let codeword = code.encode(&vec![true; code.message_len()])?;
let llrs: Vec<f32> = codeword.iter().map(|&b| if b { 2.0 } else { -2.0 }).collect();
let decision = code.decode_soft(&llrs, 50)?;
if !decision.converged { /* the decoder detected its own failure */ }
```

The [results page](docs/RESULTS.md) also covers `Ag3LineCode`, a single `(512, 223)` code on the `8 × 8 × 8` cube that sits between the RM ensemble and GLDPC in error rate and speed.

## Real-time behaviour

Hardware and real-time receivers are sized for the slowest block, not the average one, and a decoder that returns a wrong answer silently costs more than one that says it failed. So every decoder, including AFF3CT's 5G polar decoders, is also measured on tail latency, worst case and error detection, one block at a time on one thread, each near its own WER `10⁻⁴`.

[![Decode time per block, mean, p99 and p99.9, near WER 10⁻⁴ and on pure noise, for the RM ensemble, Hypercube GLDPC, Ag3 and 5G polar SCL8 and ASCL128 with CRC-11](docs/wer/realtime.svg)](https://btue113.github.io/ECC-HyperCube/wer/realtime.html)

| Decoder | `n` | Mean near `10⁻⁴` | p99.9 near `10⁻⁴` | Worst case (pure noise, p99.9) | Wrong answers that passed as valid | Pure noise accepted as valid | Work per block |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| RM ensemble `8×4` (`16×4` at 512) | 128 / 256 / 512 | 2.2 / 6.6 / 98 µs | 18 / 56 / 1,578 µs | 36 / 67 / 2,293 µs | all (30 of 30) | always | Data-dependent: list sorting, early stops |
| `HypercubeGldpc`, rate 1/2 | 512 / 1024 / 2048 | 4.6 / 14 / 39 µs | 15 / 42 / 101 µs | 139 / 280 / 560 µs | 0 of 40 (0 in about 30M words in [RESULTS](docs/RESULTS.md)) | 0 of 10,000 | Fixed per iteration, at most 50 |
| `Ag3LineCode` | 512 | 22 µs | 59 µs | 309 µs | 0 of 4 (1.3–3% in longer runs) | 0 of 5,000 | Fixed per iteration, at most 50 |
| Polar `SCL8` + CRC-11 | 128 / 256 / 512 / 1024 / 2048 | 9.5 / 18 / 31 / 54 / 104 µs | 13 / 27 / 40 / 69 / 128 µs | 17 / 32 / 52 / 93 / 166 µs | 1 of 55 | 36 of 12,000 (0.3%) | Fixed: always 8 paths |
| Polar `ASCL128` + CRC-11 | 128 / 256 / 512 / 1024 / 2048 | 1.4 / 2.2 / 3.7 / 6.9 / 13 µs | 25 / 39 / 65 / 61 / 108 µs | 0.54 / 1.0 / 1.8 / 3.3 / 6.7 ms | 17 of 47 (36%) | 777 of 12,000 (6.5%) | Data-dependent: 1 path, doubled up to 128 until the CRC passes |

**These are software times, not hardware times.** Every decoder here, polar included, runs as software on one CPU core. Hardware polar list decoders are about two orders of magnitude faster than the software `SCL8` above (published ASICs: roughly 0.15–0.5 µs per 1024-bit block at `L = 8`), and no hardware version of the `ecc-hypercube` decoders exists. Read the times as a comparison of algorithms in software and of how each one's worst case scales; the detection and noise-acceptance columns hold on any platform.

- **Fastest on average: `ASCL128`,** at every size. But its worst case is a full 128-path decode, 0.5–6.7 ms and growing with `n`, and checking up to 255 candidates against an 11-bit CRC wears the CRC out: about a third of its wrong answers passed as valid, and it accepted 6.5% of pure-noise blocks.
- **Shortest worst case: `SCL8`,** at every size. It always does the same work, so its worst case is within 1.8× of its mean, which is why hardware decoders use a fixed list. Its CRC is used 8 times per block, so it still accepts 0.3% of pure noise.
- **`HypercubeGldpc`:** 2.7–6.7× faster than `SCL8` on average at about the same error rate (within 0.15 dB), with a worst case 2.7–3.4× `SCL8`'s and the only clean detection record here: no wrong answer and no noise block passed as valid, with no CRC.
- **RM ensemble at `n ≤ 256`:** the best error rate measured, a worst case between `SCL8`'s and `ASCL128`'s (36 and 67 µs), and no detection. At `n = 512` its worst case is about 2.3 ms.
- **The iteration cap is a dial:** capping GLDPC or Ag3 at 20 iterations instead of 50 cuts the worst case about 2.5× (about 105 µs at `n = 1024`) and roughly doubles the word error rate at a fixed Eb/N0 (`(1024, 513)` at 2.5 dB: `1.1×10⁻⁴` instead of `5.5×10⁻⁵`). Pass it as `max_iters`.
- **An outer CRC gives the RM ensemble detection, at the price of its rate:** with the CRC inside the message and checked on the output, every error was caught with CRC-8 or longer, but reaching WER `10⁻⁴` took 0.58 dB more at `(128, 64)` (CRC-8), 0.23 dB more at `(256, 163)` (CRC-8) and about 0.21 dB more at `(512, 256)` (CRC-11), which is close to the CRC's rate loss and about the size of the ensemble's lead over `ASCL128`.
- **The ML certificate as a failure flag:** treating "not certified" as "maybe wrong" catches 81% of errors at `(128, 64)` with 5% false alarms, but flags 36% of correct blocks at `(256, 163)` and every block at `(512, 256)`.

Times are the smallest of 6 repeats over the same blocks, on a desktop in normal use; they move by about 15% between runs. The chart and table use p99.9 rather than the maximum, which mostly measures operating-system preemption and grows with the number of samples (maxima are in [`realtime.csv`](docs/wer/realtime.csv)). Error counts near `10⁻⁴` are small (3–20 per point), so the detection columns are indicative. Polar: AFF3CT v3.0.2's fast `SCL` and fully adaptive `ASCL` decoders, 5G construction (Gaussian approximation at `n = 2048`), timed per `decode_siho` call. Reproduce with `REALTIME_REPEATS=6 cargo run --release --example realtime > docs/wer/realtime.csv`, then build [`scripts/aff3ct_realtime`](scripts/aff3ct_realtime/build.sh) and append its rows (`aff3ct_realtime 6 >> docs/wer/realtime.csv`, run from the AFF3CT checkout), then `python3 scripts/charts.py`. The iteration-cap, CRC and certificate figures are one-off runs (December 2026) not yet in a script.

## Why a hypercube?

Starting from the hypercube instead of finite fields or generator matrices turns each idea into a picture: halving a cube is the polar butterfly, tilting checks into lines gives the Euclidean-geometry codes, and grouping bits into small cubes two ways gives GLDPC. The [blog series](#history) walks through it, and the [results page](docs/RESULTS.md#learn-coding-theory-on-one-shape) maps every stage to its source file.

## History

In 2013, while writing a blog post visualizing Hamming `(7, 4)` on a 3D cube, I generalized the picture to higher-dimensional hypercubes and wrote a C++ decoder that voted over parallel subcubes level by level ([github.com/bomot113/ECC-HyperCube](https://github.com/bomot113/ECC-HyperCube), August 29 – October 1, 2013)—unaware at the time that I had independently found my way back to Irving Reed's 1954 majority-logic decoding of Reed–Muller codes. That repository is kept as it was (GPL-2.0-or-later, no longer maintained); this one is tested bit-for-bit against it.

The story is told in the blog series [*Error correction on the hypercube*](https://tuebui.com/series/error-correction-on-the-hypercube/):
- [Part 1: Hamming codes](https://tuebui.com/intuitive-information/error-correction-hypercube-part-1/)
- [Part 2: Reed–Muller codes and majority voting](https://tuebui.com/intuitive-information/error-correction-hypercube-part-2/)
- [Part 3: Fast decoding with one sweep, bit-packing, and a voting plan](https://tuebui.com/intuitive-information/error-correction-hypercube-part-3/)

It rewrites the original series *Hamming codes on the hypercube* ([part 1, 2013](https://tuebui.com/intuitive-information/hamming-hypercube/), [part 2](https://tuebui.com/intuitive-information/hamming-hypercube-part-2/)). Built, benchmarked and cross-checked with AI agents (Gemini and Claude).

## Questions

Ask in [Discussions → Q&A](https://github.com/btue113/ECC-HyperCube/discussions/categories/q-a),
report bugs in [Issues](https://github.com/btue113/ECC-HyperCube/issues), or email bomot113@gmail.com.

## Citation

If you use `ecc-hypercube` in research or a write-up, you can cite it as:

```bibtex
@software{bui_ecc_hypercube,
  author  = {Bui, Tue},
  title   = {{ECC-HyperCube}: Reed--Muller and Hypercube GLDPC error-correcting codes in safe Rust},
  url     = {https://github.com/btue113/ECC-HyperCube},
  doi     = {10.5281/zenodo.24456001},
  year    = {2026}
}
```

## License

Copyright (c) 2013-2026 Tue Bui.

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

The original 2013 C++ implementation at `github.com/bomot113/ECC-HyperCube` was released under
GPL-2.0-or-later, and that code remains under those terms. This Rust rewrite is a new
implementation by the same author and is licensed only as above; nothing in this repository is
GPL-licensed.

### Contribution

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines on building, testing, and submitting pull requests.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
