# Fixed-Point Behaviour and Hardware Cost Estimate (`HypercubeGldpc`)

This document evaluates bit-true fixed-point component SISO decoders for `HypercubeGldpc` against the `f32` reference and derives a first-order 28 nm ASIC area and throughput model.

Evidence labels used throughout:
- **measured**: directly simulated by [`examples/gldpc_fixed.rs`](../examples/gldpc_fixed.rs) / [`docs/wer/gldpc_fixed.csv`](wer/gldpc_fixed.csv) or [`docs/wer/gldpc_iters.csv`](wer/gldpc_iters.csv), or cited directly from published ASIC papers.
- **computed**: exact register/LUT/operation counts derived from the fixed-point architecture.
- **estimated**: rule-of-thumb gate equivalent (GE), die area (`mm²`), and clock-frequency extrapolations prior to RTL synthesis.

---

## 1. Bit-true fixed-point SISO comparison (measured)

Every decoder below runs the same flooding schedule (`max_iters = 50`, `3/4` extrinsic damping after iteration 0, stopping immediately when all Group-A and Group-B syndromes vanish) on quantized `Q_ch`-bit signed channel LLRs (`[-M_ch, M_ch]`) and `Q_msg`-bit signed internal messages (`[-M_msg, M_msg]`). Three integer component SISO architectures are compared against `HypercubeGldpc`'s `f32` `tanh`-domain decoder:

1. **`hr-fixed` (Sign / log-magnitude FWHT Hartmann–Rudolph)**:
   - Converts `|L_in|` via a `32`-entry `phi_lut` (`-log2(tanh(|L|/2))` in `8`-bit fractional fixed point) and `t_lut` (`8`-bit `tanh(|L|/2)`).
   - Replaces the `f32` product butterfly with a single `m·2^m` additive FWHT + 1-bit XOR-parity butterfly (`lam_e = (f[0] + f[a]) >> 1`, `lam_o = (f[0] - f[a]) >> 1`).
   - Evaluates `2^{-λ}` using a 32-entry (or 64-entry) `exp2` LUT scaled to `Q_frac` fractional bits (`|e[a]|, |o[a]| < 2^{Q_frac}`), sums `s0 = Σ(o[a] + e[a])` and inverse-FWHTs `w[a] = o[a] - e[a]` in exact overflow-free `Q_acc = Q_frac + m + 2` signed bits (`m = 4` for `16`, `m = 5` for `32`).
   - Recovers `|L_ext|` from `(s0 ± w[x])` via a 32-entry (or 64-entry) `log2` LUT, using `δ = 0.1875` (`|L_msg| ≤ 5.8125` at `Q_msg = 6`).
2. **`chase-p4` / `chase-p3` (Integer Chase-II / Pyndiah, LUT-free)**:
   - Evaluates `2^p` test patterns (`p = 3` or `4`) on the least-reliable bits, syndrome-decodes each extended-Hamming test pattern with pure integer bitmasks, and computes competing-codeword extrinsic LLRs (`α = 0.5`, `β = 12`, `δ = 0.375`).
3. **`minsum` (Integer Syndrome Min-Sum, LUT-free)**:
   - Pure add/compare/select over minimum-disagreement weight-0/1/2/3 patterns matching each bit-constrained extended-Hamming syndrome (`α = 0.5`, `δ = 0.1875`).

### Measured WER `10⁻⁴` crossing and iteration counts

Log-linear interpolation at `WER = 10⁻⁴` across up to 500,000 blocks / 100 errors per point (data: [`gldpc_fixed.csv`](wer/gldpc_fixed.csv)). Zero undetected errors occurred across every fixed-point run (`0` across all `5,194` fixed-point word errors; `5,522` including `f32`).

**How precise the losses are.** Each crossing is interpolated between two points, and the lower-WER point often has only 6–32 errors. At `(512, 193)` the `Q_frac = 10` decoder matches `f32` at 2.50 dB (`1.01×10⁻³` vs `1.03×10⁻³`) and 2.75 dB (`1.76×10⁻⁴` vs `1.72×10⁻⁴`); its `+0.032 dB` comes entirely from the 3.00 dB point, 19 errors against 9. Read the losses as about ±0.03 dB: differences smaller than that (between `Q_frac = 8` and `10`, 32- and 64-entry LUTs, `Q_msg = 6` and `7`) are not resolved.

#### `(512, 193)` — Rate `3/8` (`RM(2, 4)` + `RM(2, 4)`)

*(Note: `gldpc_fixed.csv` reports `Q_acc = Q_frac + 7`, the `N = 32` worst-case bound; `(512, 193)` uses `N = 16` in both groups, so its exact signed accumulator bound is 1 bit smaller: `12 / 14 / 16` bits.)*

