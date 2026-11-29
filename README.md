# ECC-HyperCube

[![CI](https://github.com/btue113/ECC-HyperCube/actions/workflows/ci.yml/badge.svg)](https://github.com/btue113/ECC-HyperCube/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/ecc-hypercube.svg)](https://crates.io/crates/ecc-hypercube)
[![docs.rs](https://docs.rs/ecc-hypercube/badge.svg)](https://docs.rs/ecc-hypercube)
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24456001.svg)](https://doi.org/10.5281/zenodo.24456001)

Reed–Muller, cyclic Euclidean Geometry (`EG(2, 2^s)`), 3D affine-line (`Ag3`), and Hypercube GLDPC error-correcting codes on the Boolean hypercube, in dependency-free Rust:
from a 2013 majority-vote decoder to hard-decision codes that beat equal-rate BCH and soft decoders that keep pace with 5G-construction polar codes —
built, benchmarked, and cross-checked with AI agents (Gemini and Claude).

## Why it matters

Most open-source ECC libraries sit at two extremes: small hard-decision crates (Reed–Solomon, Hamming, CRC) or heavy C++/Python research frameworks (AFF3CT, Sionna). `ecc-hypercube` sits in between — a **zero-dependency, `#![forbid(unsafe_code)]` Rust crate** for short- and medium-block hard- and soft-decision decoding, built on published hypercube techniques (patent-encumbered polar constructions such as PAC and the 5G NR construction appear only in a research benchmark, not the library; see [Prior art](#prior-art)).

- **Three soft decoders (`n = 128..2048`):** RM automorphism ensemble (`ReedMuller`) for best WER at `n ≤ 512`; `Ag3LineCode`, a single `(512, 223)` code on the `8 × 8 × 8` cube that sits 0.90 dB from the finite-length limit at 22.5 µs per word; and Hypercube **GLDPC** (*Generalized Low-Density Parity-Check*, replacing single parity checks with extended-Hamming hypercube checks; `HypercubeGldpc`) for fast decoding + built-in error detection at `n ≥ 512`.
- **Single-block hard-decision `EgCyclic` (`n = 15..4095`):** Cyclic Euclidean Geometry `EG(2, 2^s)` codes using only 16–256 bytes of shift offsets and zero heap allocations per `decode_packed` — lower WER than equal-rate BCH (1.5–2× at `n = 255`, 3.5–24× at `n = 1023` and `4095`) and 1.2–2.6× faster than the Linux kernel's `lib/bch.c` on noisy blocks, with built-in failure detection at `n ≥ 1023`.
- **Provable ML certificates (RM):** `decode_soft_ensemble_checked` proves when no codeword is closer to the received word, letting the ensemble stop early.
- **Built-in error detection (GLDPC, EG, Ag3):** GLDPC has 0 undetected errors across ~30M decoded words and 0 false alarms in 4M noise-only trials (`< 1.5e-6` measured; `10⁸`-trial blind-decoding test pending), measured with its earlier XorShift interleaver; with the current field-inversion interleaver it again accepted 0 of 1.7M noise words at `n = 512–2048`. `Ag3LineCode` accepted 0 of 1M noise words thanks to a correlation accept test, but 1.3% of its failures are undetected. `EgCyclic` returned 1 undetected wrong codeword out of 7,715 uncorrectable blocks at `n = 1023` and `4095`; the other 7,714 were flagged `converged = false`.
- **Geometry over heavy algebra:** parity checks are subcubes (or tilted affine lines), the 2013 voter polls parallel subcubes, and the ensemble relabels the cube's corners (see the [blog series](#history)).

### Learn coding theory on one shape

This project started in 2013 when visualizing Hamming `(7, 4)` on a 3D cube and generalizing it to higher dimensions independently led back to Reed–Muller codes (1954). Starting from the **hypercube** instead of finite fields or generator matrices is what made every later step click: halving a cube *is* the Plotkin/Polar butterfly, tilting checks into affine lines *is* cyclic `EG(2, 2^s)`, tilting a cube *is* an affine automorphism (`GA(m, 2)`), the smallest subcube *is* the minimum distance behind the ML proof, and grouping `n` bits into small 4- and 5-cubes two different ways *is* Hypercube GLDPC.

Every stage stays in the crate (including the bit-for-bit 2013 decoder) so you can trace 70 years of coding theory on **one geometric object**:

| Stage | Idea on the hypercube | Where to read it |
| :--- | :--- | :--- |
| **1. Encoding & parity (1954)** | Bits sit on cube corners; every parity check is a subcube whose corners XOR to 0 (one 12-line `superset_xor` butterfly) | [`src/hypercube.rs`](src/hypercube.rs), [`src/cube_code.rs`](src/cube_code.rs) |
| **2. Hard voting (1954 / 2013)** | Majority vote across parallel subcubes, kept bit-for-bit identical to the original 2013 C++ decoder | `CubeCode::decode` |
| **3. Cyclic affine lines (1966 / 2001)** | Tilt checks into affine lines on `GF(2^s)^2` (`EG(2, 2^s)`): equal votes per corner, one cyclic orbit (64–256 B), single-block bit-slicing + peeling | [`src/eg_cyclic.rs`](src/eg_cyclic.rs) |
| **4. Soft list decoding (2006)** | Run the same cube-halving butterfly on soft confidences (LLRs), with an `RM(1, d)` FWHT base case | [`src/list_decoder.rs`](src/list_decoder.rs) |
| **5. Ensemble + ML proof (1991 / 2021)** | Tilt and relabel the cube's corners (`GA(m, 2)`) to decode from multiple angles; the smallest subcube (`d_min`) certifies ML | `ReedMuller::decode_soft_ensemble_checked` |
| **6. Hypercube GLDPC (1976 / 1981)** | Scale to `n = 256–2048` by grouping the bits into small 4- and 5-cubes two different ways (the second through a fixed field-inversion interleaver over `GF(16)` / `GF(32)`) and passing FWHT APPs between the two | [`src/gldpc.rs`](src/gldpc.rs) |
| **7. 3D affine lines (2001)** | On the `8 × 8 × 8` cube over `GF(8)`, make every check a straight 8-point line in one of 9 directions, so each bit is polled by 9 lines that pairwise share only that bit | [`src/eg_lines.rs`](src/eg_lines.rs) |

The visual walkthroughs live in the [blog series](#history) *Error correction on the hypercube* (Parts 1–3 published, more coming).

## Hard-decision results: `EgCyclic` vs. equal-rate BCH

[![Word error rate vs. bit flip rate for EgCyclic and bracketing equal-rate BCH codes at n = 255, 1023 and 4095, with the finite-length limit](docs/wer/eg_wer_curves.svg)](https://btue113.github.io/ECC-HyperCube/wer/eg_wer_curves.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/eg_wer_curves.html) (hover for exact values, click the legend to hide a curve). Binary symmetric channel (random flips), single-block decoding, one Apple M3 Pro core. Dashed grey: the finite-length limit for `EgCyclic`'s `(n, k)` on the BSC (normal approximation, Polyanskiy, Poor & Verdú 2010). Data: [`docs/wer/eg_wer.csv`](docs/wer/eg_wer.csv); measure with `scripts/eg_curves.py`, chart with `scripts/charts.py`. BCH WER is exact (`P(errors > t)`, independently cross-checked against AFF3CT's algebraic BCH decoder); BCH timing uses the Linux kernel's own `lib/bch.c` (v6.12, downloaded and built unmodified by [`scripts/linux_bch/run.sh`](scripts/linux_bch/run.sh); its codes are shortened to whole data bytes, e.g. `(252, 176)`).*

[![Single-thread decode time per block vs. bit flip rate for EgCyclic and bracketing equal-rate BCH codes at n = 255, 1023 and 4095](docs/wer/eg_latency.svg)](https://btue113.github.io/ECC-HyperCube/wer/eg_latency.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/eg_latency.html). Same flip rates as the WER plot, one thread: mean µs per block over a pool of 4,096 noisy blocks, median of 7 runs. Data: [`docs/wer/eg_latency.csv`](docs/wer/eg_latency.csv). Against the faster of the two Linux `lib/bch.c` codes, `EgCyclic` is 1.2–1.5× faster at `n = 255` and 1.7–2.6× faster at `n = 1023` and `4095` wherever its WER is below `10⁻²`; at `n = 4095` its time climbs steeply past 1.25% flips, as more blocks fall through to sequential peeling, and from 1.375% (WER `3.6×10⁻²`) the kernel decoder is faster.*

| Code (rate, shift table) | Flip rate | Equal-rate BCH WER (`t₁` / `t₂`) | **`EgCyclic` WER** | **1-blk `EgCyclic`** | 1-blk Linux `lib/bch.c` (`t₁`) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`EG(2, 16)` (255, 175)**<br>68.6%, 64 B<br>*BCH (179, t=10) / (171, t=11)* | 0.00% | 0% / 0% | **0%** | 1,806 Mbps | **4,513 Mbps** |
| | 1.00% | 6.4×10⁻⁵ / 1.3×10⁻⁵ | **8.5×10⁻⁶** *(17/2M)* | **388 Mbps** | 353 Mbps |
| | 1.50% | 1.8×10⁻³ / 5.5×10⁻⁴ | **3.3×10⁻⁴** | **326 Mbps** | 243 Mbps |
| | 2.00% | 1.5×10⁻² / 5.8×10⁻³ | **3.1×10⁻³** | **267 Mbps** | 187 Mbps |
| | 2.50% | 5.8×10⁻² / 2.8×10⁻² | **1.4×10⁻²** | **192 Mbps** | 147 Mbps |
| **`EG(2, 32)` (1023, 781)**<br>76.3%, 128 B<br>*BCH (788, t=24) / (778, t=25)* | 0.00% | 0% / 0% | **0%** | 3,032 Mbps | **3,564 Mbps** |
| | 1.00% | 6.0×10⁻⁵ / 2.3×10⁻⁵ | **5.0×10⁻⁷** *(1/2M)* | **416 Mbps** | 164 Mbps |
| | 1.50% | 1.4×10⁻² / 7.7×10⁻³ | **6.0×10⁻⁴** | **294 Mbps** | 117 Mbps |
| | 2.00% | 1.8×10⁻¹ / 1.3×10⁻¹ | **2.4×10⁻²** | **120 Mbps** | 76 Mbps |
| **`EG(2, 64)` (4095, 3367)**<br>82.2%, 256 B<br>*BCH (3369, t=61) / (3357, t=62)* | 0.00% | 0% / 0% | **0%** | 3,441 Mbps | **3,618 Mbps** |
| | 1.00% | 1.2×10⁻³ / 7.8×10⁻⁴ | **3.2×10⁻⁵** *(16/500k)* | **209 Mbps** | 85 Mbps |
| | 1.25% | 7.7×10⁻² / 5.9×10⁻² | **6.6×10⁻³** | **116 Mbps** | 61 Mbps |

- **Speed & footprint:** Single-block `EgCyclic::decode_packed` allocates zero heap memory (even on hard blocks) and uses 64–256 B of shift offsets. On noisy blocks it is **1.1–2.6× faster** than the Linux kernel's `lib/bch.c` (table above); the kernel decoder is faster on error-free blocks (one syndrome pass, 0.04–0.93 µs) and at `n = 4095` above 1.25% flips. It is **3.6–36× faster** than AFF3CT's algebraic BCH decoder (`5.7–6.6 µs` at `n = 255`, `48–57 µs` at `n = 1023`, `547–610 µs` at `n = 4095`) and 40–700× faster than AFF3CT's own LDPC decoders on the same EG code (next bullet).
- **Standard-tool reference on the same code:** AFF3CT v3.0.2's LDPC decoders run on the exact `EG(2, 2^s)` parity-check matrices ([`scripts/eg_alist.py`](scripts/eg_alist.py), [`scripts/aff3ct_eg.sh`](scripts/aff3ct_eg.sh); data [`docs/wer/aff3ct_eg.csv`](docs/wer/aff3ct_eg.csv)). At `n = 255` its belief propagation (SPA, 50 iterations) reaches 1.0–1.7× lower WER than `EgCyclic` (e.g. `2.1×10⁻⁴` vs. `3.3×10⁻⁴` at 1.5%) at 28–52 µs per block. At `n = 1023` and `4095` `EgCyclic` has the lower WER wherever WER is below about `10⁻²` (`6.0×10⁻⁴` vs. `1.3×10⁻³` at 1.5% and `n = 1023`; `3.2×10⁻⁵` vs. `7.0×10⁻⁴` at 1% and `n = 4095`); at the highest flip rates SPA is slightly lower (`2.0×10⁻²` vs. `2.4×10⁻²` at 2% and `n = 1023`; `8.7×10⁻²` vs. `1.25×10⁻¹` at 1.5% and `n = 4095`). AFF3CT's weighted bit flipping (MWBF) matches `EgCyclic`'s WER at `n ≤ 1023` and falls well behind at `n = 4095`.
- **Failure detection & tradeoffs:** At `n = 1023` and `4095`, the `< 1.25·q` flip cap left only **1 undetected wrong codeword out of 7,715 uncorrectable blocks** (~5.9M blocks decoded); all the others returned `converged = false` with the input unchanged. At `n = 255` (`d_min = 17`), ~25% of bad blocks land on a closer wrong codeword (`converged = true` guarantees a *valid* codeword, not necessarily the sent one past `t = q/2`). Native rates are fixed to `1 − (3/4)^s` (`68.6%`, `76.3%`, `82.2%`).
- **Very low WER, where BCH's guaranteed correction matters:** measured with the standard method of Xiao & Banihashemi (2007): decode random error patterns of each weight `w` (up to 20M per weight), measure the failure rate `f(w)`, and compute `WER(p) = Σ C(n, w) pʷ (1 − p)ⁿ⁻ʷ f(w)` against BCH's exact tail ([`examples/eg_weight.rs`](examples/eg_weight.rs), [`scripts/eg_lowwer.py`](scripts/eg_lowwer.py); data [`docs/wer/eg_weight.csv`](docs/wer/eg_weight.csv)). Weights with no observed failure are bounded at `3/N` (95%).
  - `n = 255`: the first failures appear at 9 errors (`f = 5.5×10⁻⁴`, a fifth of them undetected). The lower-rate BCH `(255, 171, t = 11)` overtakes `EgCyclic` below WER `≈ 7×10⁻⁷` (`p ≈ 0.72%`); the higher-rate `(255, 179, t = 10)` only below `≈ 4×10⁻¹⁴`.
  - `n = 1023`: no pattern of 17–21 errors failed in 20M each; the first failures appear at 22 errors (`f = 9.5×10⁻⁷`, none undetected). Even with the 95% bounds, `EgCyclic` stays ahead of the lower-rate BCH `(1023, 778, t = 25)` down to WER `≈ 1×10⁻¹³` and of the higher-rate `(1023, 788, t = 24)` down to `≈ 3×10⁻¹⁵`.
  - `n = 4095`: no pattern of 33–57 errors failed in 4M each; the first failure appeared at 58 errors. The measured rates put `EgCyclic` far ahead at any practical WER, but with only 4M samples per weight the 95% bound supports that claim only down to about `10⁻⁷`.

## Soft-decision results: vs. 5G-construction polar codes in AFF3CT

[![Word error rate vs. Eb/N0 for the RM ensemble, Hypercube GLDPC, Ag3 and 5G polar SCL8 / ASCL128 at n = 128, 256, 512 and 1024, with the finite-length limit](docs/wer/wer_curves.svg)](https://btue113.github.io/ECC-HyperCube/wer/wer_curves.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/wer_curves.html) (hover for exact values, click the legend to hide a curve). Same setup as the tables below. Dashed grey: the finite-length limit (normal approximation) for each panel's `(n, k)`; the n = 512 panel also shows `Ag3LineCode` `(512, 223)`, whose lower rate puts its own limit (dash-dot) about 0.2 dB further left. Data: [`docs/wer/wer.csv`](docs/wer/wer.csv); measure with `scripts/wer_curves.py`, chart with `scripts/charts.py`.*

[![Single-thread decode time per word vs. Eb/N0 for the RM ensemble, Hypercube GLDPC, Ag3 and 5G polar SCL8 / ASCL128 at n = 128, 256, 512 and 1024](docs/wer/latency_curves.svg)](https://btue113.github.io/ECC-HyperCube/wer/latency_curves.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/latency_curves.html). Same points as the WER plot, timed on one thread: mean pure-decode µs per word (polar: AFF3CT `decode_siho`). Data: [`docs/wer/latency.csv`](docs/wer/latency.csv). Single-thread times run 20–40% below the 8-thread tables below, which share mixed P/E cores. SCL8 costs the same at every Eb/N0; the RM ensemble, GLDPC and ASCL128 all speed up as the channel improves, because they stop early on easy words. ASCL128 has the lowest average except at the lowest Eb/N0, where its full `L = 128` fallback runs often; GLDPC beats SCL8 from 1.75 dB (`n = 1024`) and 2.0 dB (`n = 512`) up. `Ag3LineCode` takes 22–52 µs per word, about 3–5× GLDPC.*

### Quick guide: which decoder to pick

| Block length | Use | WER vs. `SCL8` | Speed vs. software `SCL8` | Error detection |
| :--- | :--- | :--- | :--- | :--- |
| **`n ≤ 256`** | **RM Ensemble** (`8×4` / `32×8`) | **−0.16 to −0.59 dB** (`8×4`) / **−0.49 to −0.61 dB** (`32×8`) vs. `CRC-11` | `2.3×` faster to `1.5×` slower (`8×4`) / `2.2–3.9×` slower (`32×8`) | None |
| **`n = 512`** | **RM Ensemble** *(best WER)* | **−0.31 to −0.32 dB** vs. `CRC-11` (`−0.14` to `−0.15` vs. `ASCL128`) | `8.5–17×` slower | None |
| **`n = 512`, rate 0.44** | **`Ag3LineCode`** *(between the two)* | 0.90 dB from the limit, vs. 0.75 (RM) and 1.21–1.35 (GLDPC); not run against polar at `k = 223` | 22.5 µs (1 thread) | Correlation test; 1.3% of failures undetected |
| **`n = 512`** | **Hypercube GLDPC** *(speed/detection)* | **−0.03 to −0.13 dB** vs. `CRC-24`; `+0.15` to `+0.27 dB` vs. `CRC-11` | **4–5× faster** | Built-in |
| **`n ≥ 1024`** | **Hypercube GLDPC** | `+0.03` to `+0.12 dB` vs. `CRC-11` | **2.6–3.4× faster** (`10–15×` vs. `SCL32`) | Built-in |

### Head-to-head at WER = 10⁻⁴

*BPSK/AWGN, random codewords, `Eb/N0` on payload rate `k/n`, 8 threads on an Apple M3 Pro (mixed P/E cores). Polar baselines: [AFF3CT](https://aff3ct.github.io/) v3.0.2 (`--enc-fb-gen-method 5G`, `--sim-stats` `decode_siho` pure decode only; CRC-24 appended, not distributed). Negative dB = `ecc-hypercube` better. Each point has about 100 word errors, so dB values are good to about ±0.05. `†` = extrapolated `0.2–0.3 dB`. **Gap to bound** = distance from the normal approximation (Polyanskiy, Poor & Verdú, 2010) for BPSK/AWGN at the same `(n, k)` and WER `10⁻⁴`, the best any code of that size can roughly do ([`scripts/normal_approx.py`](scripts/normal_approx.py)).*

#### RM Automorphism Ensemble

| Code | Setting | `Eb/N0` | Gap to bound | vs. `SCL8` (`CRC-11`) | Pure decode | vs. software `SCL8` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `(128, 64)` | `8×4` | **3.50 dB** | 0.58 dB | **−0.59 dB** | 5.1 µs | `2.3×` faster (`11.5 µs`) |
| `(256, 93)` | `32×8` | **2.49 dB** | 0.45 dB | **−0.61 dB** | 75 µs | `3.9×` slower (`19.4 µs`) |
| `(256, 163)` | `32×8` | **3.32 dB** | 0.59 dB | **−0.49 dB** | 46 µs | `2.2×` slower (`20.7 µs`) |
| `(512, 256)` | `32×8` | **2.48 dB** | 0.75 dB | **−0.31 dB** | 650 µs | `17×` slower (`37.2 µs`) |
| `(1024, 386)` | `32×8` | 2.71 dB | 1.75 dB | `+0.59 dB` | ≈2,460 µs | `39×` slower (`63 µs`) |

#### Hypercube GLDPC (`RM(2, 4)` / `RM(3, 5)`, exact component APP via Hartmann–Rudolph FWHT, `f32`, 50 iters)

| Code | `Eb/N0` | Gap to bound | vs. `SCL8` (`CRC-24`) | vs. `SCL8` (`CRC-11`) | Pure decode | vs. software `SCL8` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `(256, 97)` | **3.49 dB** | 1.44 dB | **−0.23 dB†** | — | **2.8 µs** | **7.3× faster** (`20.4 µs`) |
| `(512, 193)` | **2.79 dB** | 1.35 dB | **−0.03 dB** | `+0.27 dB` | **8.9 µs** | **4.2× faster** (`37 µs`) |
| `(512, 257)` | **2.95 dB** | 1.21 dB | **−0.13 dB** | `+0.15 dB` | **7.1 µs** | **5.2× faster** (`37 µs`) |
| `(1024, 385)` | **2.28 dB** | 1.32 dB | — | `+0.12 dB` | **24 µs** | **2.6× faster** (`62 µs`) |
| `(1024, 513)` | **2.46 dB** | 1.14 dB | — | `+0.03 dB` | **20 µs** | **3.4× faster** (`68 µs`) |

- **`n = 2048` (outside 5G tables; AFF3CT uses per-SNR Gaussian approximation):** GLDPC `(2048, 1025)` hits WER `10⁻⁴` at **2.09 dB** (`52 µs`, 1.08 dB from the bound) — within **0.05 dB** of `ASCL128` (`2.04 dB`, `9.6 µs`, `5.4×` faster) and **11× faster** than `SCL32` (`1.99 dB`, `597 µs`).
- **Distance to the bound:** the RM ensemble sits 0.45–0.75 dB from the normal approximation up to `n = 512`, but 1.75 dB at `(1024, 386)`, where the `32×8` ensemble falls well short. GLDPC sits 1.1–1.4 dB away, shrinking as `n` grows; the polar decoders at `n = 2048` are about 1.0 dB away. These gaps are the yardstick for the LDPC comparisons still to come.
- **Worst-case latency (GLDPC):** all 50 iterations average **0.33 ms** at `n = 1024` (~3–4× below `ASCL128`'s full `L = 128` fallback, estimated by scaling `SCL32` to `1.1–1.2 ms`).
- The GLDPC rows were measured with the earlier XorShift interleaver; re-measured with the current field-inversion interleaver, the points agree within noise (e.g. `(1024, 513)`: `5.0×10⁻⁵` at 2.5 dB; `(512, 257)`: `6.5×10⁻⁵` at 3.0 dB; [`docs/wer/wer.csv`](docs/wer/wer.csv)).
- **Where AFF3CT still wins:** `ASCL128` finishes most frames in a cheap first pass, making its *average* pure decode **3–7× faster** than GLDPC (`1.0–4.1 µs` at `n ≤ 1024`) and **0.05–0.60 dB** better on WER (`10⁻⁴`). AFF3CT's software `SCL8` is not its fastest path and hardware `SCL8` is far faster. The RM ensemble has no built-in error detection and a long worst-case tail when uncertified.

#### `Ag3LineCode` (512, 223)

Nine bundles of parallel 8-point lines on the `8 × 8 × 8` cube over `GF(8)`: each check is a single parity over one line, and each bit sits on 9 lines that pairwise share only that bit. Decoded by flooding normalized + offset min-sum (`α = 0.70`, `β = 0.20`) with per-edge damping (`0.75`), accepting a converged word only if its normalized correlation with the received LLRs is at least 0.85.

- **WER `10⁻⁴` at 2.45 dB, 0.90 dB from the limit** (GLDPC at `n = 512`: 1.21–1.35 dB; `ASCL128`: 0.89 dB; RM `32×8`: 0.75 dB at 20–40× the time). **22.5 µs** per word on one thread (about `33 µs` on 8 threads), against GLDPC's 4.6–6.7 µs. No error floor down to `1.7×10⁻⁶` at 2.875 dB.
- **Detection:** 0 of 1M pure-noise words accepted; 1.3% of failures are undetected (a codeword search found weight-32 codewords).
- **Standard-tool check:** AFF3CT's own normalized min-sum on the same parity-check matrix (`--dec-norm 0.5`, no damping) reaches `10⁻⁴` at about 2.49 dB in 33 µs per word. Its stock SPA and default normalization stay above `10⁻³` at 2.5 dB on this redundant graph (576 checks of rank 289).
- **One size only:** the construction needs `n = q³`. Lifting it to `n = 1024` or `2048` lost to GLDPC, and fewer directions (e.g. `(512, 253)`) leave an error floor of undetected errors.

## Reproduce

The rules behind these measurements (threads, error counts, timing, warm-up) and the external tools with their licences, including how the GPL-licensed Linux `lib/bch.c` is used without entering the repository, are in [CONTRIBUTING.md](CONTRIBUTING.md#testing-and-benchmarking).

### Hard decision: `EgCyclic` vs. equal-rate BCH

`examples/eg_cyclic_bench.rs` runs `EgCyclic` and an in-file `lib/bch.c`-style scalar BCH decoder
over random bit flips; the published BCH timings come from the Linux kernel's `lib/bch.c` instead (`linux-bch-latency` below). The measurement scripts need only the Python standard library (charts need `pip install plotly kaleido`).

```sh
git clone https://github.com/btue113/ECC-HyperCube && cd ECC-HyperCube
cargo run --release --example eg_cyclic_bench    # table: WER and 1-block throughput per flip rate
python3 scripts/eg_curves.py measure             # docs/wer/eg_wer.csv
python3 scripts/eg_curves.py measure-latency     # docs/wer/eg_latency.csv, single-thread µs per block
python3 scripts/eg_curves.py linux-bch-latency   # BCH rows from the Linux kernel's lib/bch.c (downloaded, built, deleted)
python3 scripts/charts.py                         # all four charts: docs/wer/*.html + *.svg

# Standard-tool reference: AFF3CT's LDPC decoders on the same EG codes, and AFF3CT's algebraic BCH (~30 min)
scripts/aff3ct_eg.sh /path/to/aff3ct > docs/wer/aff3ct_eg.csv

# Very low WER: failure rate by error weight (one line per weight), then WER(p) against BCH's exact tail
cargo run --release --example eg_weight -- 5 17 60 20000000 300    # s = 5 (n = 1023); see docs/wer/eg_weight.csv
python3 scripts/eg_lowwer.py
```

### Soft decision: RM ensemble and GLDPC vs. AFF3CT polar

`examples/wer.rs` is a short, std-only Monte-Carlo loop over the public API: random message,
`encode`, BPSK/AWGN, decode, compare. It prints WER and the decode call's time per word per thread.
Each table value is the Eb/N0 where log WER crosses `1e-4`, interpolated between bracketing points.

**1. ecc-hypercube**

```sh
cargo build --release --example wer
W=target/release/examples/wer

# RM ensemble: rm <r> <m> <copies> <L> <Eb/N0 list>
$W rm 3 7  8 4 3.0,3.5,4.0          # (128,64)
$W rm 3 8 32 8 2.0,2.5,3.0          # (256,93)
$W rm 4 8 32 8 3.0,3.5              # (256,163)
$W rm 4 9 32 8 2.25,2.5,2.75        # (512,256)
$W rm 4 10 32 8 2.5,2.75            # (1024,386), slow

# GLDPC: gldpc <n> <3/8|1/2> <Eb/N0 list>
$W gldpc 256 3/8 3.25,3.5,3.75      # (256,97)
$W gldpc 512 3/8 2.5,2.75,3.0       # (512,193)
$W gldpc 512 1/2 2.75,3.0           # (512,257)
$W gldpc 1024 3/8 2.125,2.25,2.375  # (1024,385)
$W gldpc 1024 1/2 2.25,2.375,2.5    # (1024,513)
$W gldpc 2048 1/2 2.0,2.125         # (2048,1025)

# Ag3 (512, 223): ag3 <Eb/N0 list>; ag3-noise <trials>
$W ag3 2.25,2.375,2.5,2.625
$W ag3-noise 1000000

# WER and latency data (docs/wer/), then charts (needs plotly + kaleido)
python3 scripts/wer_curves.py measure --aff3ct /path/to/aff3ct
python3 scripts/wer_curves.py measure-latency --aff3ct /path/to/aff3ct   # single-thread µs per word
python3 scripts/charts.py                                                 # all four charts: docs/wer/*.html + *.svg

# GLDPC false alarms: decode pure noise and count claimed codewords
$W gldpc-noise 512 3/8 1000000
```

**2. AFF3CT v3.0.2**

```sh
git clone --recursive --branch v3.0.2 https://github.com/aff3ct/aff3ct && cd aff3ct
mkdir build && cd build
cmake .. -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_FLAGS="-funroll-loops -mcpu=native"  # x86: -march=native
make -j
```

Run each polar code with the same payload `k` as the row it compares against, plus the CRC
(`-K` = `k + 11` for `11-5G`, `k + 24` for `24-5GC`). For example, against GLDPC `(1024, 513)`:

```sh
./bin/aff3ct -C POLAR -N 1024 -K 524 --enc-fb-gen-method 5G --crc-type 11-5G \
  -D SCL -L 8 -m 2.25 -M 2.5 -s 0.125 -e 100 -t 8 --sim-stats --ter-freq 0
```

- Other decoders: `-D SCL -L 32` or `-D ASCL -L 128`.
- Downlink CRC: `--crc-type 24-5GC` with `-K` = `k + 24`.
- `n = 2048`: `--enc-fb-gen-method GA` (the 5G tables stop at 1024).
- WER is the `FER` column. Pure decode time is the average `decode_siho` latency in the `--sim-stats` table.
- AFF3CT's LDPC decoders on `Ag3LineCode`'s matrix (`python3 scripts/eg_alist.py` writes `target/alist/ag3.alist`):
  `./bin/aff3ct -C LDPC --dec-h-path target/alist/ag3.alist -N 512 -K 223 --enc-type AZCW --src-type AZCW -D BP_FLOODING --dec-implem NMS --dec-norm 0.5 -i 50 -m 2.25 -M 2.625 -s 0.125 -e 100 -t 8`

## Prior art

This library started as a Rust rewrite of my [2013 C++ implementation](#history) of
hypercube-based majority-logic decoding, and grew along with the blog series
[*Hamming codes on the hypercube*](#history). The codes and algorithms implemented here are
classical:

- **The code and hypercube geometry:** Reed–Muller codes (Muller, 1954; Reed, 1954), where codewords are evaluations of Boolean polynomials on the $m$-dimensional hypercube and "unit cubes" are monomial supports. `CubeCode(m, m - r - 1)` is the punctured length-$(2^m - 1)$ code (leaving vertex `0` empty, like the 7-bit Hamming `(7, 4)` 3-cube in the blog); `ReedMuller::new(r, m)` wraps `CubeCode` and appends an overall parity bit at vertex `0` for the full length-$2^m$ code.
- **Hard decoder (`decode`):** Irving Reed's 1954 majority-logic decoder over parallel flats (independently rediscovered in the 2013 C++ program via the hypercube picture), accelerated here with a butterfly sweep (`superset_xor`, the standard Boolean/Plotkin transform $F^{\otimes m}$) and 64-bit SWAR popcount voting. It matched the 2013 C++ program bit-for-bit in an offline cross-check of 1,134 randomized jobs ($m = 2\text{--}15$).
- **Cyclic Euclidean Geometry (`EgCyclic`):** 2D Euclidean Geometry codes $\text{EG}(2, 2^s)$ over $\text{GF}(2^s)^2 \setminus \{(0, 0)\}$ (Weldon, 1966/1967; Rudolph, 1967; Lin, 1968; Kasami, Lin & Peterson, 1968), where every non-origin affine line is a cyclic shift of one $2^s$-point base line and the parity-check matrix has rank $3^s - 1$. Decoded in single-block `[u64; W]` bit-sliced threshold stages backed by $O(1)$-bucketed max-fails-first peeling (Kou, Lin & Fossorier, 2001) and a `< 1.25·q` flip cap.
- **Soft list decoder (`decode_soft`, `decode_soft_list`):** Dumer–Shabunov recursive list decoding of Reed–Muller codes (2006) and Tal–Vardy Successive Cancellation List (SCL) decoding (2015), using Balatsoukas-Stimming et al.'s hardware-friendly min-sum LLR path metrics (2015), with the same butterfly pattern as `superset_xor` run on soft values. First-order `RM(1, d)` subtrees are decoded exactly with the fast Hadamard transform (Green, 1966).
- **Automorphism ensemble (`decode_soft_ensemble`):** Geiselhart et al.'s automorphism-ensemble decoding of Reed–Muller codes (2021). RM codes are unchanged by affine relabellings of the cube, $x \mapsto Ax \oplus b$, so the decoder runs on several relabelled copies and keeps the closest codeword. The first copy is the identity, so it is never worse than plain SCL; before running the full list or extra copies, a cheap small-list first pass (`L = 1`, plus `L = 4` when `L ≥ 16`) returns immediately if the decision clears the ML certificate or the ensemble's early-stop bar. For $n \ge 512$ and $2 \le r \le m-2$, each copy after the first is relabelled and then split once by Plotkin's $(u \mid u \oplus v)$ decomposition (Plotkin, 1960), with a small ensemble decoding each half; the ensemble also includes a scale-invariant early-stop heuristic (stopping when the list's runner-up costs more than $1.8\times$ the best path), local variants in this crate.
- **Hypercube GLDPC (`HypercubeGldpc`):** generalized LDPC codes, which replace single parity checks with short component codes on a Tanner graph (Tanner, 1981). Each bit sits in two extended-Hamming components, i.e. small RM(m − 2, m) cubes, as in Lentmaier and Zigangirov's Hamming-component GLDPC codes (1999). Each component is decoded with the exact symbol-by-symbol APP of Hartmann and Rudolph (1976), computed over the dual code RM(1, m) with a fast Walsh–Hadamard transform.
- **Affine-line LDPC (`Ag3LineCode`):** Euclidean-geometry LDPC codes built from parallel bundles of lines (Kou, Lin & Fossorier, 2001; Lin & Ryan, *Channel Codes: Classical and Modern*, 2009), here 9 directions of `AG(3, 8)` that form an arc (no three in a plane), decoded by flooding message passing (Gallager, 1962) with normalized and offset min-sum (Chen & Fossorier, 2002).
- **Maximum-likelihood certificate (`decode_soft_checked`, `decode_soft_ensemble_checked`):** the Taipale–Pursley sufficient condition for maximum likelihood (1991), which uses the minimum distance $2^{m-r}$, plus the standard branch-and-bound argument that no pruned list path can beat a codeword costing no more than the cheapest pruned metric. The ensemble stops at the first copy whose answer is certified.

## How it works

Every non-zero vertex `c` of the `m`-dimensional boolean hypercube owns one codeword bit;
an extra overall parity bit stands in for vertex 0, giving a block of `2^m` bits.

- **Unit cube** of `c`: all vertices that are supersets of `c`.
- **Data bits** are the vertices with at least `m - r` ones; the rest are **parity bits**,
  each chosen so the XOR over its unit cube is zero.
- **Decoding** goes level by level, from the data vertices with the fewest ones (`m - r`) up to
  the all-ones vertex. Each data bit is
  decided by a majority vote over `2^(m-r) - 1` cubes parallel to its unit cube, and
  the decided value is cancelled out of the received word before the next level.

RM(r, m) has message length `k = C(m,0) + … + C(m,r)`, block length `n = 2^m` and corrects
up to `2^(m-r-1) - 1` bit errors.

## Build & run

```sh
cargo build --release
./target/release/cubecode < tests/fixtures/input
```

Input is a job count followed by one job per line:

```
r m activity cache data
```

- `r`, `m`: order and log-length of the code, `0 <= r < m <= 24`
- `activity`: `e` to encode, `d` to decode
- `cache`: `n`, `p` or `f`, accepted for compatibility with the C++ tool and ignored
  (cubes are enumerated on the fly, so nothing needs caching)
- `data`: a binary string, `k` bits when encoding, `2^m` bits when decoding

Example:

```sh
$ printf '2\n1 4 e n 10110\n1 4 d n 1011100010000101\n' | ./target/release/cubecode
Initialization in:2.79e-06 sec.
Message length(k):5
Block length(n):16
Rate(k/n):0.3125
Bit error tolerance:3 bit(s)
message:10110
encoded:1011000110001101
encoded in:5.42e-07 sec.
--------------------------------
...
received_code:1011100010000101
______decoded:10110
```

## Library

```rust
use ecc_hypercube::{format_bits, parse_bits, ReedMuller};

// Hard-decision RM(1, 4) — 16-bit tesseract code
let rm = ReedMuller::new(1, 4)?;
let encoded = rm.encode(&parse_bits("10110")?)?;
let decoded = rm.decode(&encoded)?;

// Soft-decision SCL decoding (positive LLR favors '1', negative favors '0')
let llrs: Vec<f64> = encoded.iter().map(|&b| if b { 1.0 } else { -1.0 }).collect();
let soft_decoded = rm.decode_soft(&llrs)?; // default L = 8 (or decode_soft_list(&llrs, 32))

// Automorphism ensemble: L = 8 on up to 4 relabelled copies of the cube
let ae_decoded = rm.decode_soft_ensemble(&llrs, 8, 4)?;

// Same decoding, plus evidence: cost, runner-up cost, and an ML certificate
let decision = rm.decode_soft_ensemble_checked(&llrs, 8, 4)?;
if decision.certified {
    // decision.message is provably the maximum-likelihood message
}
```

```rust
use ecc_hypercube::{GldpcRate, HypercubeGldpc};

// Hypercube GLDPC (1024, 513): two layers of extended-Hamming cube checks
let code = HypercubeGldpc::new(1024, GldpcRate::Rate1_2)?;
let msg = vec![true; code.message_len()];
let codeword = code.encode(&msg)?;

// f32 LLRs, positive favors '1'; decode with up to 50 iterations
let llrs: Vec<f32> = codeword.iter().map(|&b| if b { 2.0 } else { -2.0 }).collect();
let decision = code.decode_soft(&llrs, 50)?;
if decision.converged {
    // every parity check holds, so decision.message is a valid codeword's message;
    // when it is false, the decoder has detected its own failure
}
```

```rust
use ecc_hypercube::Ag3LineCode;

// Ag3 (512, 223): 9 directions of 8-point lines on the 8 × 8 × 8 cube over GF(8)
let code = Ag3LineCode::frob9_512();
let msg = vec![true; code.message_len()];
let codeword = code.encode(&msg)?;
let llrs: Vec<f32> = codeword.iter().map(|&b| if b { 2.0 } else { -2.0 }).collect();
let decision = code.decode_soft(&llrs, 50)?; // flooding min-sum, up to 50 iterations
if decision.converged {
    // all 576 line checks hold and the word passed the correlation test
}
```

```rust
use ecc_hypercube::EgCyclic;

// Hard-decision cyclic EG(2, 32) = (1023, 781), 76.3% rate, 128 B shift table
let eg = EgCyclic::new(5)?;
let msg = vec![true; eg.message_len()];
let mut rx = eg.encode(&msg)?;
for pos in [3, 41, 128, 300, 512, 777, 999] {
    rx[pos] ^= true;
}
let decision = eg.decode(&rx)?; // or zero-alloc `decode_packed(&mut words)`
if decision.converged {
    // valid codeword within < 1.25*q flips; `decision.message == msg`
}
```

A `ReedMuller` locks its list decoder while decoding. To share one instance across threads,
give each thread an `RmScratch::new()` and call the `*_with_scratch` methods
(`decode_soft_list_with_scratch`, `decode_soft_checked_with_scratch`,
`decode_soft_ensemble_with_scratch`, `decode_soft_ensemble_checked_with_scratch`), which take no lock.

`SoftDecision` reports `message`, `cost` (the sum of `|llr|` where the codeword disagrees
with the received signs), `runner_up_cost`, `pruned_bound`, `distance_certified` (proved by
the minimum-distance test alone) and `certified` (proved by either test).

## Tests & Benchmarks

```sh
cargo test --release
```

Building with `RUSTFLAGS="-C target-cpu=native"` lets the compiler use the host CPU's full instruction set. Any gain depends on the CPU: on an Apple M3 Pro it made no measurable difference to GLDPC decoding time, so measure on your own hardware.

Covers the original C++ unit tests, random round trips with up to the guaranteed
number of bit errors, soft SCL round trips, checks that the automorphism ensemble is never
worse than plain SCL and that every certified decision is truly maximum likelihood, and a
bit-exact comparison against the C++ tool's recorded output (including received words beyond
the correction bound). GLDPC tests cover code dimensions, encode/decode round trips and
random-codeword AWGN decoding. `EgCyclic` tests cover `s = 2..=6` dimensions, exhaustive
guaranteed-flip checks at `s = 2` and `s = 3`, random guaranteed-flip recovery up to `n = 4095`,
beyond-bound codeword invariance, packed/bool equivalence across threads, and the `< 1.25·q` flip cap.
`Ag3LineCode` tests cover dimensions, encode/decode round trips, AWGN decoding and pure-noise rejection.

The results tables come from `examples/wer.rs`, `examples/eg_cyclic_bench.rs` and AFF3CT (see [Reproduce](#reproduce)).
The dependency-free benchmarks are timing micro-benchmarks and research baselines:

- `cargo bench --bench codec`: hard-decision latency across code sizes, then hard, SC, SCL-8
  and SCL-32 latency per code.
- `cargo run --release --example eg_cyclic_bench`: single-block `EgCyclic` (`n = 255, 1023, 4095`)
  WER and throughput against an in-file `lib/bch.c`-style scalar BCH baseline (the README's BCH
  timings use the Linux kernel's `lib/bch.c` instead, via `scripts/linux_bch/run.sh`).
- `cargo bench --bench simd_bench`: single-thread SCL and ensemble decoding time per word.
- `cargo run --release --example perf_ci`: fixed single-thread decode workloads. CI runs it on
  every push to `main` and charts the history per commit at
  <https://btue113.github.io/ECC-HyperCube/dev/bench/>.
- `cargo bench --bench polar_5g`: Reed–Muller against an in-repo 5G NR polar construction
  (3GPP TS 38.212) on this crate's own SCL decoder. Its modes are `5g`, `nocrc`, `samecrc`,
  `ae` (automorphism ensemble), `cert` (ML certificate), `rmcrc` and `pac`; pick one with
  `BENCH_MODE=<mode>` (default: all).

The `rmcrc` (RM with a CRC on the parity shell) and `pac` (PAC with the RM rate profile)
constructions exist only inside `benches/polar_5g.rs`, as comparison baselines. They rely on
techniques covered by active patents, so they are deliberately kept out of the library. That
benchmark is not included in the published crate.

## History

In 2013, while writing a blog post visualizing Hamming `(7, 4)` on a 3D cube, I generalized the picture to higher-dimensional hypercubes and wrote a C++ decoder that voted over parallel subcubes level by level ([github.com/bomot113/ECC-HyperCube](https://github.com/bomot113/ECC-HyperCube), August 29 – October 1, 2013)—unaware at the time that I had independently found my way back to Irving Reed's 1954 majority-logic decoding of Reed–Muller codes.

That 2013 repository is kept exactly as it was, as the dated record of the original work. It is no
longer maintained (its author lost access to that account), it is licensed GPL-2.0-or-later, and
its code is the unpolished 2013 version. **Use this repository instead:** it is tested bit-for-bit against the 2013 program's output, adds fast SWAR voting, soft list decoding, automorphism-ensemble decoding, maximum-likelihood certificates, cyclic Euclidean Geometry and 3D affine-line codes, and Hypercube GLDPC decoding, and is licensed MIT OR Apache-2.0.

The visual path from the 3-cube to Reed–Muller majority voting and the faster decoders in this crate is told in the blog series [*Error correction on the hypercube*](https://tuebui.com/series/error-correction-on-the-hypercube/), with new parts as they are written:
- [Part 1: Hamming codes](https://tuebui.com/intuitive-information/error-correction-hypercube-part-1/)
- [Part 2: Reed–Muller codes and majority voting](https://tuebui.com/intuitive-information/error-correction-hypercube-part-2/)
- [Part 3: Fast decoding with one sweep, bit-packing, and a voting plan](https://tuebui.com/intuitive-information/error-correction-hypercube-part-3/)

It rewrites the original series *Hamming codes on the hypercube* ([part 1, 2013](https://tuebui.com/intuitive-information/hamming-hypercube/), [part 2](https://tuebui.com/intuitive-information/hamming-hypercube-part-2/)), which is kept as written.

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
