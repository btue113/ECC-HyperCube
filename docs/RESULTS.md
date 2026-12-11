# ECC-HyperCube: full results

The [README](../README.md) gives a short tour of each code. This page has the complete measurements, how they were taken, and how to reproduce them. All data is in [`docs/wer/`](wer/); every chart links to an interactive version (hover for exact values, click the legend to hide a curve).

**Contents:** [Learn coding theory on one shape](#learn-coding-theory-on-one-shape) · [Hard-decision results](#hard-decision-results-egcyclic-vs-equal-rate-bch) · [`EgCyclic` with soft input](#soft-decision-results-egcyclic) · [Soft-decision results](#soft-decision-results-vs-5g-construction-polar-codes-in-aff3ct) · [Library tour](#library-tour) · [Tests & benchmarks](#tests--benchmarks) · [Reproduce](#reproduce) · [Prior art](#prior-art) · [How it works](#how-it-works) · [Command-line tool](#build--run)

## Learn coding theory on one shape

This project started in 2013 when visualizing Hamming `(7, 4)` on a 3D cube and generalizing it to higher dimensions independently led back to Reed–Muller codes (1954). Starting from the **hypercube** instead of finite fields or generator matrices is what made every later step click: halving a cube *is* the Plotkin/Polar butterfly, tilting checks into affine lines *is* cyclic `EG(2, 2^s)`, tilting a cube *is* an affine automorphism (`GA(m, 2)`), the smallest subcube *is* the minimum distance behind the ML proof, and grouping `n` bits into small 4- and 5-cubes two different ways *is* Hypercube GLDPC.

Every stage stays in the crate (including the bit-for-bit 2013 decoder) so you can trace 70 years of coding theory on **one geometric object**:

| Stage | Idea on the hypercube | Where to read it |
| :--- | :--- | :--- |
| **1. Encoding & parity (1954)** | Bits sit on cube corners; every parity check is a subcube whose corners XOR to 0 (one 12-line `superset_xor` butterfly) | [`src/hypercube.rs`](../src/hypercube.rs), [`src/cube_code.rs`](../src/cube_code.rs) |
| **2. Hard voting (1954 / 2013)** | Majority vote across parallel subcubes, kept bit-for-bit identical to the original 2013 C++ decoder (checked on 1,080 jobs run through it, `tests/cli.rs`) | `CubeCode::decode` |
| **3. Cyclic affine lines (1966 / 2001)** | Tilt checks into affine lines on `GF(2^s)^2` (`EG(2, 2^s)`): equal votes per corner, one cyclic orbit (64–256 B), single-block bit-slicing + peeling | [`src/eg_cyclic.rs`](../src/eg_cyclic.rs) |
| **4. Soft list decoding (2006)** | Run the same cube-halving butterfly on soft confidences (LLRs), with an `RM(1, d)` FWHT base case | [`src/list_decoder.rs`](../src/list_decoder.rs) |
| **5. Ensemble + ML proof (1991 / 2021)** | Tilt and relabel the cube's corners (`GA(m, 2)`) to decode from multiple angles; the smallest subcube (`d_min`) certifies ML | `ReedMuller::decode_soft_ensemble_checked` |
| **6. Hypercube GLDPC (1976 / 1981)** | Scale to `n = 256–2048` by grouping the bits into small 4- and 5-cubes two different ways (the second through a fixed field-inversion interleaver over `GF(16)` / `GF(32)`) and passing FWHT APPs between the two | [`src/gldpc.rs`](../src/gldpc.rs) |

The visual walkthroughs live in the [blog series](https://tuebui.com/series/error-correction-on-the-hypercube/) *Error correction on the hypercube* (Parts 1–3 published, more coming).

## Hard-decision results: `EgCyclic` vs. equal-rate BCH

[![Word error rate vs. bit flip rate for EgCyclic and bracketing equal-rate BCH codes at n = 255, 1023 and 4095, with the finite-length limit](wer/eg_wer_curves.svg)](https://btue113.github.io/ECC-HyperCube/wer/eg_wer_curves.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/eg_wer_curves.html) (hover for exact values, click the legend to hide a curve). Binary symmetric channel (random flips), single-block decoding, one Apple M3 Pro core. Dashed grey: the finite-length limit for `EgCyclic`'s `(n, k)` on the BSC (normal approximation, Polyanskiy, Poor & Verdú 2010). Data: [`docs/wer/eg_wer.csv`](wer/eg_wer.csv); measure with `scripts/eg_curves.py`, chart with `scripts/charts.py`. BCH WER is exact (`P(errors > t)`, independently cross-checked against AFF3CT's algebraic BCH decoder); BCH timing uses the Linux kernel's own `lib/bch.c` (v6.12, downloaded and built unmodified by [`scripts/linux_bch/run.sh`](../scripts/linux_bch/run.sh); its codes are shortened to whole data bytes, e.g. `(252, 176)`).*

[![Single-thread decode time per block vs. bit flip rate for EgCyclic and bracketing equal-rate BCH codes at n = 255, 1023 and 4095](wer/eg_latency.svg)](https://btue113.github.io/ECC-HyperCube/wer/eg_latency.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/eg_latency.html). Same flip rates as the WER plot, one thread: mean µs per block over a pool of 4,096 noisy blocks, median of 7 runs. Data: [`docs/wer/eg_latency.csv`](wer/eg_latency.csv). Against the faster of the two Linux `lib/bch.c` codes, `EgCyclic` is 1.2–1.5× faster at `n = 255` and 1.7–2.6× faster at `n = 1023` and `4095` wherever its WER is below `10⁻²`; at `n = 4095` its time climbs steeply past 1.25% flips, as more blocks fall through to sequential peeling, and from 1.375% (WER `3.6×10⁻²`) the kernel decoder is faster.*

| Code (rate, shift table) | Flip rate | Equal-rate BCH WER (`t₁` / `t₂`) | **`EgCyclic` WER** | **1-blk `EgCyclic`** | 1-blk Linux `lib/bch.c` (`t₁`) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`EG(2, 16)` (255, 175)**<br>68.6%, 64 B<br>*BCH (179, t=10) / (171, t=11)* | 0.00% | 0% / 0% | **0%** | 1,806 Mbps | **4,513 Mbps** |
| | 1.00% | 6.4×10⁻⁵ / 1.3×10⁻⁵ | **8.5×10⁻⁶** *(17/2M)* | **408 Mbps** | 353 Mbps |
| | 1.50% | 1.8×10⁻³ / 5.5×10⁻⁴ | **3.3×10⁻⁴** | **331 Mbps** | 243 Mbps |
| | 2.00% | 1.5×10⁻² / 5.8×10⁻³ | **3.1×10⁻³** | **261 Mbps** | 187 Mbps |
| | 2.50% | 5.8×10⁻² / 2.8×10⁻² | **1.4×10⁻²** | **201 Mbps** | 147 Mbps |
| **`EG(2, 32)` (1023, 781)**<br>76.3%, 128 B<br>*BCH (788, t=24) / (778, t=25)* | 0.00% | 0% / 0% | **0%** | 3,032 Mbps | **3,564 Mbps** |
| | 1.00% | 6.0×10⁻⁵ / 2.3×10⁻⁵ | **5.0×10⁻⁷** *(1/2M)* | **419 Mbps** | 164 Mbps |
| | 1.50% | 1.4×10⁻² / 7.7×10⁻³ | **6.0×10⁻⁴** | **286 Mbps** | 117 Mbps |
| | 2.00% | 1.8×10⁻¹ / 1.3×10⁻¹ | **2.4×10⁻²** | **111 Mbps** | 76 Mbps |
| **`EG(2, 64)` (4095, 3367)**<br>82.2%, 256 B<br>*BCH (3369, t=61) / (3357, t=62)* | 0.00% | 0% / 0% | **0%** | 3,441 Mbps | **3,618 Mbps** |
| | 1.00% | 1.2×10⁻³ / 7.8×10⁻⁴ | **3.2×10⁻⁵** *(16/500k)* | **210 Mbps** | 85 Mbps |
| | 1.25% | 7.7×10⁻² / 5.9×10⁻² | **6.6×10⁻³** | **104 Mbps** | 61 Mbps |

- **Speed & footprint:** Single-block `EgCyclic::decode_packed` allocates zero heap memory (even on hard blocks) and uses 64–256 B of shift offsets. On noisy blocks it is **1.2–2.6× faster** than the Linux kernel's `lib/bch.c` (table above); the kernel decoder is faster on error-free blocks (one syndrome pass, 0.04–0.93 µs) and at `n = 4095` above 1.25% flips. It is **3.6–36× faster** than AFF3CT's algebraic BCH decoder (`5.7–6.6 µs` at `n = 255`, `48–57 µs` at `n = 1023`, `547–610 µs` at `n = 4095`) and 40–700× faster than AFF3CT's own LDPC decoders on the same EG code (next bullet).
- **Standard-tool reference on the same code:** AFF3CT v3.0.2's LDPC decoders run on the exact `EG(2, 2^s)` parity-check matrices ([`scripts/eg_alist.py`](../scripts/eg_alist.py), [`scripts/aff3ct_eg.sh`](../scripts/aff3ct_eg.sh); data [`docs/wer/aff3ct_eg.csv`](wer/aff3ct_eg.csv)). At `n = 255` its belief propagation (SPA, 50 iterations) reaches 1.0–1.7× lower WER than `EgCyclic` (e.g. `2.1×10⁻⁴` vs. `3.3×10⁻⁴` at 1.5%) at 28–52 µs per block. At `n = 1023` and `4095` `EgCyclic` has the lower WER wherever WER is below about `10⁻²` (`6.0×10⁻⁴` vs. `1.3×10⁻³` at 1.5% and `n = 1023`; `3.2×10⁻⁵` vs. `7.0×10⁻⁴` at 1% and `n = 4095`); at the highest flip rates SPA is slightly lower (`2.0×10⁻²` vs. `2.4×10⁻²` at 2% and `n = 1023`; `8.7×10⁻²` vs. `1.25×10⁻¹` at 1.5% and `n = 4095`). AFF3CT's weighted bit flipping (MWBF) matches `EgCyclic`'s WER at `n ≤ 1023` and falls well behind at `n = 4095`.
- **Failure detection & tradeoffs:** At `n = 1023` and `4095`, the `< 1.25·q` flip cap left only **1 undetected wrong codeword out of 7,715 uncorrectable blocks** (~5.9M blocks decoded); all the others returned `converged = false` with the input unchanged. At `n = 255` (`d_min = 17`), ~25% of bad blocks land on a closer wrong codeword (`converged = true` guarantees a *valid* codeword, not necessarily the sent one past `t = q/2`). Native rates are fixed to `(4^s − 3^s) / (4^s − 1)`, close to `1 − (3/4)^s` (`68.6%`, `76.3%`, `82.2%`).
- **Very low WER, where BCH's guaranteed correction matters:** measured with the standard method of Xiao & Banihashemi (2007): decode random error patterns of each weight `w` (up to 20M per weight), measure the failure rate `f(w)`, and compute `WER(p) = Σ C(n, w) pʷ (1 − p)ⁿ⁻ʷ f(w)` against BCH's exact tail ([`examples/eg_weight.rs`](../examples/eg_weight.rs), [`scripts/eg_lowwer.py`](../scripts/eg_lowwer.py); data [`docs/wer/eg_weight.csv`](wer/eg_weight.csv)). Weights with no observed failure are bounded at `3/N` (95%).
  - `n = 255`: the first failures appear at 9 errors (`f = 5.5×10⁻⁴`, a fifth of them undetected). The lower-rate BCH `(255, 171, t = 11)` overtakes `EgCyclic` below WER `≈ 7×10⁻⁷` (`p ≈ 0.72%`); the higher-rate `(255, 179, t = 10)` only below `≈ 4×10⁻¹⁴`.
  - `n = 1023`: no pattern of 17–21 errors failed in 20M each; the first failures appear at 22 errors (`f = 9.5×10⁻⁷`, none undetected). Even with the 95% bounds, `EgCyclic` stays ahead of the lower-rate BCH `(1023, 778, t = 25)` down to WER `≈ 1×10⁻¹³` and of the higher-rate `(1023, 788, t = 24)` down to `≈ 3×10⁻¹⁵`.
  - `n = 4095`: no pattern of 33–57 errors failed in 4M each; the first failure appeared at 58 errors. The measured rates put `EgCyclic` far ahead at any practical WER, but with only 4M samples per weight the 95% bound supports that claim only down to about `10⁻⁷`.

## Soft-decision results: `EgCyclic`

[![Word error rate vs. Eb/N0 for soft-decision EgCyclic against 5G polar codes, 5G NR LDPC, and Chase-II BCH at n = 255, 1023 and 4095](wer/eg_soft.svg)](https://btue113.github.io/ECC-HyperCube/wer/eg_soft.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/eg_soft.html) (hover for exact values and undetected-error counts, click the legend to hide a curve). BPSK/AWGN on the payload rate `k/n`, about 100 word errors per point, fewer where a word cap stopped the run: the highest Eb/N0 of polar `ASCL128` at `n = 1024` (66), of 5G NR LDPC (75 with CRC-16, 57 without) and `n = 4095` (72 and 4, capped at 400,000 words). Dashed grey: the finite-length limit for each `(n, k)` (normal approximation, Polyanskiy, Poor & Verdú 2010). Dotted: WER `10⁻⁴`. Data: [`eg_soft_wer.csv`](wer/eg_soft_wer.csv), [`eg_soft_polar.csv`](wer/eg_soft_polar.csv), [`eg_soft_nr_ldpc.csv`](wer/eg_soft_nr_ldpc.csv), [`eg_soft_bch_chase.csv`](wer/eg_soft_bch_chase.csv); chart with `scripts/charts.py`.*

`EgCyclic::decode_soft` (and the zero-allocation `decode_soft_into`) decodes the same three codes from LLRs. Every affine line is a single parity check, so this is classical flooding normalized min-sum on the EG-LDPC graph (Kou, Lin & Fossorier 2001; Chen & Fossorier 2002): scale 3/8, posteriors damped by 0.75, integer `i16`/`i32` arithmetic after scaling each block by its median |LLR|, at most 50 iterations.

| Code | Eb/N0 at WER `10⁻⁴` | Gap to the limit | Polar `SCL8` / `ASCL128` + CRC-11 (AFF3CT, `n` = 256 / 1024) | Undetected errors | Pure noise accepted | Mean / p99.9 near `10⁻⁴` | Worst case (pure noise, p99.9) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `EG(2, 16)` (255, 175) | **3.63 dB** | 0.66 dB | ≈4.0 / ≈3.9 dB (beyond the measured points) | 140 of 326 | 254 of 5,000 (5.1%) | 9.2 / 23 µs | 217 µs |
| `EG(2, 32)` (1023, 781) | **3.52 dB** | 0.82 dB | 3.65 / 3.47 dB | 0 of 615 | 0 of 3,000 | 76 / 251 µs | 1.5 ms |
| `EG(2, 64)` (4095, 3367) | ≈3.92 dB (72 and 4 errors at 3.9 and 4.0 dB) | 1.16 dB | — (5G polar stops at 1024) | 0 of 180 | 0 of 1,000 | 705 / 3,216 µs | 11.5 ms |

- **`(1023, 781)` is the one to use:** 0.13 dB ahead of `SCL8` at the same rate, within 0.05 dB of `ASCL128`, 0.15 dB ahead of 5G NR LDPC + CRC-16 (below), and the only one of the three with clean detection: no wrong answer and no noise block passed as valid, with no CRC (at rate 1/2, `ASCL128` + CRC-11 passed 36% of its wrong answers and 6.5% of pure noise; [Real-time behaviour](#real-time-behaviour)). It is a high-rate code (76.3%); nothing else in this library covers that rate.
- **`(255, 175)` beats both polar decoders by 0.25 dB or more but cannot detect its own errors** (`d_min = 17`): 43% of its errors converge to a wrong codeword, and it accepts 5% of pure-noise blocks. Use it only behind a CRC.
- **Soft BCH is far behind:** Chase-II on the bracketing BCH codes, at 4.0 dB with `p = 6` (64 test patterns), still fails 1.9–2.4% of blocks at `n = 255` and 26–34% at `n = 1023` ([`eg_soft_bch_chase.csv`](wer/eg_soft_bch_chase.csv)).
- **The iteration cap is a dial:** at `(1023, 781)`, 20 iterations instead of 50 reaches `10⁻⁴` about 0.08 dB later (`2.5×10⁻⁴` against `1.3×10⁻⁴` at 3.5 dB). Pure noise always runs the full cap, so its worst case scales with it: about 2.5× shorter at 20 (estimated from the 50-iteration time, not measured).
- **No noise estimate needed:** scaling every LLR by the same factor makes no measurable difference (±6 dB tested; powers of two give bit-identical output), and one huge or infinite LLR, such as a known or shortened bit, is clamped instead of drowning out the others.
- **Footprint:** the same 104 / 264 / 776 B of tables, plus a caller-owned `EgSoftScratch` of 11 / 60 / 368 KB (computed from its buffers: `28n + n·q` bytes, mostly one sign per line–point edge), and no allocation when warm (`tests/zero_alloc.rs`).

**Against 5G NR LDPC at the same `(n, k)`.** The 5G code for 781 payload bits in 1,023 channel bits (base graph 1, `Z = 36`; with CRC-16, 797 bits, `Z = 40`), built by `scripts/nr_ldpc.py` and decoded by [`examples/nr_ldpc_check.rs`](../examples/nr_ldpc_check.rs): random payloads, a real TS 38.212 CRC-16 inside the 1,023 bits, row-layered decoders. The factors were re-tuned at 3.25 dB at this rate (offset 0.25 / 0.5 / 0.75, normalized 0.75 / 0.8125 / 0.875); the best are the same as at rate 1/2. Eb/N0 at WER `10⁻⁴`, about 100 errors per point:

| Decoder | Eb/N0 at `10⁻⁴` | `EgCyclic` ahead by | Undetected errors |
| :--- | :---: | :---: | :--- |
| **`EgCyclic` `decode_soft`, 50 it., no CRC** | **3.52 dB** | — | 0 of 615 |
| LDPC offset min-sum 0.5, 50 it. + CRC-16 | 3.67 dB | 0.15 dB | 0 of 275 |
| LDPC sum-product, 50 it. + CRC-16 | 3.72 dB | 0.20 dB | 0 of 293 |
| LDPC normalized min-sum 0.8125, 50 it. + CRC-16 | 3.72 dB | 0.20 dB | 0 of 285 |
| LDPC normalized min-sum 0.75, 20 it. + CRC-16 | 3.79 dB | 0.27 dB | 0 of 300 |
| LDPC sum-product, 50 it., no CRC | 3.49 dB | −0.03 dB | 22 of 300 |
| LDPC offset min-sum 0.5, 50 it., no CRC | 3.48 dB | −0.04 dB | 22 of 257 |

- **At equal detection `EgCyclic` is 0.15–0.27 dB ahead.** LDPC needs the CRC to match its detection, and the CRC's 16 bits come out of the same 1,023; that rate loss outweighs LDPC's slightly better decoding. This is the reverse of GLDPC at rate 1/2, where a tuned LDPC min-sum is 0.14 dB ahead at `n = 1024` ([below](#independent-check-at-equal-detection)).
- **Without a CRC LDPC ties within 0.04 dB, but 7–9% of its errors pass its parity checks** (18% at 3.75 dB with offset min-sum); `EgCyclic` passed none.
- **Not measured:** LDPC decode time (`nr_ldpc_check` does not time its decoder; at about 4 layered iterations near `10⁻⁴` against `EgCyclic`'s 2.5, but with 3–4 checks per bit against 32, LDPC does much less work per block), and either code's error floor below about `10⁻⁵`. 5G LDPC is built for flexible rates and retransmission, not tuned for this one point.

Data: [`eg_soft_nr_ldpc.csv`](wer/eg_soft_nr_ldpc.csv) (`python3 scripts/nr_ldpc.py 1023 797`, then `cargo run --release --example nr_ldpc_check -- 1023 781 16 oms:0.5:50 3.5,3.75,4.0 6000000 100`, and likewise for the other rows; `0` instead of `16` and the `nr_1023_781` code for no CRC).

WER: [`eg_soft_wer.csv`](wer/eg_soft_wer.csv) (`cargo run --release --example wer -- eg <s> <max_iters> <Eb/N0 list> [max_words] [max_errs]`, 8 threads, 100 errors per point except at `n = 4095`, capped at 400,000 words). Polar: [`eg_soft_polar.csv`](wer/eg_soft_polar.csv), AFF3CT v3.0.2 with the same command line as the rate-1/2 comparison below (`-K` = payload + 11, 5G construction); polar `n` is 256 / 1024 against `EgCyclic`'s 255 / 1023. Timing: [`eg_soft_realtime.csv`](wer/eg_soft_realtime.csv) (`REALTIME_REPEATS=6 cargo run --release --example realtime eg`), one thread, smallest of 6 repeats. The detection counts combine the WER runs and the realtime run. Limits: normal approximation for each `(n, k)` (`scripts/normal_approx.py`).

## Soft-decision results: vs. 5G-construction polar codes in AFF3CT

[![Word error rate vs. Eb/N0 for the RM ensemble, Hypercube GLDPC and 5G polar SCL8 / ASCL128 at n = 128, 256, 512, 1024 and 2048, with the finite-length limit](wer/wer_curves.svg)](https://btue113.github.io/ECC-HyperCube/wer/wer_curves.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/wer_curves.html) (hover for exact values, click the legend to hide a curve). Same setup as the tables below. Dashed grey: the finite-length limit (normal approximation) for each panel's `(n, k)`. Data: [`docs/wer/wer.csv`](wer/wer.csv); measure with `scripts/wer_curves.py`, chart with `scripts/charts.py`.*

[![Single-thread decode time per word vs. Eb/N0 for the RM ensemble, Hypercube GLDPC and 5G polar SCL8 / ASCL128 at n = 128, 256, 512, 1024 and 2048](wer/latency_curves.svg)](https://btue113.github.io/ECC-HyperCube/wer/latency_curves.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/latency_curves.html). Same points as the WER plot, timed on one thread with each word timed on its own: mean pure-decode µs per word (polar: AFF3CT `decode_siho` alone), the smallest of 3 runs over the same words. Data: [`docs/wer/latency.csv`](wer/latency.csv); measure with `scripts/wer_curves.py measure-latency`. SCL8 costs the same at every Eb/N0; the RM ensemble, GLDPC and ASCL128 all speed up as the channel improves, because they stop early on easy words. ASCL128 has the lowest average except at the lowest Eb/N0, where its full `L = 128` fallback runs often; GLDPC beats SCL8 from 1.75 dB (`n = 1024`) and 2.0 dB (`n = 512`) up.*

[![Single-thread p99.9 decode time per word vs. Eb/N0 for the RM ensemble, Hypercube GLDPC and 5G polar SCL8 / ASCL128 at n = 128, 256, 512, 1024 and 2048](wer/latency_p999.svg)](https://btue113.github.io/ECC-HyperCube/wer/latency_p999.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/latency_p999.html). The same words, p99.9: 1 word in 1,000 takes longer. The mean hides the slow words of the decoders that stop early. `SCL8`'s p99.9 stays within 1.8× of its mean. For GLDPC and ASCL128 the slowest 0.1% are mostly the failures, which run the full budget (50 iterations, or all 128 paths), so their p99.9 jumps once WER rises above about `10⁻³`: GLDPC to 0.13–0.54 ms, ASCL128 to 0.4–5.8 ms. Near WER `10⁻⁴` GLDPC is still 1.3–2.7× faster than `SCL8` at p99.9, while the RM `8×4` ensemble is 1.6–3.3× slower at `n ≤ 256`. The worst case, on pure noise, is in the [real-time comparison](#real-time-behaviour).*

### Quick guide: which decoder to pick

| Block length | Use | WER vs. `SCL8` | Speed vs. software `SCL8` | Error detection |
| :--- | :--- | :--- | :--- | :--- |
| **`n ≤ 256`** | **RM Ensemble** (`8×4` / `32×8`) | **−0.41 to −0.58 dB** (`8×4`) / **−0.56 to −0.69 dB** (`32×8`) vs. `CRC-11` | **1.9–4.3× faster** (`8×4`) / `3.4×` faster to `2.5×` slower (`32×8`) | None |
| **`n = 512`** | **RM Ensemble** *(best WER)* | **−0.52 dB** vs. `CRC-11` (`−0.32 dB` vs. `ASCL128`) | `7.5–7.7×` slower (`32×8`) | None |
| **`n = 512`** | **Hypercube GLDPC** *(speed/detection)* | **−0.03 to −0.13 dB** vs. `CRC-24`; `+0.15` to `+0.27 dB` vs. `CRC-11` | **5.0–6.3× faster** | Built-in |
| **`n ≥ 1024`** | **Hypercube GLDPC** | `+0.03` to `+0.12 dB` vs. `CRC-11` | **3.1–3.9× faster** | Built-in |

*Speeds are single-thread mean decode times against software `SCL8` + CRC-11 at the same `(n, k)` ([`h2h_timing.csv`](wer/h2h_timing.csv), [`pareto.csv`](wer/pareto.csv)). For p99.9 and the worst case, see [Cost against distance to the limit](#cost-against-distance-to-the-limit) and [Real-time behaviour](#real-time-behaviour).*

### Head-to-head at WER = 10⁻⁴

*BPSK/AWGN, random codewords, `Eb/N0` on payload rate `k/n`, error rates simulated on 8 threads on an Apple M3 Pro. **Times are single-thread:** each row's decoder at its `Eb/N0`, one word at a time on one core, mean of the smallest of 3 runs; software `SCL8` + CRC-11 timed the same way at the same `(n, k)` and `Eb/N0` (its cost does not depend on `Eb/N0`). Data: [`h2h_timing.csv`](wer/h2h_timing.csv), from [`scripts/h2h_timing.py`](../scripts/h2h_timing.py). Polar baselines: [AFF3CT](https://aff3ct.github.io/) v3.0.2 (`--enc-fb-gen-method 5G`, `--sim-stats` `decode_siho` pure decode only; CRC-24 appended, not distributed). Negative dB = `ecc-hypercube` better. Each point has about 100 word errors, so dB values are good to about ±0.05. `†` = extrapolated `0.2–0.3 dB`. **Gap to bound** = distance from the normal approximation (Polyanskiy, Poor & Verdú, 2010) for BPSK/AWGN at the same `(n, k)` and WER `10⁻⁴`, the best any code of that size can roughly do ([`scripts/normal_approx.py`](../scripts/normal_approx.py)).*

#### RM Automorphism Ensemble

| Code | Setting | `Eb/N0` | Gap to bound | vs. `SCL8` (`CRC-11`) | Pure decode | vs. software `SCL8` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `(128, 64)` | `8×4` | **3.51 dB** | 0.59 dB | **−0.58 dB** | 2.2 µs | **`4.3×` faster** (`9.7 µs`) |
| `(256, 93)` | `32×8` | **2.41 dB** | 0.37 dB | **−0.69 dB** | 41 µs | `2.5×` slower (`16.3 µs`) |
| `(256, 163)` | `32×8` | **3.24 dB** | 0.51 dB | **−0.57 dB** | 19 µs | `1.05×` slower (`17.9 µs`) |
| `(512, 256)` | `32×8` | **2.28 dB** | 0.55 dB | **−0.52 dB** | 241 µs | `7.5×` slower (`32.3 µs`) |
| `(1024, 386)` | `32×8` | 2.35 dB | 1.39 dB | `+0.23 dB` | 856 µs | `17×` slower (`51 µs`) |

These rows, and every RM number, chart and timing in this document, are 0.8 with its default feedback tilts; 0.7's values are in the table below.

#### Tilt schedules (0.8)

0.8 makes two changes to the ensemble. **Feedback tilts** (`TiltSchedule::Adaptive`, the default): from `n = 256` up, each copy after the first pins its top two folding directions to the steps that pair up corners where earlier copies' answers disagreed with each other or with the hard decisions (the peaks of their XOR autocorrelation, two Walsh–Hadamard transforms), and needs five agreeing copies to stop early, because such copies are correlated. **Agreement rule:** with random tilts, a top-level ensemble (`n ≤ 256`) needs four agreeing copies instead of three. `TiltSchedule::Random` keeps 0.7's tilts; below `n = 256` the two schedules are identical.

`Eb/N0` at WER `10⁻⁴`, interpolated between the two simulated points around it (100 errors each, except where noted; about ±0.05 dB):

| Code | Setting | 0.7 | 0.8 `Random` | 0.8 `Adaptive` (default) | Gap to bound, `Adaptive` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `(128, 64)` | `8×4` | 3.50 dB | 3.51 dB | (same as `Random`) | 0.59 dB |
| `(256, 93)` | `32×8` | 2.49 dB | 2.43 dB | 2.41 dB | 0.37 dB |
| `(256, 163)` | `32×8` | 3.32 dB | 3.24 dB | 3.24 dB | 0.51 dB |
| `(512, 256)` | `32×8` | 2.48 dB | 2.46 dB | **2.28 dB** (46 errors at the upper point) | 0.55 dB |
| `(1024, 386)` | `32×8` | 2.71 dB | 2.67 dB | **2.35 dB** (29 errors at the upper point) | 1.39 dB |

- **At `n = 256` with `32×8` the schedules tie:** the 0.06–0.08 dB gained over 0.7 comes from the agreement rule, which halves the decoder's own errors there (96 → 46 at `(256, 163)` 3 dB).
- **From `n = 512` up feedback tilts gain 0.18–0.32 dB**, and at `(1024, 386)` take about half the time: 358 against 11 word errors at 2.5 dB on the same 560,000 blocks, at 0.69 against 1.26 ms mean single-thread decode (p99.9 3.9 against 13 ms).
- **With small ensembles the gain is larger.** Word errors on the same blocks, `Random` → `Adaptive`: `(256, 163)` `8×1` 3.5 dB 3,645 → 566 (1.5× the time; `Random` with 10 copies still made 2,236), `(512, 256)` `8×1` 3 dB 588 → 9, `(1024, 386)` `8×1` 3 dB 7,750 → 595.
- Simulated with `examples/wer.rs` (`RM_TILTS=random` for the old schedule) on 8 threads; the same-block comparisons use a separate paired harness.

#### Hypercube GLDPC (`RM(2, 4)` / `RM(3, 5)`, exact component APP via Hartmann–Rudolph FWHT, `f32`, 50 iters)

| Code | `Eb/N0` | Gap to bound | vs. `SCL8` (`CRC-24`) | vs. `SCL8` (`CRC-11`) | Pure decode | vs. software `SCL8` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `(256, 97)` | **3.49 dB** | 1.44 dB | **−0.23 dB†** | — | **2.1 µs** | **7.7× faster** (`15.9 µs`) |
| `(512, 193)` | **2.79 dB** | 1.35 dB | **−0.03 dB** | `+0.27 dB` | **6.1 µs** | **5.0× faster** (`30.5 µs`) |
| `(512, 257)` | **2.95 dB** | 1.21 dB | **−0.13 dB** | `+0.15 dB` | **5.0 µs** | **6.3× faster** (`31.4 µs`) |
| `(1024, 385)` | **2.28 dB** | 1.32 dB | — | `+0.12 dB` | **17 µs** | **3.1× faster** (`52 µs`) |
| `(1024, 513)` | **2.46 dB** | 1.14 dB | — | `+0.03 dB` | **15 µs** | **3.9× faster** (`58 µs`) |

- **`n = 2048` (outside 5G tables; AFF3CT uses the Gaussian-approximation construction):** GLDPC `(2048, 1025)` hits WER `10⁻⁴` at **2.08 dB** (1.07 dB from the bound), slightly ahead of `SCL8` + CRC-11 (2.11 dB) and 0.06 dB behind `ASCL128` (2.02 dB), from the chart's data ([`wer.csv`](wer/wer.csv)). On one thread at 2.0 dB GLDPC takes 44 µs per word, against 110 µs for `SCL8` and 14 µs for `ASCL128` ([`latency.csv`](wer/latency.csv)); an earlier run put `SCL32` at 1.99 dB (its time was not re-measured on one thread).
- **Distance to the bound:** the RM ensemble sits 0.37–0.59 dB from the normal approximation up to `n = 512`, but 1.39 dB at `(1024, 386)`, where the `32×8` ensemble falls well short. GLDPC sits 1.1–1.4 dB away, shrinking as `n` grows; the polar decoders at `n = 2048` are about 1.0 dB away. These gaps are the yardstick for the LDPC comparisons still to come.
- **Worst-case latency (GLDPC):** on pure noise, every block runs all 50 iterations: 163 / 303 / 615 µs at p99.9 for `n` = 512 / 1024 / 2048, against 1.9 / 3.4 / 7.5 ms for `ASCL128`'s full `L = 128` fallback ([Real-time behaviour](#real-time-behaviour)).
- The GLDPC rows were measured with the earlier XorShift interleaver; re-measured with the current field-inversion interleaver, the points agree within noise (e.g. `(1024, 513)`: `5.0×10⁻⁵` at 2.5 dB; `(512, 257)`: `6.5×10⁻⁵` at 3.0 dB; [`docs/wer/wer.csv`](wer/wer.csv)).
- **Where AFF3CT still wins:** `ASCL128` finishes most frames in a cheap first pass, making its *average* pure decode **1.3–2.8× faster** than GLDPC on one thread (3.9 / 7.3 / 15 µs against 5.0 / 15 / 41 µs at `n` = 512 / 1024 / 2048, [`pareto.csv`](wer/pareto.csv)) and **0.05–0.60 dB** better on WER (`10⁻⁴`). AFF3CT's software `SCL8` is not its fastest path and hardware `SCL8` is far faster. The RM ensemble has no built-in error detection and a long worst-case tail when uncertified.

#### Set aside: `Ag3LineCode` (512, 223)

An affine-line LDPC code (9 directions of 8-point lines on the `8 × 8 × 8` cube over `GF(8)`, flooding normalized + offset min-sum) was part of the crate until version 0.6.0 was prepared, and was removed before release. It reached WER `10⁻⁴` 0.89 dB from the limit at 22.7 µs mean and 59 µs p99.9 per word, needed no noise estimate (≤ 0.10 dB under ±6 dB mismatch), and decoded without allocating, but it had no clear win: `ASCL128` matched its gap at 6× less mean time, GLDPC decoded 4.6× faster with clean detection (Ag3 left 1.3–3% of failures undetected), and the construction exists only at `n = 512`. Code, data and charts are at the git tag [`ag3-final`](https://github.com/btue113/ECC-HyperCube/tree/ag3-final).

## Soft-decision results: vs. 5G NR LDPC

At `n` = 512–2048 the codes deployed for data are LDPC, so `HypercubeGldpc` is also measured against the 5G NR LDPC codes at exactly its `(n, k)`, built per 3GPP TS 38.212 and decoded by [AFF3CT](https://aff3ct.github.io/) v3.0.2.

[![Word error rate of Hypercube GLDPC and 5G NR LDPC with layered sum-product and min-sum decoders, with and without CRC-16, at six (n, k)](wer/nr_ldpc.svg)](https://btue113.github.io/ECC-HyperCube/wer/nr_ldpc.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/nr_ldpc.html). The 5G NR code for each `(n, k)`: base graph 2, the smallest lifting size `Z` with `Kb·Z ≥ k`, filler bits, the first `2Z` systematic bits punctured, and `n` bits taken from the circular buffer (redundancy version 0), written as one parity-check matrix by [`scripts/nr_ldpc.py`](../scripts/nr_ldpc.py). The script downloads TS 38.212 from the 3GPP archive at run time and checks that every code has dimension exactly `k`. Decoders: AFF3CT's layered sum-product (50 iterations) and layered normalized min-sum (factor 0.75, 20 iterations, the kind 5G hardware runs), one frame at a time, through [`scripts/aff3ct_ldpc`](../scripts/aff3ct_ldpc/main.cpp), which agrees with AFF3CT's own simulator on its WiMAX (576, 288) code within noise. All-zero codewords (exact for these symmetric decoders), ~100 errors per point. Data: [`nr_ldpc.csv`](wer/nr_ldpc.csv), [`nr_ldpc_timing.csv`](wer/nr_ldpc_timing.csv).*

An LDPC syndrome check passes some wrong codewords as valid: here 0.2–6.6% of min-sum errors and 3–22% of sum-product errors. GLDPC passed none: 0 in 1.17×10⁹ words in the floor runs, and 0 in 600,000 failures at WER `10⁻⁴` ([below](#undetected-errors-gldpc)). 5G therefore attaches a CRC, CRC-16 at these sizes, which costs payload. So LDPC is shown both ways: carrying the payload alone, and carrying the payload plus CRC-16 inside the same `n`. A CRC of 16 bits lets through about 1 in 65,000 of the wrong codewords that reach it, so the CRC rows have no undetected errors to speak of.

**Eb/N0 that GLDPC needs at WER `10⁻⁴` minus what 5G NR LDPC needs** (positive: LDPC is better; ±0.05 dB is noise):

| `(n, k)` | GLDPC at `10⁻⁴` | vs. min-sum | vs. min-sum + CRC-16 | vs. sum-product | vs. sum-product + CRC-16 |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `(256, 97)` | 3.50 dB | +0.01 | **−0.65** | +0.32 | **−0.40** |
| `(512, 193)` | 2.79 dB | +0.04 | **−0.26** | +0.35 | +0.01 |
| `(512, 257)` | 2.95 dB | +0.08 | **−0.26** | +0.25 | −0.05 |
| `(1024, 385)` | 2.29 dB | +0.06 | **−0.12** | +0.41 | +0.27 |
| `(1024, 513)` | 2.44 dB | +0.08 | **−0.10** | +0.33 | +0.15 |
| `(2048, 1025)` | 2.08 dB | +0.16 | +0.05 | +0.45 | +0.37 |

**Decode time per frame at each decoder's own WER `10⁻⁴` point, mean / p99.9, one frame at a time on one core:**

| `(n, k)` | GLDPC | LDPC min-sum | LDPC min-sum + CRC-16 | LDPC sum-product |
| :--- | :---: | :---: | :---: | :---: |
| `(256, 97)` | **2.1 / 6.5 µs** | 6.0 / 13 µs | 6.0 / 13 µs | 53 / 149 µs |
| `(512, 193)` | **6.0 / 20 µs** | 16 / 35 µs | 21 / 48 µs | 135 / 322 µs |
| `(512, 257)` | **4.9 / 16 µs** | 15 / 34 µs | 20 / 46 µs | 122 / 272 µs |
| `(1024, 385)` | **17 / 44 µs** | 42 / 97 µs | 39 / 78 µs | 320 / 637 µs |
| `(1024, 513)` | **15 / 46 µs** | 38 / 80 µs | 38 / 74 µs | 305 / 680 µs |
| `(2048, 1025)` | **41 / 107 µs** | 105 / 216 µs | 141 / 284 µs | 761 / 1,579 µs |

- **Against min-sum + CRC-16 as configured here (factor 0.75, 20 iterations), GLDPC is better or even at every size:** 0.10–0.26 dB ahead at `n` = 512–1024, 0.65 dB at `(256, 97)` where the CRC is a large share of the payload, and even at `n = 2048` (0.05 dB). It is 2.3–4.1× faster on average and 1.6–2.9× at p99.9, and needs no CRC. **A tuned min-sum changes this at `n ≥ 1024`:** see [the independent check](#independent-check-at-equal-detection) below.
- **Against LDPC's best decoder (sum-product + CRC-16), GLDPC is behind at `n ≥ 1024`** by 0.15–0.37 dB, even at `n = 512`, and ahead at `(256, 97)`. That decoder takes 52–774 µs per frame in AFF3CT, 19–25× GLDPC's time.
- **Without a CRC, LDPC is better everywhere:** by 0.01–0.16 dB with min-sum and 0.25–0.45 dB with sum-product, while passing up to 22% of its errors as valid. If an application tolerates undetected errors, or has its own outer check, LDPC wins on error rate.
- **Worst case (pure noise, every iteration):** LDPC min-sum stops at 20 iterations (44–329 µs), GLDPC runs 50 (139–560 µs at `n` = 512–2048), so min-sum has the shorter worst case. No pure-noise frame came out as a codeword: LDPC 0 of 2,000 per code, GLDPC 0 of 10,000.
- **At low error rates the order turns.** LDPC sum-product at `(2048, 1025)` stops improving near `10⁻⁶`: 14 errors in 2×10⁷ words at 2.5 dB (`7×10⁻⁷`), 13 of them wrong codewords that pass every check, the mark of low-weight codewords ([`nr_ldpc_floor.csv`](wer/nr_ldpc_floor.csv); the punctured columns were checked to be independent, so these are real codewords, not an artifact of puncturing). GLDPC at the same Eb/N0 is at `5.7×10⁻⁷` and still falling (`1.7×10⁻⁷` at 2.75 dB), every failure detected. Below about `10⁻⁶` GLDPC is as good or better, and its failures stay visible.
- **These are AFF3CT's single-frame decoders, in software.** AFF3CT is faster when it decodes several frames at once with SIMD, which the single-block rule here leaves out, and hardware LDPC decoders are faster still by orders of magnitude. Read the times as algorithms compared in software on one core.

### Independent check at equal detection

The AFF3CT runs above use all-zero codewords and model the CRC-16 only by its rate. To check them, and to give LDPC a tuned decoder, [`examples/nr_ldpc_check.rs`](../examples/nr_ldpc_check.rs) simulates the same 5G NR codes independently: random payloads, a real TS 38.212 CRC-16 (`D^16 + D^12 + D^5 + 1`) attached and checked, systematic encoding, and row-layered decoders written from scratch (sum-product, normalized and offset min-sum in `f32`, and integer min-sum with 6-bit channel values and messages and 8-bit posteriors). A frame is accepted when its CRC passes; a wrong accepted payload is undetected. It agrees with AFF3CT within noise where both run (`(1024, 513)` without CRC: min-sum 0.75/20 at 2.25 dB `1.8×10⁻⁴` vs `2.0×10⁻⁴`, sum-product at 2.0 dB `2.46×10⁻⁴` vs `2.49×10⁻⁴`).

A sweep at `(1024, 513)` + CRC-16, 50 iterations, picked the best factors: normalized min-sum 0.8125 (0.625–0.875 tried) and offset min-sum 0.5 (0.25–1.0 tried, in LLR units). **Eb/N0 that GLDPC needs at WER `10⁻⁴` minus what LDPC + real CRC-16 needs** (positive: LDPC is better):

| `(n, k)` | GLDPC | offset min-sum 0.5, 50 it. | normalized 0.8125, 50 it. | normalized 0.75, 20 it. | sum-product, 50 it. |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `(256, 97)` | 3.50 dB | −0.40 | −0.47 | −0.61 | −0.40 |
| `(512, 193)` | 2.79 dB | −0.05 | −0.11 | −0.26 | +0.02 |
| `(512, 257)` | 2.95 dB | −0.09 | −0.17 | −0.26 | −0.07 |
| `(1024, 385)` | 2.29 dB | **+0.19** | +0.08 | −0.05 | +0.25 |
| `(1024, 513)` | 2.44 dB | **+0.14** | +0.06 | −0.05 | +0.16 |
| `(2048, 1025)` | 2.08 dB | **+0.26** | +0.09 | +0.09 | +0.37 |

*About 100 errors per point, 12,378 LDPC failures in all, **0 undetected**. The `(256, 97)` crossings and the 0.75/20 one at `(512, 193)` come from points at 3.25–4.25 dB added after the first pass. Data: [`nr_ldpc_check.csv`](wer/nr_ldpc_check.csv).*

- **The AFF3CT baseline holds.** With a real CRC, sum-product lands within 0.05 dB of the AFF3CT numbers at every size, and min-sum 0.75/20 within about 0.05 dB (slightly better than the modelled CRC).
- **A tuned min-sum beats GLDPC at `n ≥ 1024`.** Offset min-sum with offset 0.5 and up to 50 iterations, a standard decoder of the class 5G hardware runs, is 0.14–0.26 dB ahead at equal detection, nearly as good as sum-product. Near WER `10⁻⁴` it averages about 5.5 layered iterations at `n = 1024` and 7 at `n = 2048`, slightly fewer than the 0.75/20 decoder at the same Eb/N0, so its mean decode time should be similar (not timed); its worst case is 50 iterations instead of 20.
- **GLDPC still wins at `n ≤ 512`:** by 0.40 dB at `(256, 97)` against every LDPC decoder, and by 0.05–0.09 dB against offset min-sum at `n = 512` (even with sum-product at `(512, 193)`).
- **Fixed point against fixed point at `(1024, 513)`:** integer offset min-sum (6-bit messages, step 0.5) needs 2.33 dB, 0.03 dB more than in `f32`; GLDPC's integer decoder needs 2.49–2.52 dB ([`HARDWARE.md`](HARDWARE.md)). LDPC's lead grows to 0.16–0.18 dB. A step of 0.25 (range ±7.75) costs LDPC another 0.07 dB.
- **What GLDPC keeps at `n ≥ 1024`:** detection without spending 16 bits on a CRC (already counted in the table, since the LDPC frames carry the CRC inside `n`), about half the iterations, and the absence of a low-weight-codeword floor (above). It does not keep a waterfall advantage.

## Real-time behaviour

Hardware and real-time receivers are sized for the slowest block, not the average one, and a decoder that returns a wrong answer silently costs more than one that says it failed. So every decoder, including AFF3CT's 5G polar decoders, is also measured on tail latency, worst case and error detection, one block at a time on one thread, each near its own WER `10⁻⁴`.

[![Decode time per block, mean, p99 and p99.9, near WER 10⁻⁴ and on pure noise, for the RM ensemble, Hypercube GLDPC and 5G polar SCL8 and ASCL128 with CRC-11](wer/realtime.svg)](https://btue113.github.io/ECC-HyperCube/wer/realtime.html)

| Decoder | `n` | Mean near `10⁻⁴` | p99.9 near `10⁻⁴` | Worst case (pure noise, p99.9) | Wrong answers that passed as valid | Pure noise accepted as valid | Work per block |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| RM ensemble `8×4` (`16×4` at 512) | 128 / 256 / 512 | 2.2 / 8.7 / 140 µs | 22 / 70 / 1,184 µs | 35 / 85 / 3,643 µs | all (30 of 30) | always | Data-dependent: list sorting, early stops |
| `HypercubeGldpc`, rate 1/2 | 512 / 1024 / 2048 | 5.0 / 15 / 41 µs | 17 / 46 / 110 µs | 163 / 303 / 615 µs | 0 of 40 (0 in about 30M words above) | 0 of 10,000 | Fixed per iteration, at most 50 |
| Polar `SCL8` + CRC-11 | 128 / 256 / 512 / 1024 / 2048 | 9.7 / 18 / 31 / 58 / 113 µs | 17 / 26 / 46 / 83 / 166 µs | 19 / 35 / 53 / 100 / 201 µs | 1 of 55 | 36 of 12,000 (0.3%) | Fixed: always 8 paths |
| Polar `ASCL128` + CRC-11 | 128 / 256 / 512 / 1024 / 2048 | 1.4 / 2.3 / 3.9 / 7.4 / 14 µs | 27 / 39 / 70 / 66 / 125 µs | 0.54 / 1.0 / 1.9 / 3.4 / 7.5 ms | 17 of 47 (36%) | 777 of 12,000 (6.5%) | Data-dependent: 1 path, doubled up to 128 until the CRC passes |

**These are software times, not hardware times.** Every decoder here, polar included, runs as software on one CPU core. Hardware polar list decoders are about two orders of magnitude faster than the software `SCL8` above (published ASICs: roughly 0.15–0.5 µs per 1024-bit block at `L = 8`), and no hardware version of the `ecc-hypercube` decoders exists. Read the times as a comparison of algorithms in software and of how each one's worst case scales; the detection and noise-acceptance columns hold on any platform.

- **Fastest on average: `ASCL128`,** at every size. But its worst case is a full 128-path decode, 0.5–7.5 ms and growing with `n`, and checking up to 255 candidates against an 11-bit CRC wears the CRC out: about a third of its wrong answers passed as valid, and it accepted 6.5% of pure-noise blocks.
- **Shortest worst case: `SCL8`,** at every size. It always does the same work, so its worst case is within 1.7–2.0× of its mean, which is why hardware decoders use a fixed list. Its CRC is used 8 times per block, so it still accepts 0.3% of pure noise.
- **`HypercubeGldpc`:** 2.8–6.3× faster than `SCL8` on average at about the same error rate (within 0.15 dB), with a worst case 3.0–3.1× `SCL8`'s and the only clean detection record here: no wrong answer and no noise block passed as valid, with no CRC.
- **RM ensemble at `n ≤ 256`:** the best error rate measured, a worst case between `SCL8`'s and `ASCL128`'s (35 and 85 µs), and no detection. At `n = 512` its worst case is about 3.6 ms.
- **The iteration cap is a dial:** capping GLDPC at 20 iterations instead of 50 cuts the worst case about 2.5× (about 105 µs at `n = 1024`) and roughly doubles the word error rate at a fixed Eb/N0 (`(1024, 513)` at 2.5 dB: `1.1×10⁻⁴` instead of `5.5×10⁻⁵`). Pass it as `max_iters`.
- **An outer CRC gives the RM ensemble detection, at the price of its rate:** with the CRC inside the message and checked on the output, every error was caught with CRC-8 or longer, but reaching WER `10⁻⁴` took 0.58 dB more at `(128, 64)` (CRC-8), 0.23 dB more at `(256, 163)` (CRC-8) and about 0.21 dB more at `(512, 256)` (CRC-11), which is close to the CRC's rate loss and about the size of the ensemble's lead over `ASCL128`.
- **The ML certificate as a failure flag:** treating "not certified" as "maybe wrong" catches 81% of errors at `(128, 64)` with 5% false alarms, but flags 36% of correct blocks at `(256, 163)` and every block at `(512, 256)`.

Times are the smallest of 6 repeats over the same blocks, on a desktop in normal use; they move by about 15% between runs. The chart and table use p99.9 rather than the maximum, which mostly measures operating-system preemption and grows with the number of samples (maxima are in [`realtime.csv`](wer/realtime.csv)). Error counts near `10⁻⁴` are small (3–20 per point), so the detection columns are indicative. Polar: AFF3CT v3.0.2's fast `SCL` and fully adaptive `ASCL` decoders, 5G construction (Gaussian approximation at `n = 2048`), timed per `decode_siho` call. Reproduce with `REALTIME_REPEATS=6 cargo run --release --example realtime > docs/wer/realtime.csv`, then build [`scripts/aff3ct_realtime`](../scripts/aff3ct_realtime/build.sh) and append its rows (`aff3ct_realtime 6 >> docs/wer/realtime.csv`, run from the AFF3CT checkout), then `python3 scripts/charts.py`. The iteration-cap, CRC and certificate figures are one-off runs (December 2026) not yet in a script.

## Robustness, limits and footprint

The comparisons above are measured under ideal conditions: float LLRs from a receiver that knows the noise level exactly, at WER `10⁻⁴`. This section covers what a system designer also needs: how far each code is from the best possible and whether that distance comes from the code or the decoder, how low the error floor goes, what a wrong noise estimate or fixed-point input costs, and how much memory each decoder needs.

### Cost against distance to the limit

[![Distance from the finite-length limit against mean and p99.9 decode time at WER 10⁻⁴, for the RM ensemble, Hypercube GLDPC and 5G polar SCL8 and ASCL128 at n = 128 to 2048](wer/pareto.svg)](https://btue113.github.io/ECC-HyperCube/wer/pareto.html)

*[Interactive version](https://btue113.github.io/ECC-HyperCube/wer/pareto.html). Each decoder is timed at its own WER `10⁻⁴` point (interpolated from [`wer.csv`](wer/wer.csv)), one word at a time on one core, with up to 100,000 words per point (fewer for the slowest, down to 8,680 for RM `32×8` at `n = 512`). Lower left is better. Data: [`pareto.csv`](wer/pareto.csv), from `scripts/pareto.py`.*

- **On mean time, `ASCL128` is ahead at every size:** 1.3–15 µs, and 0.72–1.01 dB from the limit.
- **On p99.9, `HypercubeGldpc` is the fastest from `n = 512` up** (15 / 46 / 107 µs at 512 / 1024 / 2048, against 69 / 63 / 137 µs for `ASCL128` and 41 / 73 / 143 µs for `SCL8`). It pays 0.06–0.35 dB against `ASCL128`, and matches `SCL8` within 0.15 dB.
- **Up to `n = 512` the RM ensemble is closest to the limit:** 0.51–0.58 dB with `32×8` (0.55 dB at 512, against 0.86 dB for `ASCL128`). The `8×4` ensemble is better than both polar decoders on gap at `n = 128` (0.60 dB) and `n = 256` (0.66 dB), at 2.2 and 9.3 µs mean and 22 and 75 µs p99.9. At `n = 512` it costs 0.14–0.24 ms on average and 1.2–2.2 ms at p99.9.

These are single runs on a desktop (about ±15% on time) and software on both sides: see [Real-time behaviour](#real-time-behaviour) for what that means against hardware polar decoders.

### Code loss or decoder loss? An ML lower bound for RM

[![Word error rate of the RM 32×8 ensemble against a simulated lower bound on maximum-likelihood decoding, at (128, 64) and (256, 163)](wer/ml_bound.svg)](https://btue113.github.io/ECC-HyperCube/wer/ml_bound.html)

*Every word the ensemble decodes wrongly is checked against the codeword that was sent. If the decoder's answer fits the received LLRs at least as well (lower Σ|LLR| over disagreeing bits), a maximum-likelihood decoder would have failed on that word too. Counting those words gives a lower bound on ML's WER. Data: [`ml_bound.csv`](wer/ml_bound.csv), from `examples/ml_bound.rs`.*

- **`(128, 64)`: the decoder is effectively ML.** 98–100% of its errors are ML errors, so its 0.6 dB to the finite-length limit belongs to the code, and no better decoder can recover it.
- **`(256, 163)`:** 71–90% of errors are ML errors (26 of 29 at 3.5 dB), which puts the `32×8` ensemble within about 0.1 dB of ML.
- **`(512, 256)`:** only 8 of 226 errors are ML errors. The bound is too loose to draw, and most of the 0.55 dB gap there is the decoder's: a larger ensemble or list should still gain.

### Error floor (GLDPC)

[![Word error rate of Hypercube GLDPC rate 1/2 at n = 512, 1024 and 2048 down to 10⁻⁸, with the finite-length limits](wer/gldpc_floor.svg)](https://btue113.github.io/ECC-HyperCube/wer/gldpc_floor.html)

*Long runs of up to 3×10⁸ words per point, 1.17×10⁹ words in all, each run to 50 errors or its word budget. For every failure the number of wrong bits left after 50 iterations is recorded. Data: [`gldpc_floor.csv`](wer/gldpc_floor.csv), from `examples/gldpc_floor.rs`.*

| `n` | `Eb/N0` | Words | Errors | WER | Undetected |
| :--- | :---: | ---: | ---: | :---: | :---: |
| 512 | 3.25 / 3.5 / 3.75 dB | 6.0M / 56M / 249M | 50 / 50 / 50 | `8.4×10⁻⁶` / `8.9×10⁻⁷` / `2.0×10⁻⁷` | 0 |
| 1024 | 2.75 / 3.0 / 3.25 dB | 21M / 300M / 300M | 50 / 41 / 7 | `2.4×10⁻⁶` / `1.4×10⁻⁷` / `2.3×10⁻⁸` | 0 |
| 2048 | 2.5 / 2.75 dB | 88M / 150M | 50 / 26 | `5.7×10⁻⁷` / `1.7×10⁻⁷` | 0 |

- **The curves flatten below about `10⁻⁶`.** Per quarter dB the WER falls 8–22× down to about `10⁻⁶`, but then only 3–6× (4.4× at `n = 512` from 3.5 dB, 6× at `n = 1024` from 3.0 dB, 3.3× at `n = 2048` from 2.5 dB). That is the start of an error floor, around `10⁻⁷`–`10⁻⁸`.
- **Every failure was detected:** none of the 324 failures converged, so none was a valid but wrong codeword, and no low-weight codeword turned up. The floor comes from the decoder, not the code's distance. A receiver sees each failure and can ask for a retransmission.
- **The floor failures are small and stuck.** At the highest Eb/N0 most failures leave 11–20 wrong bits (all 26 at `n = 2048`, 2.75 dB; 21 of 41 at `n = 1024`, 3.0 dB), while closer to the waterfall they spread up to about 120 (`n = 1024`, 2.75 dB: 12–121). That is the signature of trapping sets: small groups of bits that the component decoders keep confirming.

**What the stuck bits are.** Separate runs saved every failure's wrong-bit positions and received LLRs: 860 failures at five points (`n = 512` at 3.25 and 3.5 dB, `1024` at 2.75 dB, `2048` at 2.375 and 2.5 dB; [`gldpc_traps.rs`](../examples/gldpc_traps.rs), grouped by [`gldpc_traps.py`](../scripts/gldpc_traps.py)).

- **Near-codewords:** most components that hold wrong bits hold a weight-4 local codeword, so they are satisfied and keep confirming those bits. A few hold 3 wrong bits (sometimes 1 or 5) and are unsatisfied. Most floor failures leave exactly 4 unsatisfied components (105 of 150 at `n = 512`, 3.5 dB; 31 of 60 at `n = 2048`, 2.5 dB).
- **At `n = 512` and `1024` nothing recurs:** every position set is distinct, and no bit is wrong more often than in random sets of the same sizes. These are many different structures, not a few bad ones.
- **At `n = 2048` one structure recurs:** 37 of 210 failures (13 of 60 at 2.5 dB) are the same (12, 4) trapping set. Four Group-A cubes at offsets `{a, a+24, a+25, a+49}` (mod 128) each hold 3 wrong bits, and three Group-B cubes each hold 4. The Group-B wiring `a = 2b + step(s)` is the same for every `b`, so this set exists at every shift; some exact position sets occur 2–3 times. An interleaver that varies with `b` could break it, but that changes the code and needs every GLDPC result re-measured, and it would not touch the `n = 512` and `1024` floors.

**Post-processing note.** All floor failures are detected (`converged = false`), so retransmission handles them cleanly. A single-bit pinning retry post-processor was previously evaluated and removed to keep the crate strictly clear of patent-flagged decoding techniques.

### Undetected errors (GLDPC)

*Each rate-1/2 code was run at its WER `10⁻⁴` point until it had 200,000 failures, and every failure was checked for a valid but wrong codeword. 5.9×10⁹ words in all. Data: [`gldpc_undetected.csv`](wer/gldpc_undetected.csv), from `examples/gldpc_floor.rs`.*

| `(n, k)` | `Eb/N0` | Words | Failures | Undetected | WER | Undetected per failure (95% upper bound) |
| :--- | :---: | ---: | ---: | :---: | :---: | :---: |
| `(512, 257)` | 2.95 dB | 1.89×10⁹ | 200,000 | 0 | `1.06×10⁻⁴` | `< 1.5×10⁻⁵` |
| `(1024, 513)` | 2.45 dB | 1.92×10⁹ | 200,001 | 0 | `1.04×10⁻⁴` | `< 1.5×10⁻⁵` |
| `(2048, 1025)` | 2.08 dB | 2.10×10⁹ | 200,000 | 0 | `0.95×10⁻⁴` | `< 1.5×10⁻⁵` |

- **Detection at least as good as CRC-16, without the 16 bits:** with no undetected error in 200,000 failures, the undetected share of failures is below 3/200,000 = 1.5×10⁻⁵ at 95% confidence for each code. A CRC-16 passes 2⁻¹⁶ ≈ 1.53×10⁻⁵ of the wrong words that reach it. Per word, that puts undetected errors below about 1.5×10⁻⁹ at these points.
- **This is a measurement of this decoder, not a guarantee.** It holds at these Eb/N0 values for flooding with 50 iterations. The proved distance does not turn into a soft-decision guarantee on its own: near WER `10⁻⁴` the channel flips tens to hundreds of bits per word, far more than `d_min / 2`.
- **Failed words are far from any codeword.** The number of wrong bits left in a failure peaks at 40 (`n = 512`), 82 (`1024`) and 155 (`2048`). About 0.6% of failures leave 1–11 wrong bits and 1.5–6.6% leave 12–20 (the trapping sets above); none of these can be a codeword, since `d_min ≥ 28`.

**Below what Monte Carlo can reach: importance sampling at `(256, 97)`.** At `(256, 97)`, all 330 codewords up to weight 34 are known. For each one, the noise on its support is pushed most of the way toward the wrong codeword, and each sample is reweighted by its likelihood ratio, giving the chance that the decoder converges to that codeword. Adding these up gives the undetected rate from those 330 codewords. The same samples estimate the ML pairwise error, whose exact value is `Q(√w / σ)`; they agree within 1–2% at every point, which checks the sampler. 100,000 samples per codeword, shift 0.9 of the way to the midpoint. Data: [`gldpc_is256.csv`](wer/gldpc_is256.csv), from [`gldpc_is.rs`](../examples/gldpc_is.rs).

| `Eb/N0` | Decoder converges to a wrong codeword (per word) | ± | ML pairwise sum (exact) | Decoder ÷ ML | Weight-24 codeword's share |
| :---: | :---: | :---: | :---: | :---: | :---: |
| 3.0 dB | `4.0×10⁻⁹` | 3% | `1.2×10⁻⁹` | 3.3× | 72% |
| 3.49 dB | `5.9×10⁻¹⁰` | 3% | `1.1×10⁻¹⁰` | 5.2× | 76% |
| 4.0 dB | `5.2×10⁻¹¹` | 4% | `7.8×10⁻¹²` | 6.7× | 81% |
| 5.0 dB | `1.6×10⁻¹³` | 3% | `1.7×10⁻¹⁴` | 9.3× | 92% |

*At 5 dB the weight-24 term comes from a separate run of 10⁶ samples (`1.48×10⁻¹³ ± 2%`); the 10⁵-sample row in the CSV has ±19%.*

- **At WER `10⁻⁴` (3.49 dB) this is about `6×10⁻⁶` per failure, 2.6× below CRC-16's `1.53×10⁻⁵`.** That is an estimate, not a bound: codewords above weight 34 are not included. Their terms are shrinking (weights 28, 30, 32 and 34 together add 24% at 3.49 dB), but more slowly at 3.0 dB.
- **The decoder lands on wrong codewords 3–10× more often than ML would, and the gap grows with Eb/N0.** It is not ML, so it sometimes settles on the weight-24 codeword even when the sent word is closer. From 4 to 5 dB its rate falls as if that codeword were at distance about 22.5 instead of 24. The single weight-24 codeword is most of the undetected rate at high Eb/N0, so a code without it would gain the most here.

**The same at `(512, 257)`, rate 1/2:** all 633 codewords of weight ≤ 34 (`A₂₈ = 2, A₃₀ = 4, A₃₂ = 157, A₃₄ = 470`), 100,000 samples each, shift 0.9. Data: [`gldpc_is512.csv`](wer/gldpc_is512.csv).

| `Eb/N0` | Decoder converges to a wrong codeword (per word) | ± | ML pairwise sum (exact) | Decoder ÷ ML |
| :---: | :---: | :---: | :---: | :---: |
| 2.95 dB | `5.7×10⁻¹²` | 2% | `3.1×10⁻¹³` | 18× |
| 3.5 dB | `1.5×10⁻¹³` | 7% | `4.9×10⁻¹⁵` | 31× |
| 4.0 dB | `2.5×10⁻¹⁵` | 7% | `7.6×10⁻¹⁷` | 34× |

- **At WER `10⁻⁴` (2.95 dB) this is about `5×10⁻⁸` per failure, about 300× below CRC-16,** consistent with 0 undetected in 200,000 failures. The 157 weight-32 codewords contribute most (47%), and weight 34 still adds 23%, so heavier codewords could raise the total by perhaps 1.5×; two samples did converge to codewords outside the list. It stays far below CRC-16 either way.
- **The decoder is further from ML here than at `(256, 97)`** (18–34× against 3–10×), but `d_min = 28` keeps the absolute rate small.

### Minimum distance (GLDPC)

Every `HypercubeGldpc` configuration has even Hamming weights and proved **$d_{\min} \ge 24$** ([`DISTANCE.md`](DISTANCE.md), checked by `cargo test d_min_at_least_24`). Exhaustive codeword searches (subset-nullspace enumeration in [`gldpc_distance.rs`](../examples/gldpc_distance.rs) and branch-and-bound in [`gldpc_codeword_search.rs`](../examples/gldpc_codeword_search.rs), which agree where both run) establish:

| Rate | `(n, k)` | `d_min` | Low-weight spectrum (`A_w`) |
| :--- | :--- | :---: | :--- |
| `3/8` | `(256, 97)` | **`= 24`** | `A₂₄ = 1, A₂₆ = 0, A₂₈ = 2, A₃₀ = 10, A₃₂ = 71, A₃₄ = 246` |
| `3/8` | `(512, 193)` | **`= 44`** | `A₄₄ = 1, A₄₆ = 2` |
| `1/2` | `(512, 257)` | **`= 28`** | `A₂₈ = 2, A₃₀ = 4, A₃₂ = 157, A₃₄ = 470` |
| `1/2` | `(1024, 513)` | **`≥ 32`** | none `≤ 30` |
| `3/8` | `(1024, 385)` | **`≥ 34`** | none `≤ 32` |
| `3/8` | `(2048, 769)` | **`≥ 34`** | none `≤ 32` |
| `1/2` | `(2048, 1025)` | **`≥ 30`** | none `≤ 28` |

### Iteration counts (GLDPC)

*100,000 random codewords per configuration near WER `10⁻⁴` (`max_iters = 50`). Data: [`gldpc_iters.csv`](wer/gldpc_iters.csv), from [`examples/gldpc_iters.rs`](../examples/gldpc_iters.rs).*

| Rate | `(n, k)` | `Eb/N0` | Mean `half_iters` (full iters) | `p50` / `p90` / `p99` / `p99.9` half-iters | Errors (undetected) |
| :--- | :--- | :---: | :---: | :---: | :---: |
| `3/8` | `(256, 97)` | `3.49 dB` | `2.89` (`1.44`) | `2 / 4 / 6 / 10` | `10 (0)` |
| `3/8` | `(512, 193)` | `2.79 dB` | `4.63` (`2.32`) | `4 / 6 / 9 / 15` | `10 (0)` |
| `1/2` | `(512, 257)` | `2.95 dB` | `3.26` (`1.63`) | `3 / 5 / 7 / 11` | `7 (0)` |
| `3/8` | `(1024, 385)` | `2.28 dB` | `6.66` (`3.33`) | `6 / 9 / 12 / 19` | `4 (0)` |
| `1/2` | `(1024, 513)` | `2.45 dB` | `5.10` (`2.55`) | `5 / 7 / 10 / 16` | `7 (0)` |
| `3/8` | `(2048, 769)` | `1.91 dB` | `8.93` (`4.47`) | `9 / 11 / 15 / 22` | `10 (0)` |
| `1/2` | `(2048, 1025)` | `2.08 dB` | `7.34` (`3.67`) | `7 / 10 / 13 / 21` | `11 (0)` |

### Wrong noise estimate

[![Word error rate when the receiver's noise variance estimate is off by −6, −3, 0, +3 and +6 dB, for GLDPC (1024, 513) with and without blind LLR scaling, and the RM ensemble (128, 64)](wer/mismatch.svg)](https://btue113.github.io/ECC-HyperCube/wer/mismatch.html)

*A receiver forms LLRs as `2y/σ̂²`. With `σ̂²` off by `Δ` dB, every LLR is scaled by `10^(−Δ/10)`: positive `Δ` makes the decoder under-confident, negative `Δ` over-confident. Middle panel: the same GLDPC with the LLRs rescaled by `LlrScaleEstimator` before decoding. Data: [`mismatch.csv`](wer/mismatch.csv), from `examples/mismatch.rs`.*

| Shift of the WER `10⁻⁴` point | Δ = −6 dB | −3 dB | +3 dB | +6 dB |
| :--- | :---: | :---: | :---: | :---: |
| `HypercubeGldpc` (1024, 513) | about +1.4 dB | +0.13 dB | +0.43 dB | **+2.3 dB** |
| `HypercubeGldpc` (1024, 513) + `LlrScaleEstimator` | none | none | none | none |
| RM ensemble `8×4` (128, 64) | none | none | none | none |

- **The RM ensemble needs no noise estimate.** Its min-sum list decoding is unchanged by scaling the LLRs (its rows above differ only by noise).
- **`HypercubeGldpc` needs one, to within about ±3 dB, unless the LLRs are rescaled blindly first (below).** Its exact tanh-domain component decoder uses the LLR magnitudes. Under-confident by 6 dB, it behaves like a channel 6 dB worse and stays at WER 1 up to 4 dB true Eb/N0. Over-confident by 6 dB, the curve flattens: still `1.4×10⁻⁴` at 3.75 dB.
- **Mismatch does not make GLDPC wrong silently:** 0 undetected errors at every Δ, so the failures still show up as `converged = false`.

**Blind scaling removes the dependence.** `LlrScaleEstimator` estimates the signal amplitude `A` and noise variance `N` of each block in the LLR domain from its second and fourth moments (the M2M4 estimator; Pauluzzi & Beaulieu, 2000: `3·M2² − M4 = 2A⁴`) and multiplies the LLRs by `2A/N`, which makes them `2y/σ²` whatever scale they arrived on. Since the result does not depend on the input scale, Δ no longer matters (middle panel, every Δ within noise). What remains is the estimate's own error, which shrinks with the number of samples. From one block it is about ±0.4 dB (one standard deviation) at `(1024, 513)`, but ±0.8 dB at `(256, 97)`, where a rate-3/8 code runs near −1 dB per symbol. Averaging the moments over recent blocks, as a receiver tracking a slowly varying noise level would, removes that loss. Shift of the WER `10⁻⁴` point against exact `σ²`, on the same noise ([`blind_scale.csv`](wer/blind_scale.csv)):

| Code | Each block on its own (`per_block()`) | Tracked, about 10 blocks (`new()`) |
| :--- | :---: | :---: |
| `(256, 97)` | about +0.3 dB | −0.02 dB |
| `(512, 193)` | +0.19 dB | +0.01 dB |
| `(1024, 385)` | +0.05 dB | −0.01 dB |
| `(512, 257)` | +0.01 dB | 0.00 dB |
| `(1024, 513)` | +0.01 dB | 0.00 dB |
| `(2048, 1025)` | 0.00 dB | 0.00 dB |

- Values within ±0.02 dB are noise; the `(256, 97)` per-block point is extrapolated (WER `1.5×10⁻⁴` at 3.75 dB, against `10⁻⁴` at 3.50 dB for exact `σ²`).
- **Use `new()` (tracked)** when consecutive blocks see a similar channel, and **`per_block()`** when the noise level changes from block to block; per-block costs nothing measurable at rate ½. The simulated channel here is stationary, so the tracked figures do not include tracking lag on a fading channel.
- Refining the per-block estimate with expectation-maximization steps on the two-Gaussian model narrowed its error by about 20% but recovered only about a third of the rate-3/8 loss, at 9 extra passes over the block, so it is not included.
- The estimator is one pass over the block (a few floating-point operations per LLR), allocates nothing and works without `std`.

### Fixed-point input

The received LLRs are quantized to `b` bits (sign and magnitude, `2^(b−1) − 1` levels, clipped at twice the mean LLR `2/σ²`), then decoded as usual. Shift of the WER `10⁻⁴` point against float input, each about ±0.05 dB:

| Input bits | 4 | 5 | 6 | 8 |
| :--- | :---: | :---: | :---: | :---: |
| `HypercubeGldpc` (1024, 513) | +0.06 dB | +0.02 dB | +0.01 dB | 0.00 dB |
| RM ensemble `8×4` (128, 64) | +0.05 dB | +0.03 dB | +0.04 dB | 0.00 dB |

5–6 bits of input cost under 0.05 dB on every code. This covers only the input (`examples/quantize.rs`, [`quantize.csv`](wer/quantize.csv)); see below for an all-integer GLDPC decoder.

### Fixed-point GLDPC SISO and hardware model

A bit-true all-integer decoder benchmark ([`examples/gldpc_fixed.rs`](../examples/gldpc_fixed.rs), [`gldpc_fixed.csv`](wer/gldpc_fixed.csv)) evaluates three pure-integer component SISOs on `(512, 193)` and `(1024, 513)` under 6-bit channel/message quantization (`max_iters = 50`; full details and 28 nm area/throughput estimates in [`HARDWARE.md`](HARDWARE.md)):

| SISO (pure integer) | `Q_ch / Q_msg / Q_acc` | LUT entries | `(512, 193)` loss vs `f32` | `(1024, 513)` loss vs `f32` | Undetected |
| :--- | :---: | :---: | :---: | :---: | :---: |
| Sign/log-mag FWHT HR (`Q_frac=10`) | `6 / 6 / 17` | 32 | **`+0.032 dB`** | **`+0.030 dB`** | `0` |
| Sign/log-mag FWHT HR (`Q_frac=8`) | `6 / 6 / 15` | 32 | **`+0.042 dB`** | **`+0.054 dB`** | `0` |
| Sign/log-mag FWHT HR (`Q_frac=6`) | `6 / 6 / 13` | 32 | `+0.056 dB` | `+0.098 dB` | `0` |
| Chase-II / Pyndiah (`p=4`) | `6 / 6 / 9` | 0 | `+0.190 dB` | `+0.205 dB` | `0` |
| Syndrome Min-Sum | `6 / 6 / 8` | 0 | `+0.347 dB` | `+0.359 dB` | `0` |

With 6-bit channel LLRs, 6-bit messages (`|L_msg| ≤ 5.81`), and 32-entry LUTs (`Q_acc = 15–17`), the fixed-point Hartmann–Rudolph FWHT SISO is within about `0.05 dB` of `f32`, converges in `2.1–2.2` mean iterations, and keeps 0 undetected errors. The losses are about ±0.03 dB (the low-WER points have 6–32 errors), so the differences between the `hr-fixed` variants are not resolved; the Chase and Min-Sum losses are well above that.

A first-order 28 nm model for `(1024, 513)` ([`HARDWARE.md`](HARDWARE.md), from the measured iteration counts in [`gldpc_iters.csv`](wer/gldpc_iters.csv); `18.4` kbit state registers) gives `~3–26 Gb/s` at the p99.9 iteration count (`~10–80 Gb/s` at the mean) on an estimated `~0.4–1.6 mm²`, about `8–16 Gb/s/mm²` at p99.9: the same class as published 28 nm 5G LDPC decoders (`~13 Gb/s/mm²`). These are estimates: no RTL has been synthesized, and the clock budget and permutation wiring could each cost up to about 2×.

### Memory footprint

Heap bytes, measured with a counting allocator (`examples/footprint.rs`, [`footprint.csv`](wer/footprint.csv)), on noisy words near each code's WER `10⁻⁴` and, for the RM ensemble, also on pure noise, after 400 warm-up decodes:

| Code | Tables (held by the code) | Scratch (caller-owned) | Heap during one decode | Allocations per decode |
| :--- | ---: | ---: | ---: | ---: |
| `EgCyclic` (255 / 1023 / 4095) `decode_packed` | 104 / 264 / 776 B | none | 0 | 0 |
| `EgCyclic` (255 / 1023 / 4095) `decode_soft_into` | 104 / 264 / 776 B | 11 / 60 / 368 KB (computed, not measured) | 0 | 0 |
| `HypercubeGldpc` (512 / 1024 / 2048, rate 1/2) | 26.6 / 69.5 / 205 KB | 8 / 16 / 32 KB | 0 | 0 |
| RM ensemble `8×4` (128, 64) `decode_soft_ensemble_checked_into` | 4.5 KB | 15.2 KB | 0 | 0 |
| RM ensemble `8×4` (256, 163) `decode_soft_ensemble_checked_into` | 9.6 KB | 30.6 KB | 0 | 0 |
| RM ensemble `16×4` (512, 256) `decode_soft_ensemble_checked_into` | 16.8 KB + 18.0 KB built on first use | 86.7 KB | 0 | 0 |

- **Every decoder here decodes with no allocation** once its scratch exists, so memory is fixed after warm-up: suitable for `no_std` targets with a static heap. `tests/zero_alloc.rs` checks this with a counting allocator.
- **The RM ensemble's scratch grows during its first decodes:** its list buffers grow only when a word needs more room than any before it, so it takes a few hundred decodes, including some worst-case (pure-noise) words, to reach the sizes above. To fix the memory up front, warm it on noise before going live. The `*_into` method writes into a caller-owned `SoftDecision` and reuses its message buffer; the other RM methods return a new message, one allocation per decode.
- Before version 0.6.0 the RM ensemble allocated during every decode (up to 35 / 42 / 1,388 times at `n` = 128 / 256 / 512) for its working buffers and relabelling matrices; those now live in `RmScratch`. Its decisions are bit-identical, and it runs about 1–4% faster.
- Stack use and the structs themselves (`size_of`) are not counted.

## Library tour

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
use ecc_hypercube::{GldpcRate, HypercubeGldpc, LlrScaleEstimator};

// Hypercube GLDPC (1024, 513): two layers of extended-Hamming cube checks
let code = HypercubeGldpc::new(1024, GldpcRate::Rate1_2)?;
let msg = vec![true; code.message_len()];
let codeword = code.encode(&msg)?;

// f32 LLRs, positive favors '1'; decode with up to 50 iterations
let mut llrs: Vec<f32> = codeword.iter().map(|&b| if b { 2.0 } else { -2.0 }).collect();
// optional: if the noise level is unknown, rescale blindly (keep `est` across blocks)
let mut est = LlrScaleEstimator::new();
est.rescale(&mut llrs);
let decision = code.decode_soft(&llrs, 50)?;
if decision.converged {
    // every parity check holds, so decision.message is a valid codeword's message;
    // when it is false, the decoder has detected its own failure
}
```

```rust
// Zero-allocation decoding into reusable scratch:
let mut scratch = code.scratch();
let (_half_iters, converged) = code.decode_into_scratch(&llrs, 50, &mut scratch)?;
let bit0 = scratch.bit(0);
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

The results tables come from `examples/wer.rs`, `examples/eg_cyclic_bench.rs` and AFF3CT (see [Reproduce](#reproduce)).
The dependency-free benchmarks are timing micro-benchmarks and research baselines:

- `cargo bench --bench codec`: hard-decision latency across code sizes, then hard, SC, SCL-8
  and SCL-32 latency per code.
- `cargo run --release --example eg_cyclic_bench`: single-block `EgCyclic` (`n = 255, 1023, 4095`)
  WER and throughput against an in-file `lib/bch.c`-style scalar BCH baseline (this page's BCH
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

## Reproduce

The rules behind these measurements (threads, error counts, timing, warm-up) and the external tools with their licences, including how the GPL-licensed Linux `lib/bch.c` is used without entering the repository, are in [CONTRIBUTING.md](../CONTRIBUTING.md#testing-and-benchmarking).

### Hard decision: `EgCyclic` vs. equal-rate BCH

`examples/eg_cyclic_bench.rs` runs `EgCyclic` and an in-file `lib/bch.c`-style scalar BCH decoder
over random bit flips; the published BCH timings come from the Linux kernel's `lib/bch.c` instead (`linux-bch-latency` below). The measurement scripts need only the Python standard library (charts need `pip install plotly kaleido`).

```sh
git clone https://github.com/btue113/ECC-HyperCube && cd ECC-HyperCube
cargo run --release --example eg_cyclic_bench    # table: WER and 1-block throughput per flip rate
python3 scripts/eg_curves.py measure             # docs/wer/eg_wer.csv
python3 scripts/eg_curves.py measure-latency     # docs/wer/eg_latency.csv, single-thread µs per block
python3 scripts/eg_curves.py linux-bch-latency   # BCH rows from the Linux kernel's lib/bch.c (downloaded, built, deleted)
python3 scripts/charts.py                         # every chart: docs/wer/*.html + *.svg (ONLY=eg_wer_curves,eg_latency for some)

# Standard-tool reference: AFF3CT's LDPC decoders on the same EG codes, and AFF3CT's algebraic BCH (~30 min)
scripts/aff3ct_eg.sh /path/to/aff3ct > docs/wer/aff3ct_eg.csv

# Very low WER: failure rate by error weight (one line per weight), then WER(p) against BCH's exact tail
cargo run --release --example eg_weight -- 5 17 60 20000000 300    # s = 5 (n = 1023); see docs/wer/eg_weight.csv
python3 scripts/eg_lowwer.py
```

### Soft decision: `EgCyclic`

```sh
cargo run --release --example wer -- eg 5 50 3.25,3.4,3.5,3.6 4000000 100   # s = 4, 5, 6 likewise
REALTIME_REPEATS=6 cargo run --release --example realtime eg > docs/wer/eg_soft_realtime.csv
cargo run --release --example eg_soft_baselines   # Chase-II soft BCH rows (and an in-file polar port, not used here)
# Polar rows: AFF3CT as in scripts/wer_curves.py, e.g.
aff3ct -C POLAR -N 1024 -K 792 --enc-fb-gen-method 5G --crc-type 11-5G -D ASCL -L 128 -m 3.5 -M 3.5 -e 100 -n 4000000 -t 8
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

# WER and latency data (docs/wer/), then charts (needs plotly + kaleido)
python3 scripts/wer_curves.py measure --aff3ct /path/to/aff3ct
python3 scripts/wer_curves.py measure-latency --aff3ct /path/to/aff3ct   # single-thread µs per word
python3 scripts/charts.py                                                 # every chart: docs/wer/*.html + *.svg (ONLY=eg_soft,nr_ldpc for some)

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

### Soft decision: vs. 5G NR LDPC

```sh
# the 5G NR codes at each (n, k), and with a CRC-16 inside: k + 16 (downloads TS 38.212 once)
for nk in "256 97" "512 193" "1024 385" "512 257" "1024 513" "2048 1025" \
          "256 113" "512 209" "1024 401" "512 273" "1024 529" "2048 1041"; do
  python3 scripts/nr_ldpc.py $nk                                 # target/nr_ldpc/nr_<n>_<K>.{alist,punct}
done
AFF3CT=/path/to/aff3ct scripts/aff3ct_ldpc/build.sh              # static AFF3CT build, as for aff3ct_realtime
L=scripts/aff3ct_ldpc/aff3ct_ldpc; T=target/nr_ldpc
$L wer $T/nr_1024_513.alist $T/nr_1024_513.punct 513 spa:50 1.75,2.0,2.25,2.5,2.75 2000000 100
$L wer $T/nr_1024_529.alist $T/nr_1024_529.punct 529/513 nms:0.75:20 2.0,2.25,2.5,2.75 2000000 100   # + CRC-16
# ... every code with spa:50 and nms:0.75:20, appended to docs/wer/nr_ldpc.csv; then on an idle machine:
python3 scripts/nr_ldpc_bench.py                                 # docs/wer/nr_ldpc_timing.csv
# Independent check, real CRC-16: nr_ldpc_check <n> <payload> <crc> <decoder> <dbs> [max_words] [max_errs]
$E/nr_ldpc_check 1024 513 16 oms:0.5:50 2.0,2.25,2.5,2.75 3000000 100  # every code; also nms:0.8125:50, nms:0.75:20,
                                                                         # spa:50, omsq:0.5:50:0.5 -> docs/wer/nr_ldpc_check.csv
cargo run --release --example realtime -- point gldpc38 512 2.792 20000   # GLDPC rate 3/8 timing (gldpc38_timing.csv)
```

### Robustness, limits and footprint

Fixed seeds, so each command reproduces its CSV exactly (the timing in `pareto.py` aside).

```sh
for e in gldpc_floor gldpc_traps mismatch quantize ml_bound footprint realtime; do cargo build --release --example $e; done
E=target/release/examples

# Pareto: time every decoder at its own WER 1e-4 point (idle machine; needs scripts/aff3ct_realtime built)
python3 scripts/pareto.py --aff3ct-dir /path/to/aff3ct                    # docs/wer/pareto.csv

# ML lower bound: ml_bound <r> <m> <copies> <list> <dbs>
$E/ml_bound 3 7 32 8 2,2.5,3,3.5,4                                       # and 4 8 32 8 2.5,3,3.5; 4 9 32 8 1.5,2,2.5

# Error floor: gldpc_floor <n> <dbs> [max_words] [max_errs]  (~1.5 h on 8 cores)
$E/gldpc_floor 1024 2.75,3.0,3.25 300000000 50                           # and 512 3.25,3.5,3.75; 2048 2.5,2.75 150000000

# Undetected errors: 200,000 failures per code at WER 1e-4 (~1 h, ~3 h and ~7 h on 8 cores)
$E/gldpc_floor 512 2.95 100000000000 200000                              # and 1024 2.45; 2048 2.08 -> docs/wer/gldpc_undetected.csv
# Importance sampling toward every codeword of weight <= 34 at (256, 97) (~20 min on 8 cores)
$E/gldpc_distance search 3/8 256 34 target/cw256.txt
$E/gldpc_is 256 3/8 target/cw256.txt 3.0,3.49,4.0,5.0 100000 0.9            # docs/wer/gldpc_is256.csv
$E/gldpc_distance search 1/2 512 34 target/cw512.txt
$E/gldpc_is 512 1/2 target/cw512.txt 2.95,3.5,4.0 100000 0.9                 # docs/wer/gldpc_is512.csv (~25 min)

# Floor trapping-set structures: gldpc_traps <n> <db> <max_words> <max_fails> [max_weight] [llr_file]  (~1.5 h on 8 cores)
mkdir -p target/traps
for p in "512 3.25 300" "1024 2.75 200" "2048 2.375 150" "512 3.5 150" "2048 2.5 60"; do
  set -- ${=p}   # zsh; plain `set -- $p` in bash
  $E/gldpc_traps $1 $2 400000000 $3 $1 target/traps/llr_$1_$2.bin > target/traps/traps_$1_$2.txt
done
for n in 512 1024 2048; do $E/gldpc_traps $n wiring > target/traps/wiring_$n.txt; done
python3 scripts/gldpc_traps.py target/traps/wiring_2048.txt target/traps/traps_2048_*.txt   # structures

# Noise mismatch: <decoder> <dbs> <deltas>
$E/mismatch gldpc 1024 1.75,2,2.25,2.5,2.75 -6,-3,0,3,6           # plus higher Eb/N0 for ±6 and +3 dB, up to 4.75
$E/mismatch gldpc-track 1024 1.75,2,2.25,2.5,2.75 -6,-3,0,3,6     # the same with blind scaling
# Blind scaling at Δ = 0 on every GLDPC code (blind_scale.csv): gldpc, gldpc-block, gldpc-track
$E/mismatch gldpc-block 256@3/8 3.25,3.5,3.75 0 2000000 100       # and 512@3/8, 512, 1024@3/8, 1024, 2048
$E/mismatch rm 3 7 8 4 2.5,3,3.5,4 -6,-3,0,3,6

# Input quantization: <decoder> <dbs> <bits> <clips>  (bits 0 = float)
$E/quantize gldpc 1024 2.25,2.5,2.75,3 0,4,5,6,8 2

$E/footprint > docs/wer/footprint.csv
$E/gldpc_iters > docs/wer/gldpc_iters.csv
$E/gldpc_fixed selftest
$E/gldpc_fixed sweep > docs/wer/gldpc_fixed.csv
$E/gldpc_distance prove24
$E/gldpc_distance search 3/8 256 34
$E/gldpc_distance search 1/2 512 34
$E/gldpc_distance search 3/8 512 46
$E/gldpc_distance search 1/2 1024 30
$E/gldpc_codeword_search 1024 3/8 32                                     # and 2048 3/8 32; 2048 1/2 28 (~6 min)
python3 scripts/charts.py
```

## Prior art

This library started as a Rust rewrite of my [2013 C++ implementation](https://github.com/bomot113/ECC-HyperCube) of
hypercube-based majority-logic decoding, and grew along with the blog series
[*Hamming codes on the hypercube*](https://tuebui.com/intuitive-information/hamming-hypercube/). The codes and algorithms implemented here are
classical:

- **The code and hypercube geometry:** Reed–Muller codes (Muller, 1954; Reed, 1954), where codewords are evaluations of Boolean polynomials on the $m$-dimensional hypercube and "unit cubes" are monomial supports. `CubeCode(m, m - r - 1)` is the punctured length-$(2^m - 1)$ code (leaving vertex `0` empty, like the 7-bit Hamming `(7, 4)` 3-cube in the blog); `ReedMuller::new(r, m)` wraps `CubeCode` and appends an overall parity bit at vertex `0` for the full length-$2^m$ code.
- **Hard decoder (`decode`):** Irving Reed's 1954 majority-logic decoder over parallel flats (independently rediscovered in the 2013 C++ program via the hypercube picture), accelerated here with a butterfly sweep (`superset_xor`, the standard Boolean/Plotkin transform $F^{\otimes m}$) and 64-bit SWAR popcount voting. It matched the 2013 C++ program bit-for-bit in an offline cross-check of 1,134 randomized jobs ($m = 2\text{--}15$).
- **Cyclic Euclidean Geometry (`EgCyclic`):** 2D Euclidean Geometry codes $\text{EG}(2, 2^s)$ over $\text{GF}(2^s)^2 \setminus \{(0, 0)\}$ (Weldon, 1966/1967; Rudolph, 1967; Lin, 1968; Kasami, Lin & Peterson, 1968), where every non-origin affine line is a cyclic shift of one $2^s$-point base line and the parity-check matrix has rank $3^s - 1$. Decoded in single-block `[u64; W]` bit-sliced threshold stages backed by $O(1)$-bucketed max-fails-first peeling (Kou, Lin & Fossorier, 2001) and a `< 1.25·q` flip cap.
- **Soft list decoder (`decode_soft`, `decode_soft_list`):** Dumer–Shabunov recursive list decoding of Reed–Muller codes (2006) and Tal–Vardy Successive Cancellation List (SCL) decoding (2015), using Balatsoukas-Stimming et al.'s hardware-friendly min-sum LLR path metrics (2015), with the same butterfly pattern as `superset_xor` run on soft values. First-order `RM(1, d)` subtrees are decoded exactly with the fast Hadamard transform (Green, 1966).
- **Automorphism ensemble (`decode_soft_ensemble`):** Geiselhart et al.'s automorphism-ensemble decoding of Reed–Muller codes (2021). RM codes are unchanged by affine relabellings of the cube, $x \mapsto Ax \oplus b$, so the decoder runs on several relabelled copies and keeps the closest codeword. The first copy is the identity, so it is never worse than plain SCL; before running the full list or extra copies, a cheap small-list first pass (`L = 1`, plus `L = 4` when `L ≥ 16`) returns immediately if the decision clears the ML certificate or the ensemble's early-stop bar. For $n \ge 512$ and $2 \le r \le m-2$, each copy after the first is relabelled and then split once by Plotkin's $(u \mid u \oplus v)$ decomposition (Plotkin, 1960), with a small ensemble decoding each half; the ensemble also includes a scale-invariant early-stop heuristic (stopping when the list's runner-up costs more than $1.8\times$ the best path), local variants in this crate.
- **Hypercube GLDPC (`HypercubeGldpc`):** generalized LDPC codes, which replace single parity checks with short component codes on a Tanner graph (Tanner, 1981). Each bit sits in two extended-Hamming components, i.e. small RM(m − 2, m) cubes, as in Lentmaier and Zigangirov's Hamming-component GLDPC codes (1999). Each component is decoded with the exact symbol-by-symbol APP of Hartmann and Rudolph (1976), computed over the dual code RM(1, m) with a fast Walsh–Hadamard transform.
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