| SISO | `Q_ch` | `Q_msg` | `Q_acc` | `δ` | LUT entries | `Eb/N0` @ `10⁻⁴` | Loss vs `f32` | Mean / p99.9 iters @ `2.75 dB` | Undetected |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `f32` (reference) | — | — | — | — | — | `2.810 dB` | `0.000 dB` | `2.36 / 8.0` | `0 / 195` |
| `hr-fixed` (`Q_frac=10`) | 6 | 6 | 17 | `0.1875` | 32 | **`2.842 dB`** | **`+0.032 dB`** | `2.09 / 9.5` | `0 / 207` |
| `hr-fixed` (`Q_frac=8`) | 6 | 6 | 15 | `0.1875` | 32 | **`2.852 dB`** | **`+0.042 dB`** | `2.13 / 9.5` | `0 / 218` |
| `hr-fixed` (`Q_frac=6`) | 6 | 6 | 13 | `0.1875` | 32 | `2.866 dB` | `+0.056 dB` | `2.41 / 14.0` | `0 / 220` |
| `hr-fixed` (`Q_frac=8`, 64-LUT) | 6 | 6 | 15 | `0.1875` | 64 | `2.881 dB` | `+0.071 dB` | `2.12 / 9.5` | `0 / 223` |
| `hr-fixed` (`Q_msg=7, Q_frac=10`) | 6 | 7 | 17 | `0.1250` | 64 | `2.898 dB` | `+0.088 dB` | `2.10 / 11.5` | `0 / 224` |
| `hr-fixed` (`Q_ch=5, Q_frac=8`) | 5 | 6 | 15 | `0.2500` | 32 | `2.922 dB` | `+0.112 dB` | `2.17 / 15.5` | `0 / 229` |
| `chase-p4` (no LUT) | 6 | 6 | 9 | `0.3750` | 0 | `3.000 dB` | `+0.190 dB` | `2.90 / 21.0` | `0 / 254` |
| `chase-p4` (`Q_ch=5`, no LUT) | 5 | 6 | 9 | `0.3750` | 0 | `3.018 dB` | `+0.208 dB` | `2.92 / 26.0` | `0 / 265` |
| `chase-p3` (no LUT) | 6 | 6 | 9 | `0.3750` | 0 | `3.142 dB` | `+0.332 dB` | `3.20 / 50.0` | `0 / 324` |
| `minsum` (no LUT) | 6 | 6 | 8 | `0.1875` | 0 | `3.157 dB` | `+0.347 dB` | `3.30 / 50.0` | `0 / 328` |

#### `(1024, 513)` — Rate `1/2` (`RM(2, 4)` + `RM(3, 5)`)

| SISO | `Q_ch` | `Q_msg` | `Q_acc` | `δ` | LUT entries | `Eb/N0` @ `10⁻⁴` | Loss vs `f32` | Mean / p99.9 iters @ `2.50 dB` | Undetected |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `f32` (reference) | — | — | — | — | — | `2.460 dB` | `0.000 dB` | `2.47 / 7.0` | `0 / 133` |
| `hr-fixed` (`Q_frac=10`) | 6 | 6 | 17 | `0.1875` | 32 | **`2.490 dB`** | **`+0.030 dB`** | `2.17 / 7.5` | `0 / 151` |
| `hr-fixed` (`Q_frac=8`) | 6 | 6 | 15 | `0.1875` | 32 | **`2.515 dB`** | **`+0.054 dB`** | `2.22 / 7.5` | `0 / 163` |
| `hr-fixed` (`Q_frac=8`, 64-LUT) | 6 | 6 | 15 | `0.1875` | 64 | `2.517 dB` | `+0.056 dB` | `2.21 / 7.5` | `0 / 166` |
| `hr-fixed` (`Q_frac=6`) | 6 | 6 | 13 | `0.1875` | 32 | `2.559 dB` | `+0.098 dB` | `2.55 / 11.0` | `0 / 192` |
| `hr-fixed` (`Q_msg=7, Q_frac=10`) | 6 | 7 | 17 | `0.1250` | 64 | `2.560 dB` | `+0.100 dB` | `2.22 / 9.5` | `0 / 207` |
| `hr-fixed` (`Q_ch=5, Q_frac=8`) | 5 | 6 | 15 | `0.2500` | 32 | `2.586 dB` | `+0.126 dB` | `2.31 / 13.5` | `0 / 207` |
| `chase-p4` (no LUT) | 6 | 6 | 9 | `0.3750` | 0 | `2.665 dB` | `+0.205 dB` | `3.19 / 19.5` | `0 / 222` |
| `chase-p4` (`Q_ch=5`, no LUT) | 5 | 6 | 9 | `0.3750` | 0 | `2.681 dB` | `+0.221 dB` | `3.21 / 22.0` | `0 / 227` |
| `chase-p3` (no LUT) | 6 | 6 | 9 | `0.3750` | 0 | `2.774 dB` | `+0.313 dB` | `3.62 / 50.0` | `0 / 272` |
| `minsum` (no LUT) | 6 | 6 | 8 | `0.1875` | 0 | `2.819 dB` | `+0.359 dB` | `3.77 / 50.0` | `0 / 308` |

