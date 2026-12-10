# Notes for AI agents

This repository is measured more than it looks. Most "obvious" improvements have been tried,
and many verdicts flip once you change the operating point, the ensemble size or the
early-stop rules. Before you call a change good, bad or missing, do the reading and the checks
below. If you skip a check, say which one in your answer.

## Read before judging

- [`docs/ASSESSMENT.md`](docs/ASSESSMENT.md): where each code stands, its limits, what was set aside.
- [`docs/RESULTS.md`](docs/RESULTS.md) and the CSVs in [`docs/wer/`](docs/wer/): every measured curve.
  The RM ensemble tables say whether 0.7 or 0.8 measured them; don't mix the two.
- [`docs/DISTANCE.md`](docs/DISTANCE.md), [`docs/HARDWARE.md`](docs/HARDWARE.md): distance bounds,
  fixed point, hardware cost.
- [`CONTRIBUTING.md`](CONTRIBUTING.md): measurement rules and the scope of `src/`.
- The comments next to any constant you want to change. Thresholds in `src/cube_code.rs`
  (`EARLY_STOP_COST_RATIO`, `agreements_needed`, `NEST_LEVELS`) record what was measured.

## Before a verdict on a decoder change

1. **Split the errors first.** Run `examples/ml_bound.rs` at the setting you care about. If
   nearly all errors are ML errors (for example (128, 64) with `32×8`), no decoder change can
   help there. That does not carry over to other settings: at (128, 64) with `8×1`, three
   quarters of the errors are the decoder's.
2. **Compare on the same blocks.** Decode identical noisy words with both versions (fixed seeds)
   and compare error counts, with about 100 errors per point (`CONTRIBUTING.md`). Fewer than 50
   errors is a hint, not a result: a −21% on 230 errors became −16% on 1,357.
3. **Try more than one point:** several `(n, k)`, small and large ensembles (`8×1`, `8×4`,
   `32×8`). The flat ensemble (`n ≤ 256`) and the Plotkin-nested one (`n ≥ 512`) behave
   differently.
4. **Compare at equal decode time,** not only at equal copies. A schedule that wins at 8 copies
   may lose to random tilts given the same time.
5. **Check the early stops.** A change to how copies are made can make them agree on wrong
   words and trip the agreement stop, or it can be masked by it. Re-run with the stop relaxed
   before concluding either way.
6. **Check all four:** error rate; mean and p99.9 time on signal and on pure noise
   (`examples/realtime.rs`); zero allocations when warm (`tests/zero_alloc.rs`); and `no_std`
   (`cargo test --release --no-default-features` runs anywhere; CI also runs
   `cargo build --lib --no-default-features --target thumbv7em-none-eabihf`, which needs
   `rustup target add thumbv7em-none-eabihf`).
7. **Never quote a number you did not run or cannot point to** (a CSV row, a doc table, a
   commit message). Quote the setting with it.

## Constraints that are deliberate

- **Published techniques only in `src/`**, per `CONTRIBUTING.md`. PAC, the 5G NR polar
  construction and RM with a CRC on the parity shell are comparison baselines only
  (`benches/polar_5g.rs`). Single-bit pinning retries for GLDPC were removed under this policy
  (`docs/ASSESSMENT.md`). Their absence is not a gap; don't propose adding them.
- **Known patent nearby:** Huawei US12199635B2 (application US20230387940A1), automorphism-based
  polar encoding and decoding. From summaries only, its claims cover polar codes whose frozen
  bits support upper-triangular affine automorphisms, decoded by an ensemble over that fixed
  set. Nobody here has read the claim text. Don't paraphrase it more broadly, and read the
  claims before using it to rule anything in or out.
- **Zero runtime dependencies, `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`.**
- **`CubeCode::decode` is bit-exact with the 2013 C++ program** (`tests/reference.rs`,
  `tests/cli.rs`). Don't "fix" its behaviour.
- **Experiments go in a separate git worktree and branch**, never as edits on `main`.

## Already tried

Each entry gives the setting it was measured at. Dead at one setting is not dead everywhere.

