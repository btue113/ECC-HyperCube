# ECC-HyperCube

[![CI](https://github.com/btue113/ECC-HyperCube/actions/workflows/ci.yml/badge.svg)](https://github.com/btue113/ECC-HyperCube/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/ecc-hypercube.svg)](https://crates.io/crates/ecc-hypercube)
[![docs.rs](https://docs.rs/ecc-hypercube/badge.svg)](https://docs.rs/ecc-hypercube)
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24456001.svg)](https://doi.org/10.5281/zenodo.24456001)

Error-correcting codes built on the Boolean hypercube, in dependency-free, `#![forbid(unsafe_code)]` Rust, using only published, unpatented techniques ([prior art](docs/RESULTS.md#prior-art)).

| Code | Use it for | Sizes | Strength |
| :--- | :--- | :--- | :--- |
| [`EgCyclic`](#egcyclic-where-bch-is-used-today) | Hard bits, or soft information at high rate | `n = 255, 1023, 4095`, rate 0.69–0.82 | Hard: lower error rate than equal-rate BCH, faster than the Linux kernel's BCH decoder. Soft: (1023, 781) 0.8 dB from the limit, detects its own failures |
| [`ReedMuller` ensemble](#rm-ensemble-short-messages) | Short messages, soft information | `n = 128–512` | Lower error rate than 5G polar codes of the same size |
| [`HypercubeGldpc`](#hypercubegldpc-medium-blocks-that-know-when-they-failed) | Medium blocks, soft information | `n = 256–2048`, rate 3/8–1/2 | Fast, and detects its own failures without a CRC |

```sh
cargo add ecc-hypercube
cargo add ecc-hypercube --no-default-features   # no_std + alloc, Rust 1.84+
```

All times below are software on one Apple M3 Pro core, against reference decoders run the same way (AFF3CT, the Linux kernel's `lib/bch.c`). Dedicated hardware is far faster: ASIC polar list decoders are about 100× faster than the software `SCL8` timed here. **[Full results →](docs/RESULTS.md)** · **[Where each code stands →](docs/ASSESSMENT.md)**

## `EgCyclic`: where BCH is used today

For receivers that only see bits: sensor and telemetry links, simple radios, storage controllers.

[![Word error rate and single-thread decode time vs. bit flip rate for EgCyclic and equal-rate BCH codes at n = 255, 1023 and 4095](docs/wer/eg_overview.svg)](https://btue113.github.io/ECC-HyperCube/wer/eg_overview.html)

- **Fewer failures:** 1.5–2× lower word error rate than equal-rate BCH at `n = 255`, 3.5–24× lower at `n = 1023` and `4095`.
- **Faster:** 1.2–2.6× faster than `lib/bch.c` on noisy blocks, with 64–256 bytes of tables and no heap allocation.
- **Knows when it failed** at `n ≥ 1023`: 1 undetected wrong word in 7,715 failures.
- **Trade-offs:** three fixed rates; at `n = 255` lower-rate BCH wins below WER `10⁻⁶`; the kernel decoder is faster on error-free blocks.
- **Soft input too:** `decode_soft` takes LLRs. At `(1023, 781)` it reaches WER `10⁻⁴` at 3.52 dB, 0.82 dB from the limit: 0.13 dB ahead of 5G polar `SCL8` + CRC-11 at the same rate, within 0.05 dB of `ASCL128`, and 0.15 dB ahead of 5G NR LDPC + CRC-16 at equal detection, with no undetected error and no pure-noise block accepted, no CRC and no noise estimate. 76 µs mean, 1.5 ms worst case on one core. At `n = 255` it cannot detect its own errors; use a CRC there ([soft-decision results](docs/RESULTS.md#soft-decision-results-egcyclic)).

[![Word error rate vs. Eb/N0 for soft-decision EgCyclic against 5G polar codes, 5G NR LDPC, and Chase-II BCH at n = 255, 1023 and 4095](docs/wer/eg_soft.svg)](https://btue113.github.io/ECC-HyperCube/wer/eg_soft.html)

```rust
use ecc_hypercube::EgCyclic;

let eg = EgCyclic::new(5)?;                 // (1023, 781)
let mut rx = eg.encode(&vec![true; eg.message_len()])?;
rx[41] ^= true;                             // a bit flip
let decision = eg.decode(&rx)?;             // or the zero-allocation decode_packed
assert!(decision.converged);

// From a soft demodulator: LLRs, positive favors bit 1; 50 iterations at most
let llrs: Vec<f32> = rx.iter().map(|&b| if b { 2.0 } else { -2.0 }).collect();
let soft = eg.decode_soft(&llrs, 50)?;      // or the zero-allocation decode_soft_into
assert!(soft.converged);
```

## RM ensemble: short messages

For control messages, telecommands and short packets of up to a few hundred bits, where every tenth of a dB counts.

[![Word error rate and single-thread decode time vs. Eb/N0 for the RM ensemble and 5G polar codes at n = 128 and 256](docs/wer/rm_overview.svg)](https://btue113.github.io/ECC-HyperCube/wer/rm_overview.html)

Two settings, two strengths:

- **Lower error rate (`32×8`):** 0.56–0.60 dB better than 5G polar `SCL8` + CRC-11 and 0.14–0.33 dB better than adaptive `ASCL128` at `(128, 64)` and `(256, 163)`, 0.51–0.58 dB from the finite-length limit.
- **Fast on average (`8×4`):** near WER `10⁻⁴`, 2.2 µs per word at `(128, 64)` and 9.3 µs at `(256, 163)`, 1.9–4.3× faster than `SCL8`. It still beats both polar decoders on error rate: `SCL8` by 0.58 and 0.41 dB, `ASCL128` by 0.12 and 0.18 dB.
- **Slower in the tail (`8×4`):** its p99.9 is 1.6–3.3× `SCL8`'s, which does the same work on every word.
- **Can prove its answer:** it certifies when no other codeword is closer to what was received.
- **Trade-offs:** no built-in error detection; `ASCL128` is faster on average; at `n = 512` decoding takes 0.14–0.24 ms on average and 1.2–2.2 ms at p99.9.
- **Tilts from feedback (0.8):** from `n = 256` up, each ensemble copy's tilt is picked from where earlier copies disagreed (`TiltSchedule::Adaptive`, the default). At WER `10⁻⁴` with `32×8` this gains 0.18 dB at `(512, 256)` and 0.32 dB at `(1024, 386)`, and ties 0.7's random tilts at `n = 256`; with small ensembles it makes several times fewer errors. `with_tilt_schedule(TiltSchedule::Random)` restores 0.7's tilts. [Details](docs/RESULTS.md#tilt-schedules-08).

```rust
use ecc_hypercube::ReedMuller;

let rm = ReedMuller::new(3, 7)?;            // (128, 64)
let codeword = rm.encode(&vec![true; rm.message_len()])?;
let llrs: Vec<f64> = codeword.iter().map(|&b| if b { 1.0 } else { -1.0 }).collect();
let decision = rm.decode_soft_ensemble_checked(&llrs, 4, 8)?; // list size 4, 8 copies
if decision.certified { /* provably the maximum-likelihood message */ }
```

## `HypercubeGldpc`: medium blocks that know when they failed

For 512–2048-bit blocks that need a bounded decode time and a reliable "this failed" signal without spending bits on a CRC: retransmission decisions, blind decoding, packet and storage links.

[![Word error rate and single-thread decode time vs. Eb/N0 for Hypercube GLDPC and 5G polar codes at n = 512, 1024 and 2048](docs/wer/gldpc_overview.svg)](https://btue113.github.io/ECC-HyperCube/wer/gldpc_overview.html)

- **Detects its own failures:** 0 undetected errors in 600,000 failures (5.9×10⁹ words at WER `10⁻⁴`, `< 1.5×10⁻⁵` per failure at 95% confidence — matching CRC-16 without the 16 bits; importance sampling at `(256, 97)` estimates `~6×10⁻⁶` per failure) and no pure noise accepted as a codeword ([details](docs/RESULTS.md#undetected-errors-gldpc)). Polar `SCL8` + CRC-11 accepts 0.3% of pure noise.
- **Fast:** near WER `10⁻⁴`, 2.7–6.1× faster than `SCL8` on average and 1.3–2.6× faster at p99.9.
- **Bounded:** at most 50 iterations, so the worst case is 0.14 / 0.28 / 0.56 ms at `n = 512 / 1024 / 2048`, 2.7–3.4× `SCL8`'s.
- **Trade-offs:** up to 0.27 dB behind `SCL8` + CRC-11 at `n = 512` and 0.12 dB at 1024 (slightly ahead at 2048); `ASCL128` is faster on average and 0.06–0.6 dB better, but has a millisecond worst case and a weak CRC check.

```rust
use ecc_hypercube::{GldpcRate, HypercubeGldpc};

let code = HypercubeGldpc::new(1024, GldpcRate::Rate1_2)?; // (1024, 513)
let codeword = code.encode(&vec![true; code.message_len()])?;
let llrs: Vec<f32> = codeword.iter().map(|&b| if b { 2.0 } else { -2.0 }).collect();
let decision = code.decode_soft(&llrs, 50)?;
if !decision.converged { /* the decoder detected its own failure */ }
```

## Real-time behaviour

Real-time receivers are sized for the slowest block, and a silent wrong answer costs more than a reported failure. Each decoder runs near its own WER `10⁻⁴`, one block at a time; the worst case is p99.9 on pure noise.

[![Decode time per block, mean, p99 and p99.9, near WER 10⁻⁴ and on pure noise, for the RM ensemble, Hypercube GLDPC and 5G polar SCL8 and ASCL128 with CRC-11](docs/wer/realtime.svg)](https://btue113.github.io/ECC-HyperCube/wer/realtime.html)

| Decoder | `n` | Mean | p99.9 | Worst case | Wrong answers passed as valid | Noise accepted |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| RM ensemble | 128 / 256 / 512 | 2.2 / 8.7 / 140 µs | 22 / 70 / 1,184 µs | 35 / 85 / 3,643 µs | 30 of 30 | 100% |
| `HypercubeGldpc` | 512 / 1024 / 2048 | 5.0 / 15 / 41 µs | 17 / 46 / 110 µs | 163 / 303 / 615 µs | 0 of 40 | 0% |
| Polar `SCL8` + CRC-11 | 128 / 256 / 512 / 1024 / 2048 | 9.7 / 18 / 31 / 58 / 113 µs | 17 / 26 / 46 / 83 / 166 µs | 19 / 35 / 53 / 100 / 201 µs | 1 of 55 | 0.3% |
| Polar `ASCL128` + CRC-11 | 128 / 256 / 512 / 1024 / 2048 | 1.4 / 2.3 / 3.9 / 7.4 / 14 µs | 27 / 39 / 70 / 66 / 125 µs | 0.54 / 1.0 / 1.9 / 3.4 / 7.5 ms | 17 of 47 | 6.5% |

`SCL8` has the shortest worst case, `ASCL128` the fastest average but the longest worst case and the weakest detection, and GLDPC is the only decoder here with no wrong answer accepted. The work each decoder does per block, and how the iteration cap, an outer CRC and the ML certificate change these numbers: [real-time results](docs/RESULTS.md#real-time-behaviour).

Also measured: [5G NR LDPC at the same `(n, k)`](docs/RESULTS.md#soft-decision-results-vs-5g-nr-ldpc) (at equal detection, with a real CRC-16 on LDPC, GLDPC is 0.05–0.40 dB better at `n ≤ 512`; at `n ≥ 1024` a tuned offset min-sum is 0.14–0.26 dB better and sum-product up to 0.37 dB), speed against distance from the finite-length limit, an ML lower bound for RM, GLDPC's error floor (all 324 failures in 1.2×10⁹ words detected), a wrong noise estimate (GLDPC needs one within about ±3 dB, or blind rescaling with `LlrScaleEstimator`, which removes the dependence; the RM ensemble doesn't care), 4–8-bit input and memory per decoder: [robustness, limits and footprint](docs/RESULTS.md#robustness-limits-and-footprint).

## Background

In 2013, while visualizing Hamming `(7, 4)` on a 3D cube, I generalized the picture to higher-dimensional hypercubes and wrote a C++ decoder ([bomot113/ECC-HyperCube](https://github.com/bomot113/ECC-HyperCube)), unaware that I had found my way back to Reed's 1954 majority-logic decoding of Reed–Muller codes. This crate is a rewrite; its `cubecode` tool reproduces the 2013 program's output exactly on 1,080 test jobs, including words far beyond the error bound, built and cross-checked with AI agents (Gemini and Claude). Seen from the hypercube, each idea becomes a picture: halving a cube is the polar butterfly, tilting checks into lines gives the Euclidean-geometry codes, and grouping bits into small cubes two ways gives GLDPC. The blog series [*Error correction on the hypercube*](https://tuebui.com/series/error-correction-on-the-hypercube/) walks through it:

- [Part 1: Hamming codes](https://tuebui.com/intuitive-information/error-correction-hypercube-part-1/)
- [Part 2: Reed–Muller codes and majority voting](https://tuebui.com/intuitive-information/error-correction-hypercube-part-2/)
- [Part 3: Fast decoding with one sweep, bit-packing, and a voting plan](https://tuebui.com/intuitive-information/error-correction-hypercube-part-3/)

Questions: [Discussions](https://github.com/btue113/ECC-HyperCube/discussions/categories/q-a) · bugs: [Issues](https://github.com/btue113/ECC-HyperCube/issues) · contributing: [CONTRIBUTING.md](CONTRIBUTING.md) · email bomot113@gmail.com.

AI agents reviewing or changing this repository: read [AGENTS.md](AGENTS.md) first. It lists the evidence to read, the checks to run before a verdict, and what has already been tried.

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

The original 2013 C++ code (GPL-2.0-or-later) stays under its own terms; this Rust rewrite is
a new implementation and contains no GPL code.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
