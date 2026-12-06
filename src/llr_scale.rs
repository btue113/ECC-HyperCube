//! Blind LLR scaling for decoders that need correctly sized LLRs (`HypercubeGldpc`).
//!
//! A receiver forms BPSK LLRs as `2y/σ²`, which needs the noise variance `σ²`. If its estimate is
//! off, every LLR is off by the same factor. Min-sum decoders such as the RM ensemble do not care,
//! but `HypercubeGldpc`'s exact tanh-domain update does: an estimate off by 6 dB costs it 1.4–2.3 dB
//! (see `docs/RESULTS.md`, "Wrong noise estimate").
//!
//! [`LlrScaleEstimator`] removes the dependence. Given LLRs `L = c·y` with any unknown positive `c`,
//! it estimates the signal amplitude `A` and noise variance `N` of the block in the LLR domain from
//! its second and fourth moments (the M2M4 estimator; Pauluzzi & Beaulieu, 2000) and rescales the
//! LLRs by `2A/N`, which turns them into `2y/σ²`. The result does not depend on `c`, so any fixed
//! LLR scale, including a wrong `σ²` or raw matched-filter samples, decodes the same.
//!
//! From one block the estimate is noisy: at `n = 256` and a per-symbol SNR near −1 dB it is off by
//! about ±0.8 dB (one standard deviation), which costs short rate-3/8 GLDPC codes 0.2–0.3 dB.
//! Averaging the moments over recent blocks, as a receiver tracking a slowly varying noise level
//! would, removes that loss: [`LlrScaleEstimator::new`] keeps about 10 blocks.

/// Estimates the LLR scale of BPSK blocks and rescales them to `2y/σ²`.
///
/// ```
/// use ecc_hypercube::{GldpcRate, HypercubeGldpc, LlrScaleEstimator};
///
/// let code = HypercubeGldpc::new(512, GldpcRate::Rate1_2)?;
/// let mut est = LlrScaleEstimator::new();
/// let codeword = code.encode(&vec![true; code.message_len()])?;
/// // LLRs on an arbitrary scale: here noiseless, so any positive factor is right
/// let mut llrs: Vec<f32> = codeword.iter().map(|&b| if b { 0.3 } else { -0.3 }).collect();
/// est.rescale(&mut llrs);
/// let d = code.decode_soft(&llrs, 50)?;
/// assert!(d.converged);
/// # Ok::<(), ecc_hypercube::Error>(())
/// ```
#[derive(Clone, Debug)]
pub struct LlrScaleEstimator {
    keep: f64,
    moments: Option<(f64, f64)>,
}

impl Default for LlrScaleEstimator {
    fn default() -> Self {
        Self::new()
    }
}

impl LlrScaleEstimator {
    /// Tracks the noise level across blocks: each block's moments are averaged with the running
    /// ones with weight 0.1 (about the last 10 blocks). Use this when consecutive blocks see a
    /// similar channel.
    pub fn new() -> Self {
        Self::with_memory(0.9)
    }

    /// Estimates every block on its own. Use this when the channel changes from block to block;
    /// it is accurate to about ±0.5 dB at `n ≥ 1024` or rate 1/2, less on short low-rate blocks.
    pub fn per_block() -> Self {
        Self::with_memory(0.0)
    }

    /// `keep` (clamped to `0.0..=0.999`) is the weight the running moments keep at each block:
    /// 0 estimates every block on its own, 0.9 averages about the last 10 blocks.
    pub fn with_memory(keep: f64) -> Self {
        let keep = if keep.is_nan() {
            0.0
        } else {
            keep.clamp(0.0, 0.999)
        };
        Self {
            keep,
            moments: None,
        }
    }

    /// Forgets the blocks seen so far, e.g. after a change of channel.
    pub fn reset(&mut self) {
        self.moments = None;
    }

    /// Adds the block to the estimate and multiplies `llrs` in place by the factor that makes
    /// them `2y/σ²`. Returns that factor. Blocks with no usable signal (empty, all zero, or
    /// non-finite) are left unchanged and do not move the estimate; the factor is then 1.
    pub fn rescale(&mut self, llrs: &mut [f32]) -> f32 {
        let factor = self.update(llrs);
        if factor != 1.0 {
            for v in llrs.iter_mut() {
                *v *= factor;
            }
        }
        factor
    }

    /// Like [`rescale`](Self::rescale), but only returns the factor and leaves `llrs` unchanged.
    pub fn update(&mut self, llrs: &[f32]) -> f32 {
        if llrs.is_empty() {
            return 1.0;
        }
        let (mut m2, mut m4) = (0.0f64, 0.0f64);
        for &l in llrs {
            let l2 = l as f64 * l as f64;
            m2 += l2;
            m4 += l2 * l2;
        }
        let n = llrs.len() as f64;
        let (m2, m4) = (m2 / n, m4 / n);
        if !(m2 > 0.0 && m2.is_finite() && m4.is_finite()) {
            return 1.0;
        }
        let (m2, m4) = match self.moments {
            Some((a, b)) => (
                self.keep * a + (1.0 - self.keep) * m2,
                self.keep * b + (1.0 - self.keep) * m4,
            ),
            None => (m2, m4),
        };
        self.moments = Some((m2, m4));
        factor_from_moments(m2, m4)
    }
}