### Key takeaways from the fixed-point sweep

1. **6-bit messages + 32-entry LUTs suffice (about `0.05 dB`):** `hr-fixed` at `Q_ch = Q_msg = 6`, `δ = 0.1875`, 32-entry LUTs, and `Q_frac = 8..10` (`Q_acc = 15..17`) is within about `0.05 dB` of `f32` on both rate `3/8` and rate `1/2`, and converges in slightly fewer average iterations (`2.09–2.22` vs `2.36–2.47`). Which of these variants is best is within the noise.
2. **`Q_acc = 13` is too narrow at rate `1/2`** (82 errors at 2.50 dB against 32 for `f32` and 45–57 for `Q_acc = 15..17`). A likely reason: weight-16 dual codewords in `RM(1, 5)` have smaller `2^{-λ}` magnitudes than weight-8 dual codewords in `RM(1, 4)`. Dropping `Q_frac` from `8` to `6` (`Q_acc = 13`) underflows more Group-B dual terms (`+0.098 dB` loss at `(1024, 513)` vs `+0.056 dB` at `(512, 193)`).
3. **`Q_msg = 7` showed no gain over `Q_msg = 6`.** The 7-bit run also changed the step (`δ = 0.125`, `|L_msg| ≤ 7.875`), so it is not a clean test of message width alone; either way 6-bit messages (`|L_msg| ≤ 5.81`) are enough, and they need 14% fewer message register bits.
4. **Why exact-MAP HR matters over simpler SISOs:** `chase-p4` loses `+0.19–0.21 dB` and `minsum` `+0.35–0.36 dB`, well above the noise, and they need ~`1.4–1.7×` more iterations. Against 5G NR LDPC at `(1024, 513)`, fixed point against fixed point ([independent check](RESULTS.md#independent-check-at-equal-detection)): integer offset min-sum + CRC-16 needs 2.33 dB, 0.16–0.18 dB less than `hr-fixed` GLDPC (2.49–2.52 dB); `chase-p4` or `minsum` components would widen that to 0.3–0.5 dB.

---

## 2. 28 nm hardware cost model

Anchored to the validated `hr-fixed` (`Q_ch = Q_msg = 6`, `Q_frac = 8..10`, `Q_acc = 15..17`, 32-entry LUT) configuration and the measured iteration counts in [`gldpc_iters.csv`](wer/gldpc_iters.csv) (`1.63 / 2.55 / 3.67` mean full iterations at WER `10⁻⁴`; `5.5 / 8.0 / 10.5` at `p99.9`).

### Memory and per-SISO compute breakdown

| Component / Budget | Computation / Formula | Value (**computed** unless marked) |
| :--- | :--- | :--- |
| State memory per `n`-bit block | `Q_ch·n + 2·Q_msg·n = 18·n` bits (`Q=6`) | `9.2` / `18.4` / `36.9` kbit for `n = 512 / 1024 / 2048` |
| Constant LUTs per SISO unit | `phi[32]×10b` + `t[32]×8b` + `exp2[32]×10b` + `log2[32]×5b` | `1.06` kbit ROM per SISO |
| `(16, 11)` `hr-fixed` SISO (`m = 4`) | `64` `12b` add/sub + `64` XOR + `32` `exp2` + `96` `15b` add/sub + `16` output scales/log2 | `160` add/sub + `64` LUTs (`~12–18 kGE` **estimated**) |
| `(32, 26)` `hr-fixed` SISO (`m = 5`) | `160` `13b` add/sub + `160` XOR + `64` `exp2` + `224` `16b` add/sub + `32` output scales/log2 | `384` add/sub + `128` LUTs (`~28–40 kGE` **estimated**) |
| `(16, 11)` `chase-p4` SISO (no LUT) | `16` syndrome decodes + `16` LRB/metric sorters | `~5–8 kGE` **estimated** |
| `(32, 26)` `chase-p4` SISO (no LUT) | `16` syndrome decodes + `32` LRB/metric comparators | `~10–15 kGE` **estimated** |

Compare 5G NR LDPC edge state: a 5G BG2 `(1024, 513)` parity matrix has ~`3–4×` as many variable-to-check edges as `HypercubeGldpc`'s fixed degree-2 (`2·n = 2048` edges).

### Estimated 28 nm decoder area and throughput (rate `1/2`, `800 MHz`, `2` cycles per half-iteration = `4` cycles per full iteration)

Using `28 nm` standard-cell rule-of-thumb logic density (`~0.75 µm²/GE` post-place-and-route, i.e., `~1.33 MGE/mm²`, **estimated** — no RTL synthesis run yet). Note that in flooding, Group A and Group B alternate, so a **fully parallel** array reaches higher throughput only when 2 independent frames are interleaved in the pipeline; a **time-shared (1/4-pool)** architecture (`(n/64)` Group-A + `(n/128)` Group-B units, `8` cycles per half-iteration = `16` cycles per full iteration) trades throughput for ~`4×` smaller area.

| Code `(n, k)` | Measured `I_avg` / `I_p99.9` (full iters) | Architecture | Est. Gate Count | Est. 28 nm Area | Est. Throughput (`I_avg` / `I_p99.9`) | Est. Area Eff. (`I_avg` / `I_p99.9`) |
| :--- | :---: | :--- | :---: | :---: | :---: | :---: |
| `(512, 257)` | `1.63 / 5.5` | `hr-fixed` 1/4-pool (`8×A + 4×B`) | `~0.28 MGE` | `~0.21 mm²` | `~7.9 / 2.3 Gb/s` | `~38 / 11 Gb/s/mm²` |
| `(512, 257)` | `1.63 / 5.5` | `hr-fixed` full (`32×A + 16×B`, 1-frame) | `~1.05 MGE` | `~0.79 mm²` | `~31.5 / 9.3 Gb/s` | `~40 / 12 Gb/s/mm²` |
| `(1024, 513)` | `2.55 / 8.0` | `hr-fixed` 1/4-pool (`16×A + 8×B`) | `~0.54 MGE` | `~0.41 mm²` | `~10.1 / 3.2 Gb/s` | `~25 / 7.8 Gb/s/mm²` |
| `(1024, 513)` | `2.55 / 8.0` | `hr-fixed` full (`64×A + 32×B`, 1-frame) | `~2.05 MGE` | `~1.54 mm²` | `~40.2 / 12.8 Gb/s` | `~26 / 8.3 Gb/s/mm²` |
| `(1024, 513)` | `2.55 / 8.0` | `hr-fixed` full (2-frame interleaved) | `~2.15 MGE` | `~1.62 mm²` | `~80.5 / 25.6 Gb/s` | `~50 / 16 Gb/s/mm²` |
| `(1024, 513)` | `3.19 / 19.5` (`chase`) | `chase-p4` full (`+0.21 dB` loss) | `~0.75 MGE` | `~0.56 mm²` | `~32.2 / 5.3 Gb/s` | `~57 / 9.5 Gb/s/mm²` |
| `(2048, 1025)` | `3.67 / 10.5` | `hr-fixed` 1/4-pool (`32×A + 16×B`) | `~1.08 MGE` | `~0.81 mm²` | `~14.0 / 4.9 Gb/s` | `~17 / 6.0 Gb/s/mm²` |
| `(2048, 1025)` | `3.67 / 10.5` | `hr-fixed` full (`128×A + 64×B`, 1-frame) | `~4.10 MGE` | `~3.08 mm²` | `~55.9 / 19.5 Gb/s` | `~18 / 6.3 Gb/s/mm²` |

*(For `hr-fixed` `(1024, 513)`, the measured `2.17` mean full iters at `2.50 dB` would increase average throughput a further ~17%.)*

**Reading these numbers.**

- **Average against worst case.** The `I_avg` figures assume early stopping with enough input buffering to ride out slow frames; that buffer is not costed. The published LDPC decoders below quote peak throughput at a fixed iteration count (e.g. 4). Against them the fairer figure is the `I_p99.9` one: the full single-frame `(1024, 513)` design then gives `~8 Gb/s/mm²`, below the 28 nm LDPC decoders' `~13 Gb/s/mm²`, and the 2-frame interleaved design `~16 Gb/s/mm²`, about level with them.
- **Clock budget.** One SISO pass is three table lookups, about 12–13 add/sub stages of 13–16 bits (for the `(32, 26)` component, `m = 5`) and a narrow `8 × 16` multiply (`t_lut · a_val`) in series, roughly 3–4 ns at 28 nm against the 2.5 ns that 2 cycles at 800 MHz allow. Expect 3–4 cycles per half-iteration, or a lower clock: up to ~1.5–2× less throughput than tabulated.
- **Wiring.** A fully parallel decoder routes `2·n·Q_msg ≈ 12k` message wires through the irregular GF-inversion permutation. Fully parallel LDPC decoders are routing-limited, so the `0.75 µm²/GE` density likely understates the full-parallel areas; the 1/4-pool designs are less exposed.

### Published 28 nm / 90 nm ASIC reference points

| Reference Decoder | Node | Config | Area / Gates | Throughput | Area Eff. | Source |
| :--- | :---: | :--- | :---: | :---: | :---: | :--- |
| 5G NR LDPC generalized AMS (EPFL) | `28 nm` FD-SOI | Peak @ 4 iters | `1.82 mm²` | `24.42 Gb/s` | `13.40 Gb/s/mm²` | [arXiv 2310.15801](https://arxiv.org/abs/2310.15801v2) |
| 5G NR LDPC multi-mode flooding | `28 nm` | `526 MHz`, `Z=96` | `1.03 mm²` | `13.46 Gb/s` | `13.07 Gb/s/mm²` | [arXiv 2102.13228](https://arxiv.org/abs/2102.13228) |
| 5G Polar `SCL-8` node-based `(1024, 512)` | `28 nm` FD-SOI | `692 MHz`, `L=8` | `1.28 mm²` | `3.34 Gb/s` | `2.61 Gb/s/mm²` | [IEEE 10663221](https://ieeexplore.ieee.org/document/10663221) |
| 5G Polar SR-List `SCL-8` | `28 nm` class | Synthesis, `L=8` | `~0.44 mm²` | `2.94 Gb/s` | `6.70 Gb/s/mm²` | [arXiv 2205.08857](https://arxiv.org/abs/2205.08857) |
| `(32, 26)²` TPC Chase-Pyndiah | `90 nm` | 6 iterations | `233 kGE` | `2.5 Gb/s` | — | Leroux et al., SiPS 2008 |
| Flexible eHamming TPC Chase `(8..128)` | `90 nm` | Chase SISO | `300 kGE` | `5.6 Gb/s` | — | Zhou et al., IEICE ELEX 2012 |

**Assessment of hardware fit:** On first-order operation, register and measured iteration counts, a 28 nm `hr-fixed` `HypercubeGldpc` decoder looks to be in the same class as published 28 nm 5G LDPC decoders (about `8–16 Gb/s/mm²` at the p99.9 iteration count for `n = 1024`, against their `~13`), and above 28 nm Polar `SCL-8` (`2.6–6.7 Gb/s/mm²`), without needing a CRC. That is an estimate pending RTL synthesis of a `(16, 11)` and a `(32, 26)` `hr-fixed` SISO, a timing check of the 2-cycle half-iteration, and place-and-route of the permutation; none of these has been done, so no exact `kGE`, clock, area or `pJ/bit` is claimed.

---

## 3. Patent & prior-art check on GLDPC & fixed-point FWHT (not legal advice)

Checked directly against Google Patents records (bibliographic status and independent claims):

- **US 7,168,028 B2** (*Ashikhmin & Litsyn, Lucent*, granted 2007-01-23): MAP decoding of binary Hamming codes via real-vector FWHT / sign-log-magnitude split. **Status: Expired – Fee Related** (adjusted expiration `2024-07-29`).
- **US 9,887,805 B2** (*Litsyn & Presman, Tsofun Algorithm Ltd.*, granted 2018-02-06): *"Device, system and method for efficient coset decoder by transform"*. **Status: Expired – Fee Related** (lapsed `2026-03-16`). Independent claim 1 covers transforming symbol probabilities to compose mutually exclusive coset probabilities and inverse transforming (sequential coset / polar kernels).
- **US 11,057,049 B2** (*Usatyuk, Polianskii, Vorobyev, Gaev, Svistunov, Kamenev; Huawei Technologies Co., Ltd.*, granted 2021-07-06): *"Generalized low-density parity check codes in digital communication system"*. **Status: Active** (anticipated expiration `2037-07-10`). Independent claims 1 (encoder) and 7 (decoder) explicitly claim lifting a HARQ QC-LDPC protomatrix and replacing parity-check rows with **Cordaro–Wagner component codes**. `HypercubeGldpc` does not use Cordaro–Wagner components or lifted QC-LDPC base matrices (it uses extended-Hamming `RM(2,4)` / `RM(3,5)` hypercube components with pure `GF(2^m)` inversion/Möbius wiring).
