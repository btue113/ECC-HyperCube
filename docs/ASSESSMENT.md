# Where each code stands

A summary of every measurement in [RESULTS.md](RESULTS.md), and what it adds up to: where each code in this crate is the right choice, where it is not, and what is still unmeasured. Numbers are from December 2026. The baselines are the 5G polar decoders in [AFF3CT](https://aff3ct.github.io/) v3.0.2 (`SCL8` and `ASCL128`, each with CRC-11) for soft decoding, and the Linux kernel's `lib/bch.c` for hard decoding.

**Read every time here as software on one CPU core** (Apple M3 Pro), with both sides run the same way. Hardware polar list decoders are about 100× faster than the software `SCL8` below, and no hardware version of these decoders exists. Times move by about ±15% between runs.

## The short version

| Use | Code | Why |
| :--- | :--- | :--- |
| Hard decisions, `n` = 255–4095 | `EgCyclic` | Lower WER than equal-rate BCH, faster than `lib/bch.c` on noisy blocks, under 1 KB of tables, no allocation |
| Short soft blocks, `n ≤ 256` | RM ensemble | Closest to the limit of anything measured; needs no noise estimate; no allocation once warm |
| Medium soft blocks, `n` = 512–2048 | `HypercubeGldpc` | Lowest p99.9 decode time, no wrong answer ever passed as valid, no allocation, no noise estimate needed with `LlrScaleEstimator` |
| High-rate soft blocks, `(1023, 781)` | `EgCyclic::decode_soft` | 0.82 dB from the limit at rate 0.76, between 5G polar `SCL8` and `ASCL128`, 0.15 dB ahead of 5G NR LDPC + CRC-16 (decode time against LDPC not measured); no wrong answer passed as valid and no pure noise accepted, no CRC, no noise estimate, no allocation |

The `HypercubeGldpc` row also holds against the 5G NR LDPC codes at the same `(n, k)` ([details](RESULTS.md#soft-decision-results-vs-5g-nr-ldpc)), with a qualification: at `n ≥ 1024` it holds only against an untuned min-sum (factor 0.75, 20 iterations). An independent check with a real CRC-16 found that offset min-sum (offset 0.5, 50 iterations) is 0.14–0.26 dB better than GLDPC at `n ≥ 1024`, close to sum-product's 0.16–0.37 dB. GLDPC stays ahead at `n ≤ 512` (0.40 dB at `(256, 97)`, 0.05–0.09 dB at 512).

## Soft decoding at WER 10⁻⁴

Each decoder at its own WER `10⁻⁴` point: distance from the finite-length limit (the normal approximation for the same `(n, k)`), and decode time per word, one word at a time on one core ([Pareto chart](RESULTS.md#cost-against-distance-to-the-limit), [`pareto.csv`](wer/pareto.csv)).

| `(n, k)` | Decoder | From the limit | Mean | p99.9 |
| :--- | :--- | ---: | ---: | ---: |
| (128, 64) | RM ensemble `32×8` | **0.58 dB** | 2.8 µs | 35 µs |
| | RM ensemble `8×4` | 0.60 dB | 2.2 µs | 22 µs |
| | Polar `ASCL128` | 0.72 dB | **1.3 µs** | 24 µs |
| | Polar `SCL8` | 1.18 dB | 9.5 µs | **14 µs** |
| (256, 163) | RM ensemble `32×8` | **0.51 dB** | 19 µs | 126 µs |
| | RM ensemble `8×4` | 0.66 dB | 9.3 µs | 75 µs |
| | Polar `ASCL128` | 0.84 dB | **2.3 µs** | 40 µs |
| | Polar `SCL8` | 1.07 dB | 18 µs | **23 µs** |
| (512, 256) | RM ensemble `32×8` | **0.55 dB** | 242 µs | 2,237 µs |
| | RM ensemble `16×4` | 0.69 dB | 142 µs | 1,171 µs |
| | `HypercubeGldpc` (512, 257) | 1.21 dB | 5.0 µs | **15 µs** |
| | Polar `ASCL128` | 0.86 dB | **3.9 µs** | 69 µs |
| | Polar `SCL8` | 1.07 dB | 31 µs | 41 µs |
| (1024, 513) | `HypercubeGldpc` | 1.12 dB | 15 µs | **46 µs** |
| | Polar `ASCL128` | **1.00 dB** | **7.3 µs** | 63 µs |
| | Polar `SCL8` | 1.10 dB | 57 µs | 73 µs |
| (2048, 1025) | `HypercubeGldpc` | 1.07 dB | 41 µs | **107 µs** |
| | Polar `ASCL128` | **1.01 dB** | **15 µs** | 137 µs |
| | Polar `SCL8` | 1.10 dB | 125 µs | 143 µs |

## Worst case and error detection

One block at a time, on pure noise (the worst case: every iteration, copy or list path runs), and how often a wrong answer passes as valid ([real-time behaviour](RESULTS.md#real-time-behaviour)).

| Decoder | `n` | Worst case (pure noise, p99.9) | Wrong answers passed as valid | Pure noise accepted |
| :--- | :--- | :--- | :--- | :--- |
| RM ensemble `8×4` (`16×4` at 512) | 128 / 256 / 512 | 35 / 85 / 3,643 µs | all (no detection) | always |
| `HypercubeGldpc` | 512 / 1024 / 2048 | 163 / 303 / 615 µs | **0** (0 in 600,000 failures / 5.9×10⁹ words; `< 1.5×10⁻⁵` per failure) | **0 of 10,000** |
| Polar `SCL8` + CRC-11 | 128 – 2048 | **19 – 201 µs** | 1 of 55 | 0.3% |
| Polar `ASCL128` + CRC-11 | 128 – 2048 | 0.54 – 7.5 ms | 17 of 47 (36%) | 6.5% |

## 1. `HypercubeGldpc` (n = 512, 1024, 2048)

The strongest systems code here, against polar.

- **Fastest at p99.9 from `n = 512` up:** 15 / 46 / 107 µs, against 41 / 73 / 143 µs for `SCL8` and 69 / 63 / 137 µs for `ASCL128`. On average it is 3.1–6.3× faster than `SCL8`. `ASCL128` is still faster on average (3.9–15 µs).
- **Detection without a CRC** ([details](RESULTS.md#undetected-errors-gldpc)): 0 undetected errors in 600,000 failures (5.9×10⁹ words at WER `10⁻⁴`, `< 1.5×10⁻⁵` per failure at 95% confidence for each rate-1/2 code, matching CRC-16's `1.53×10⁻⁵`; importance sampling at `(256, 97)` estimates `~6×10⁻⁶` per failure from the 330 codewords up to weight 34), plus 0 in 1.17×10⁹ floor-run words down to WER `2.3×10⁻⁸` and 0 of 10,000 pure-noise blocks accepted.
- **Minimum distance** ([`DISTANCE.md`](DISTANCE.md)): `d_min ≥ 24` (and even) proved for all seven codes in CI, with exact `d_min = 24` at `(256, 97)`, `44` at `(512, 193)` and `28` at `(512, 257)`; exhaustive search gives `≥ 34` at `(1024, 385)` and `(2048, 769)`, `≥ 32` at `(1024, 513)` and `≥ 30` at `(2048, 1025)`.
- **Iteration budget** ([`gldpc_iters.csv`](wer/gldpc_iters.csv)): near WER `10⁻⁴`, decoding converges in `1.44–4.47` full iterations on average (`p99.9` = `5–11` full iterations across all seven codes).
- **Embedded fit:**
  - 0 allocations per decode.
  - 8 / 16 / 32 KB of scratch, plus 27 / 70 / 205 KB of tables.
  - `f32` throughout, and `Send + Sync` without `std`.
  - 5–6-bit input costs ≤ 0.02 dB, and 4-bit input 0.06 dB. A bit-true all-integer sign/log-magnitude FWHT SISO (`Q_ch = Q_msg = 6`, `Q_acc = 15–17`, 32-entry LUTs; [`HARDWARE.md`](HARDWARE.md)) costs about `0.05 dB` vs `f32` (`+0.19–0.21 dB` for LUT-free Chase-II `p=4`, `+0.35–0.36 dB` for Min-Sum), with 0 undetected errors.
- **Distance from the limit:** 1.07–1.21 dB. That is within 0.14 dB of `SCL8`, and 0.06–0.35 dB behind `ASCL128`.
- **Error floor** ([details](RESULTS.md#error-floor-gldpc)):
  - The slope flattens below about `10⁻⁶`, which puts a floor near `10⁻⁷`–`10⁻⁸`.
  - Floor failures leave 11–20 wrong bits and never converge: near-codewords where most touched components hold a weight-4 local codeword and about 4 are left unsatisfied. At `n = 512` and `1024` no structure recurs. At `n = 2048` one (12, 4) trapping set, repeated at every shift of the wiring, accounts for about a fifth of the failures.
  - Every failure is detected, so retransmission handles them. Single-bit pinning retry post-processing was removed to keep the crate clear of patent-flagged decoding techniques.
- **Noise estimate: needed on its own, not with `LlrScaleEstimator`** ([details](RESULTS.md#wrong-noise-estimate)):
  - Decoding the LLRs as given, it needs `σ²` within about ±3 dB: at ±3 dB the WER `10⁻⁴` point moves by +0.13 to +0.43 dB, and at 6 dB off by +1.4 dB (over-confident) or +2.3 dB (under-confident). There are no silent errors at any mismatch.
  - Rescaling the LLRs first with `LlrScaleEstimator` (moments of the received block; opt-in) removes the dependence: every mismatch from −6 to +6 dB decodes as well as the exact `σ²`.
  - Tracked over about 10 blocks (the default), it costs nothing measurable on any GLDPC code. Estimating each block on its own costs nothing at rate ½ but 0.05–0.3 dB on the short rate-3/8 codes, where one block is too few samples. The simulated channel is stationary, so tracking lag on a fading channel is not measured.

- **Against 5G NR LDPC** at the same `(n, k)` (AFF3CT's layered decoders, [details](RESULTS.md#soft-decision-results-vs-5g-nr-ldpc)):
  - LDPC's syndrome check passes some wrong codewords as valid (0.2–6.6% of min-sum errors, 3–22% of sum-product errors), so 5G attaches a CRC-16. Against min-sum 0.75/20 + CRC-16, GLDPC is 0.10–0.26 dB better at `n` = 512–1024, 0.65 dB better at `(256, 97)` and even at `n = 2048`, while 2.3–4.1× faster on average and 1.6–2.9× at p99.9.
  - Against a tuned offset min-sum (0.5, 50 iterations) + a real CRC-16 ([independent check](RESULTS.md#independent-check-at-equal-detection)), GLDPC is 0.14–0.26 dB behind at `n ≥ 1024` and 0.05–0.40 dB ahead at `n ≤ 512`. Fixed point against fixed point at `(1024, 513)`, LDPC leads by 0.16–0.18 dB.
  - Against sum-product + CRC-16, GLDPC is 0.15–0.37 dB behind at `n ≥ 1024`, even at 512 and ahead at 256; that decoder is 19–25× slower in AFF3CT.
  - Without any CRC, LDPC is better by 0.01–0.16 dB (min-sum) or 0.25–0.45 dB (sum-product), with undetected errors.
  - LDPC min-sum has the shorter worst case (20 iterations against GLDPC's 50).
  - At low error rates the order turns: LDPC sum-product at `(2048, 1025)` stalls near `10⁻⁶` (`7×10⁻⁷` at 2.5 dB, 13 of 14 errors passing every check), where GLDPC is at `5.7×10⁻⁷` and still falling, every failure detected.

## 2. RM ensemble (n = 128, 256)

The best short-block coding gain measured. Which configuration you run decides whether you also get speed.

- **`32×8`, closest to the limit:**
  - At (128, 64), 98–100% of its errors are ones a maximum-likelihood decoder would also make, so the decoder is effectively ML and its 0.58 dB to the limit belongs to the code ([ML bound](RESULTS.md#code-loss-or-decoder-loss-an-ml-lower-bound-for-rm)). It is 0.60 dB ahead of `SCL8` and 0.14 dB ahead of `ASCL128`.
  - At (256, 163) it is 0.51 dB from the limit and within about 0.1 dB of ML (71–90% of its errors are ML errors), at 19 µs mean and 126 µs p99.9.
- **`8×4`, fast:**
  - At (128, 64) it still beats both polar decoders on distance (0.60 dB) and is 4.3× faster than `SCL8` on average.
  - At (256, 163) it is 0.66 dB from the limit, ahead of `ASCL128` (0.84 dB), and 1.9× faster than `SCL8` on average; `ASCL128` is faster still (2.3 µs against 9.3).
- **Robustness:**
  - Unaffected by a wrong noise estimate: its min-sum arithmetic ignores LLR scale (measured at (128, 64)).
  - ≤ 0.04 dB lost at 5–6-bit input.
  - Pure-noise worst case 35 / 85 µs: 12–15× shorter than `ASCL128`'s, about 2× longer than `SCL8`'s.
  - No allocation once its scratch is warm (`decode_soft_ensemble_checked_into`), with 15 / 31 KB of scratch at `n` = 128 / 256 ([footprint](RESULTS.md#memory-footprint)).
- **Limits:**
  - **No error detection.** An outer CRC-8 catches every error, but costs 0.58 dB at `n = 128` (more than its lead over `ASCL128`) and 0.23 dB at `n = 256` (about its lead).
  - **`n = 512`:** `32×8` is 0.55 dB from the limit, closer than anything else measured at that size (`ASCL128`: 0.86 dB), but it costs 0.14–0.24 ms on average and 1.2–2.2 ms at p99.9, and only 8 of 226 errors are ML errors, so most of the gap is still the decoder's. Use it at 512 only where that latency is acceptable; for fast decoding `n = 256` remains the ceiling.

## 3. `EgCyclic` (n = 255, 1023, 4095)

A clear win over hard-decision BCH where its rates fit ([hard-decision results](RESULTS.md#hard-decision-results-egcyclic-vs-equal-rate-bch)).

- **Error rate:** 1.5–2× lower WER than equal-rate BCH at `n = 255`, and 3.5–24× lower at `n = 1023` and 4095.
- **Speed:** 1.2–2.6× faster than Linux `lib/bch.c` on noisy blocks. The kernel decoder wins on error-free blocks, and at `n = 4095` above 1.25% flipped bits.
- **Footprint:** 104–776 B of tables, no scratch, 0 allocations, integer bit operations only, works without `std`.
- **Detection:** at `n ≥ 1023`, 1 undetected error in 7,715 failures. At `n = 255`, about 25% of failures land on a wrong codeword.
- **Constraint:** three fixed sizes and rates (68.6%, 76.3%, 82.2%).
- **Soft input** ([results](RESULTS.md#soft-decision-results-egcyclic)): `(1023, 781)` reaches WER `10⁻⁴` 0.82 dB from the limit, between 5G polar `SCL8` and `ASCL128` (0.13 dB ahead of the first, 0.05 dB behind the second) and 0.15–0.27 dB ahead of 5G NR LDPC + CRC-16 at the same `(n, k)` (without a CRC, LDPC ties within 0.04 dB but leaves 7–9% of its errors undetected), with clean detection and no noise estimate; 76 µs mean, 1.5 ms worst case. `(255, 175)` is closer to its limit (0.66 dB) but leaves 43% of its errors undetected and accepts 5% of pure noise. `(4095, 3367)` is 1.16 dB away and slow (0.7 ms mean, 11.5 ms worst case).

## Set aside: `Ag3LineCode` (512, 223)

An affine-line LDPC code on the `8 × 8 × 8` cube over `GF(8)`, removed before 0.6.0. It reached 0.89 dB from the limit with a 59 µs p99.9, needed no noise estimate and decoded without allocating, but it had no clear win: `ASCL128` matched its distance at 6× less mean time, GLDPC was 4.6× faster with clean detection (Ag3 left 1.3–3% of failures undetected), and the construction exists only at `n = 512`. Code and data: tag [`ag3-final`](https://github.com/btue113/ECC-HyperCube/tree/ag3-final).

## What these results do not cover

- **Other LDPC codes and decoders.** Only 5G NR LDPC (base graph 2) was measured, with AFF3CT's single-frame layered decoders. WiFi and DVB codes, multi-frame SIMD decoders and hardware LDPC decoders were not.
- **Hardware and RTL.** Every measured runtime here is software. For `HypercubeGldpc`, [`HARDWARE.md`](HARDWARE.md) gives a bit-true fixed-point SISO comparison and a first-order 28 nm area/throughput model grounded in measured iteration counts; no RTL synthesis has been run yet.
- **RM fixed-point decoder.** Only the input was quantized for the RM ensemble; its internal SISO/list arithmetic remains `f64`.
- **One machine, single runs.** Times move by about ±15%; error counts near `10⁻⁴` are small (3–20 per point in the real-time runs), so detection rates there are indicative.

## Next steps, in order

1. **Blind noise-scale estimate for `HypercubeGldpc`: done.** `LlrScaleEstimator` (M2M4 moments; Pauluzzi & Beaulieu, 2000) removes the ±6 dB losses and costs nothing when tracked over recent blocks.
2. **Zero-allocation RM decoding: done.** Profiling showed the allocations came from per-decode working buffers and from the random relabelling matrices (most of the 1,388 at `n = 512`); both now live in `RmScratch`, decisions are bit-identical, and `tests/zero_alloc.rs` guards it.
3. **An LDPC baseline: done.** 5G NR LDPC at every GLDPC `(n, k)`, with and without CRC-16, under two AFF3CT decoders (above).
4. **The GLDPC floor: done.** The stuck bits form many different near-codewords at `n = 512` and `1024`, plus one recurring (12, 4) set at `n = 2048`, and every failure is detected. Single-bit pinning post-processing was removed under the crate's unpatented-techniques policy. An interleaver that breaks the `n = 2048` set remains possible, but it changes the code and would not help the shorter lengths.
5. **Bit-true fixed-point SISO and 28 nm cost model for GLDPC: done.** 6-bit messages + 32-entry LUTs (`Q_acc = 15–17`) keep the all-integer FWHT Hartmann–Rudolph SISO within about `0.05 dB` of `f32` with 0 undetected errors, beating LUT-free `chase-p4` (`+0.19–0.21 dB`) and `minsum` (`+0.35–0.36 dB`). A first-order 28 nm model puts a `(1024, 513)` decoder in the class of 28 nm 5G LDPC decoders at the p99.9 iteration count; RTL synthesis is the open step. See [`HARDWARE.md`](HARDWARE.md).