| Idea | Result | Source |
| :--- | :--- | :--- |
| Two agreeing copies to stop | 18% more word errors at (512, 130) | comment in `src/cube_code.rs` |
| Four agreements inside the Plotkin decoder (random tilts) | no change at (512, 256), (512, 130), (1024, 386); 6–15% slower | commit `9ee5d19` |
| Tilts by consecutive field rotations α⁰, α¹, … | more errors than random tilts ((255, 163) `8×1` at 3.5 dB: 5.9e-3 vs 4.1e-3; random rotations tie) | one-off Python model of the folding decoder, 2026-12-09, not committed |
| Spread tilts in a fixed order | no better than random; worse at (128, 64) `8×1` | one-off experiment, 2026-12-09, not committed |
| A distinct first-fold direction per copy | neutral below `n = 512`; −16% at (512, 256) `8×1`, but −5% (noise) at (1024, 386) `32×8` (both punctured, last LLR set to 0) | one-off experiment, 2026-12-09, not committed |
| Spread tilts aimed per block from reliabilities and feedback | 38–86% fewer errors, but superseded by the feedback tilts now in `src/`; no gain at (128, 64) at equal time | one-off experiment, 2026-12-09, not committed |
| Feedback tilts pinning two directions, stop after three agreements | correlated copies: (256, 163) `32×8` decoder errors 48 → 103; fixed by five agreements | commit `c26bbf8` |
| Affine-line LDPC on the 8×8×8 cube (`Ag3LineCode`) | no clear win over `ASCL128` or GLDPC | `docs/ASSESSMENT.md`, tag `ag3-final` |
| GLDPC + ordered-statistics decoding (Fossorier–Lin, order ≤ 2, up to 6 checkpoints) on BP failures | (512, 257) at 2.5 dB: WER 3.9e-3 → 6.2e-4, which ties `SCL8` but stays 3.7× behind `ASCL128`. Failures turn into silent wrong codewords: no score on the received word separates them (113 of 200 still undetected with a gate). Worst case 13–21 ms. The limit is the code (2 checks per bit, girth 6), not the decoder. Only variant worth revisiting: OSD behind a short CRC | branch `experiment/gldpc-osd`, 2026-12-03, not merged |
| `Ag2HammingCode`: Euclidean-geometry LDPC on AG(2, 32), `n = 1024`, flooding min-sum | matched GLDPC (1024, 513) (2.46–2.49 against 2.46 dB at WER 1e-4) at 2.6–3.2× the time, `d_min ≤ 32` | branch `experiment/eg-lines`, 2026-11-28, dropped |
| RM ensemble past `n = 512`: two Plotkin levels (`NEST_LEVELS = 2`), feedback tilts, `32×8` | (1024, 386): WER 1e-4 at about 2.24 dB against 2.35 with one level, 1.28 dB from the limit, at about 1.8× the time; still behind GLDPC (1024, 513)'s 1.12 dB and about 100× slower. (2048, 1024): WER 0.83 / 0.31 at 2.25 dB with one / two levels, at 50–360 ms per block; GLDPC (2048, 1025) is below 1e-4 there. The RM ensemble's useful range ends at `n = 512` | branch `experiment/rm-nest2`, 2026-12-09, not merged |
| Stronger GLDPC for `n = 1024–2048` (`gldpc-v2`): all-cube mixes of RM(2, 4) / RM(3, 5) / RM(4, 6) checks (A2), spatially coupled GLDPC (A3), and RM(2, 4) cubes mixed with light single-parity checks (A1) | Density evolution ruled out A2 (thresholds 0.13–1.53 dB worse than today's GLDPC) and A3 (too much rate lost below about 4,096 bits). A1 looked best on thresholds (up to 0.5 dB better), but four QC-lifted A1 codes with random lifts failed at finite length: WER 9e-3 to 6e-2 at 2.5 dB for (1024, 512), against 5e-5 for GLDPC (1024, 513), with 41–334 undetected errors in about 400, because single-parity checks joining bits of one cube leave codewords of weight 4–6 (GLDPC: `d_min ≥ 30`). Thresholds alone don't predict these lengths; a cube-aware lift was not tried | branch `experiment/gldpc-v2`, 2026-12-09 (`scripts/gldpc_exit_screen.py`, `examples/gldpc_v2_bench.rs`), not merged |

When you try something new, add a row: the idea, the setting, the numbers, and where the
data lives.