/// `2A/N` from the LLR-domain moments of `A·s + w`, `s = ±1`, `w ~ N(0, N)`:
/// `M2 = A² + N` and `M4 = A⁴ + 6A²N + 3N²`, so `3·M2² − M4 = 2A⁴`.
fn factor_from_moments(m2: f64, m4: f64) -> f32 {
    let a4 = (3.0 * m2 * m2 - m4) / 2.0;
    // At very low SNR the sample moments can give a4 <= 0; treat the block as 0 dB then.
    let a2 = if a4 > 0.0 {
        sqrt(a4).min(0.999 * m2)
    } else {
        0.5 * m2
    };
    let noise = (m2 - a2).max(1e-3 * m2);
    (2.0 * sqrt(a2) / noise) as f32
}

/// Square root for `x >= 0` without `std` (Newton's method from a bit-level first guess).
fn sqrt(x: f64) -> f64 {
    if x.is_nan() || x <= 0.0 {
        return 0.0;
    }
    let mut r = f64::from_bits((x.to_bits() >> 1) + 0x1FF8_0000_0000_0000);
    for _ in 0..6 {
        r = 0.5 * (r + x / r);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    struct XorShift64(u64);
    impl XorShift64 {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }
    }

    fn gaussian(rng: &mut XorShift64) -> f64 {
        let a = ((rng.next() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64);
        let b = ((rng.next() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64);
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }

    /// One block of exact LLRs `2y/σ²` at Eb/N0 `db` and rate `k/n`.
    fn block(rng: &mut XorShift64, n: usize, k: usize, db: f64) -> Vec<f32> {
        let sigma2 = 1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0));
        let sigma = sigma2.sqrt();
        (0..n)
            .map(|_| {
                let s = if rng.next() & 1 == 1 { 1.0 } else { -1.0 };
                (2.0 * (s + sigma * gaussian(rng)) / sigma2) as f32
            })
            .collect()
    }

    fn db(factor: f32) -> f64 {
        10.0 * (factor as f64).log10()
    }

    #[test]
    fn sqrt_matches() {
        for &x in &[1e-12, 0.25, 1.0, 2.0, 3.0, 1e6, 1e300] {
            let r = sqrt(x);
            assert!((r * r - x).abs() <= 1e-12 * x, "{x}");
        }
        assert_eq!(sqrt(0.0), 0.0);
        assert_eq!(sqrt(-1.0), 0.0);
    }

    #[test]
    fn result_does_not_depend_on_input_scale() {
        let mut rng = XorShift64(7);
        let base = block(&mut rng, 1024, 513, 2.5);
        let reference = {
            let mut v = base.clone();
            LlrScaleEstimator::per_block().rescale(&mut v);
            v
        };
        for c in [0.01f32, 0.25, 4.0, 100.0] {
            let mut v: Vec<f32> = base.iter().map(|&l| l * c).collect();
            LlrScaleEstimator::per_block().rescale(&mut v);
            for (a, b) in v.iter().zip(&reference) {
                assert!((a - b).abs() <= 1e-4 * b.abs().max(1.0), "scale {c}");
            }
        }
    }

    #[test]
    fn per_block_estimate_is_close_at_rate_half() {
        // exact LLRs need factor 1; one block of n = 1024 at 2.5 dB is within about ±1.5 dB
        let mut rng = XorShift64(11);
        let mut worst: f64 = 0.0;
        for _ in 0..200 {
            let mut v = block(&mut rng, 1024, 513, 2.5);
            worst = worst.max(db(LlrScaleEstimator::per_block().rescale(&mut v)).abs());
        }
        assert!(worst < 1.5, "worst per-block error {worst:.2} dB");
    }

    #[test]
    fn tracking_converges_on_short_low_rate_blocks() {
        // n = 256 at about -0.7 dB per symbol: one block can be off by 2 dB, ten average to ±0.5
        let mut rng = XorShift64(13);
        let mut est = LlrScaleEstimator::new();
        let mut last = 0.0;
        for _ in 0..100 {
            let mut v = block(&mut rng, 256, 97, 3.5);
            last = db(est.rescale(&mut v));
        }
        assert!(last.abs() < 0.6, "tracked error {last:.2} dB");
    }

    #[test]
    fn degenerate_blocks_are_left_alone() {
        let mut est = LlrScaleEstimator::new();
        assert_eq!(est.rescale(&mut []), 1.0);
        let mut zeros = [0.0f32; 16];
        assert_eq!(est.rescale(&mut zeros), 1.0);
        assert_eq!(zeros, [0.0; 16]);
        let mut bad = [f32::NAN, 1.0, -1.0];
        assert_eq!(est.rescale(&mut bad), 1.0);
        assert!(est.moments.is_none());
        // noiseless: finite, positive factor
        let mut clean = [1.0f32, -1.0, 1.0, -1.0];
        let f = est.rescale(&mut clean);
        assert!(f.is_finite() && f > 0.0);
    }
}
