//! Straight-line parity-check codes on the 3D finite-field cube `AG(3, 8)` (`8 × 8 × 8 = 512`),
//! using parallel bundles of 8-point affine lines (zero `XorShift` shuffles) and classical
//! flooding message passing (Gallager 1962; Chen & Fossorier 2002).
//!
//! Prior art & patent hygiene:
//! - Parallel-bundle affine-geometry LDPC construction: Kou, Lin & Fossorier (2001); Lin & Ryan (2009).
//! - Decoded with **classical flooding** normalized + offset min-sum (`alpha = 0.70, beta = 0.20`,
//!   per-edge message damping `0.75`) on calibrated channel LLRs with a correlation accept test
//!   and no schedule retries, avoiding row-layered LDPC scheduling (`US7730377`) and perturbed-retry
//!   patents.
//! - Using the Frobenius 9-orbit of line directions in `PG(2, 8)` ([`Ag3LineCode::frob9_512`]) gives
//!   `(512, 223)` (`10 <= d_min <= 32`; `WER = 10⁻⁴` at `~2.45 dB`, `0.90 dB` from the normal
//!   approximation, `0` pure-noise accepts in `1M` trials).

use alloc::{vec, vec::Vec};
use crate::{Bits, Error};

const LANES_16: usize = 16;
const Q8: usize = 8;

/// Minimum normalized correlation `Σ sign(c_i)·L_i / Σ |L_i|` for [`Ag3LineCode`] to accept a
/// converged word (rejects noise the decoder converges on; see `decode_into_scratch`).
pub const AG3_MIN_CORRELATION: f32 = 0.85;

/// Default Frobenius 9-orbit of line directions in `PG(2, 8)` for [`Ag3LineCode::frob9_512`].
/// Exhaustively verified arc in `PG(2, 8)` (no 3 directions coplanar).
pub const AG3_FROB9_DIRS: [usize; 9] = [5, 10, 20, 40, 7, 14, 28, 56, 39];

fn gf512_exp() -> [usize; 1022] {
    let mut exp = [0usize; 1022];
    let mut x = 1usize;
    for i in 0..511 {
        exp[i] = x;
        exp[i + 511] = x;
        x <<= 1;
        if x & 512 != 0 {
            x ^= 0x211;
        }
    }
    exp
}

fn build_systematic_rref(
    n: usize,
    mut rows: Vec<Vec<u64>>,
) -> (Vec<usize>, Vec<usize>, Vec<Vec<u64>>) {
    let words = n.div_ceil(64);
    let mut parity_cols = Vec::new();
    let mut info_cols = Vec::new();
    let mut rank = 0usize;
    for col in 0..n {
        let w = col >> 6;
        let bit = 1u64 << (col & 63);
        if let Some(piv) = (rank..rows.len()).find(|&r| (rows[r][w] & bit) != 0) {
            rows.swap(rank, piv);
            let piv_row = rows[rank].clone();
            for (r, row) in rows.iter_mut().enumerate() {
                if r != rank && (row[w] & bit) != 0 {
                    for j in 0..words {
                        row[j] ^= piv_row[j];
                    }
                }
            }
            parity_cols.push(col);
            rank += 1;
        } else {
            info_cols.push(col);
        }
    }
    let k = info_cols.len();
    let k_words = k.div_ceil(64);
    let mut parity_masks = Vec::with_capacity(rank);
    for row in rows.iter().take(rank) {
        let mut mask = vec![0u64; k_words];
        for (j, &col) in info_cols.iter().enumerate() {
            if (row[col >> 6] >> (col & 63)) & 1 != 0 {
                mask[j >> 6] |= 1u64 << (j & 63);
            }
        }
        parity_masks.push(mask);
    }
    (info_cols, parity_cols, parity_masks)
}

#[derive(Debug, Clone)]
struct LineBatch8 {
    pts: [[u16; LANES_16]; Q8],
}

/// Result of soft-decision straight-line decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineSoftDecision {
    pub message: Bits,
    pub codeword: Bits,
    pub converged: bool,
    pub iters: usize,
}

/// Reusable workspace for [`Ag3LineCode`] classical flooding soft decoding.
#[derive(Debug, Clone)]
pub struct Ag3Scratch {
    q_tot: Vec<f32>,
    q_next: Vec<f32>,
    /// Damped check-to-bit message per edge: `c2v[batch][j][lane]`.
    c2v: Vec<[[f32; LANES_16]; Q8]>,
}

impl Ag3Scratch {
    /// Inspect decoded bit `idx` after `decode_into_scratch` (positive LLR favors `1` / `true`).
    #[inline]
    pub fn bit(&self, idx: usize) -> bool {
        self.q_tot[idx] > 0.0
    }
}

/// 3D `AG(3, 8)` (`8 × 8 × 8 = 512`) straight-line `XOR = 0` code decoded with classical flooding OMS.
#[derive(Debug, Clone)]
pub struct Ag3LineCode {
    n: usize,
    k: usize,
    dirs: Vec<[LineBatch8; 4]>,
    info_cols: Vec<usize>,
    parity_cols: Vec<usize>,
    parity_masks: Vec<Vec<u64>>,
}

impl Ag3LineCode {
    /// Constructs the Frobenius 9-orbit `(512, 223)` 3D straight-line code (`10 <= d_min <= 32`).
    pub fn frob9_512() -> Self {
        Self::from_singer_dirs(&AG3_FROB9_DIRS)
    }

    /// Constructs an `AG(3, 8)` (`n = 512`) code from `PG(2, 8)` Singer direction indices (`0..73`).
    pub fn from_singer_dirs(singer_dirs: &[usize]) -> Self {
        let n = 512usize;
        let exp9 = gf512_exp();
        let mut dirs = Vec::with_capacity(singer_dirs.len());
        let mut rows: Vec<Vec<u64>> = Vec::new();

        for &d_idx in singer_dirs {
            let mut sub = [0usize; Q8];
            for u in 0..7 {
                sub[u + 1] = exp9[(d_idx % 73 + 73 * u) % 511];
            }
            let mut used = [false; 512];
            let mut raw_lines = [[0u16; Q8]; 64];
            let mut li = 0usize;
            for sh in 0..512 {
                if used[sh] {
                    continue;
                }
                let mut pts = [0u16; Q8];
                let mut row = vec![0u64; 8];
                for j in 0..Q8 {
                    let p = sh ^ sub[j];
                    used[p] = true;
                    pts[j] = p as u16;
                    row[p >> 6] |= 1u64 << (p & 63);
                }
                pts.sort_unstable();
                raw_lines[li] = pts;
                li += 1;
                rows.push(row);
            }
            let batches = core::array::from_fn(|bi| {
                let mut pts = [[0u16; LANES_16]; Q8];
                for k in 0..LANES_16 {
                    for j in 0..Q8 {
                        pts[j][k] = raw_lines[bi * LANES_16 + k][j];
                    }
                }
                LineBatch8 { pts }
            });
            dirs.push(batches);
        }

        let (info_cols, parity_cols, parity_masks) = build_systematic_rref(n, rows);

        Self {
            n,
            k: info_cols.len(),
            dirs,
            info_cols,
            parity_cols,
            parity_masks,
        }
    }

    pub fn codeword_len(&self) -> usize {
        self.n
    }

    pub fn message_len(&self) -> usize {
        self.k
    }

    pub fn scratch(&self) -> Ag3Scratch {
        let total_batches = self.dirs.len() * 4;
        Ag3Scratch {
            q_tot: vec![0.0; self.n],
            q_next: vec![0.0; self.n],
            c2v: vec![[[0.0; LANES_16]; Q8]; total_batches],
        }
    }

    pub fn encode(&self, msg: &[bool]) -> Result<Bits, Error> {
        if msg.len() != self.k {
            return Err(Error::Length {
                expected: self.k,
                got: msg.len(),
            });
        }
        let mut msg_packed = vec![0u64; self.k.div_ceil(64)];
        let mut cw = vec![false; self.n];
        for (j, &b) in msg.iter().enumerate() {
            if b {
                msg_packed[j >> 6] |= 1u64 << (j & 63);
                cw[self.info_cols[j]] = true;
            }
        }
        for (&pcol, mask) in self.parity_cols.iter().zip(&self.parity_masks) {
            let mut par = 0u32;
            for (&mw, &bw) in mask.iter().zip(&msg_packed) {
                par ^= (mw & bw).count_ones();
            }
            cw[pcol] = (par & 1) != 0;
        }
        Ok(cw)
    }

    pub fn is_valid_codeword(&self, bits: &[bool]) -> bool {
        if bits.len() != self.n {
            return false;
        }
        for batches in &self.dirs {
            for batch in batches {
                for k in 0..LANES_16 {
                    let mut p = false;
                    for j in 0..Q8 {
                        p ^= bits[batch.pts[j][k] as usize];
                    }
                    if p {
                        return false;
                    }
                }
            }
        }
        true
    }

    #[inline]
    fn syndromes_zero(&self, vals: &[f32]) -> bool {
        for batches in &self.dirs {
            for batch in batches {
                let mut xor_sgn = [0u32; LANES_16];
                for j in 0..Q8 {
                    let row = &batch.pts[j];
                    for k in 0..LANES_16 {
                        xor_sgn[k] ^= u32::from(vals[row[k] as usize] > 0.0);
                    }
                }
                if xor_sgn.iter().any(|&x| (x & 1) != 0) {
                    return false;
                }
            }
        }
        true
    }

    pub fn decode_soft(&self, llrs: &[f32], max_iters: usize) -> Result<LineSoftDecision, Error> {
        let mut sc = self.scratch();
        self.decode_soft_with_scratch(llrs, max_iters, &mut sc)
    }

    pub fn decode_soft_with_scratch(
        &self,
        llrs: &[f32],
        max_iters: usize,
        scratch: &mut Ag3Scratch,
    ) -> Result<LineSoftDecision, Error> {
        let (iters, converged) = self.decode_into_scratch(llrs, max_iters, scratch)?;
        let codeword: Bits = scratch.q_tot.iter().map(|&v| v > 0.0).collect();
        let message: Bits = self.info_cols.iter().map(|&col| codeword[col]).collect();
        Ok(LineSoftDecision {
            message,
            codeword,
            converged,
            iters,
        })
    }

    /// Classical flooding normalized + offset min-sum (`alpha = 0.70, beta = 0.20`), with each
    /// check-to-bit message damped (`0.75 · new + 0.25 · old`) and stored per edge, so every
    /// check subtracts exactly the message it sent last iteration.
    ///
    /// Expects calibrated channel LLRs (`2 * y / sigma^2`, positive favoring bit `1`).
    ///
    /// A converged word is accepted only if it flips at most `3n / 16` hard decisions **and** its
    /// normalized correlation `Σ sign(c_i)·L_i / Σ |L_i|` is at least [`AG3_MIN_CORRELATION`].
    /// Counting flips alone cannot reject noise: a random 512-bit word has about `2^67` codewords
    /// within 96 flips, and a working decoder finds one about `1.6e-3` of the time. Noise words
    /// the decoder accepts correlate at most `0.845` (1,591 of 1M), correct words at `2.25 dB`
    /// at least `0.856` (0.01st percentile).
    #[allow(clippy::manual_clamp, clippy::needless_range_loop)]
    pub fn decode_into_scratch(
        &self,
        llrs: &[f32],
        max_iters: usize,
        scratch: &mut Ag3Scratch,
    ) -> Result<(usize, bool), Error> {
        if llrs.len() != self.n {
            return Err(Error::Length {
                expected: self.n,
                got: llrs.len(),
            });
        }
        if self.syndromes_zero(llrs) {
            scratch.q_tot.copy_from_slice(llrs);
            return Ok((0, true));
        }

        let alpha = 0.70f32;
        let beta = 0.20f32;
        let damp = 0.75f32;
        let keep = 1.0 - damp;
        // 3 * n / 16 = 96 flips for n = 512 (mean flips at 2.4 dB is 56, std 7.1).
        let max_flips = (3 * self.n) / 16;

        scratch.q_tot.copy_from_slice(llrs);
        let total_batches = self.dirs.len() * 4;
        scratch.c2v[..total_batches].fill([[0.0; LANES_16]; Q8]);

        for iter in 1..=max_iters {
            scratch.q_next.copy_from_slice(llrs);

            for (d_idx, batches) in self.dirs.iter().enumerate() {
                let state_base = d_idx * 4;
                for (bi, batch) in batches.iter().enumerate() {
                    let st = state_base + bi;
                    let old = scratch.c2v[st];

                    let mut m1 = [1e30f32; LANES_16];
                    let mut m2 = [1e30f32; LANES_16];
                    let mut p1 = [0u32; LANES_16];
                    let mut ts = [0u32; LANES_16];
                    let mut v_sgn = [[0u32; LANES_16]; Q8];

                    for j in 0..Q8 {
                        let pts_j = &batch.pts[j];
                        let ju = j as u32;
                        let mut src = [0.0f32; LANES_16];
                        for k in 0..LANES_16 {
                            // Flooding: reads ONLY from the frozen iteration snapshot `q_tot`.
                            src[k] = scratch.q_tot[pts_j[k] as usize];
                        }
                        for k in 0..LANES_16 {
                            let v = src[k] - old[j][k];
                            let sbit = v.to_bits() & 0x8000_0000;
                            v_sgn[j][k] = sbit;
                            ts[k] ^= sbit;
                            let av = v.abs();
                            let lt = av < m1[k];
                            m2[k] = if lt { m1[k] } else { m2[k].min(av) };
                            p1[k] = if lt { ju } else { p1[k] };
                            m1[k] = m1[k].min(av);
                        }
                    }

                    let mut nm1 = [0.0f32; LANES_16];
                    let mut nm2 = [0.0f32; LANES_16];
                    for k in 0..LANES_16 {
                        nm1[k] = alpha * (m1[k] - beta).max(0.0);
                        nm2[k] = alpha * (m2[k] - beta).max(0.0);
                    }

                    // Iteration 1 has no old message (`old` is all zero), so its new message is
                    // taken undamped (`w_new = 1.0`).
                    let w_new = if iter == 1 { 1.0 } else { damp };
                    let mut msg = [[0.0f32; LANES_16]; Q8];
                    for j in 0..Q8 {
                        let ju = j as u32;
                        for k in 0..LANES_16 {
                            let r_mag = if p1[k] == ju { nm2[k] } else { nm1[k] };
                            let r_new = f32::from_bits(r_mag.to_bits() | (ts[k] ^ v_sgn[j][k]));
                            msg[j][k] = w_new * r_new + keep * old[j][k];
                        }
                    }
                    for j in 0..Q8 {
                        let pts_j = &batch.pts[j];
                        for k in 0..LANES_16 {
                            // Flooding: accumulates ONLY into `q_next`.
                            scratch.q_next[pts_j[k] as usize] += msg[j][k];
                        }
                    }
                    scratch.c2v[st] = msg;
                }
            }

            core::mem::swap(&mut scratch.q_tot, &mut scratch.q_next);

            if self.syndromes_zero(&scratch.q_tot) {
                let (mut flips, mut corr, mut mass) = (0usize, 0.0f32, 0.0f32);
                for (&q, &l) in scratch.q_tot.iter().zip(llrs) {
                    flips += usize::from((q > 0.0) != (l > 0.0));
                    corr += if q > 0.0 { l } else { -l };
                    mass += l.abs();
                }
                if flips <= max_flips && corr >= AG3_MIN_CORRELATION * mass {
                    return Ok((iter, true));
                }
                scratch.q_tot.copy_from_slice(llrs);
                return Ok((iter, false));
            }
        }

        scratch.q_tot.copy_from_slice(llrs);
        Ok((max_iters, false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xorshift(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }

    fn gaussian(s: &mut u64) -> f64 {
        let a = ((xorshift(s) >> 11) as f64 + 0.5) / ((1u64 << 53) as f64);
        let b = ((xorshift(s) >> 11) as f64 + 0.5) / ((1u64 << 53) as f64);
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }

    #[test]
    fn ag3_frob9_roundtrip_and_awgn() {
        let code = Ag3LineCode::frob9_512();
        assert_eq!(code.codeword_len(), 512);
        assert_eq!(code.message_len(), 223);
        let mut rng = 0x1234_5678_9ABC_DEF1u64;
        let rate = 223.0 / 512.0;
        let sigma = (1.0 / (2.0 * rate * 10f64.powf(2.9 / 10.0))).sqrt();
        let scale = (2.0 / (sigma * sigma)) as f32;

        for _ in 0..16 {
            let msg: Bits = (0..code.message_len())
                .map(|_| xorshift(&mut rng) & 1 != 0)
                .collect();
            let cw = code.encode(&msg).unwrap();
            assert!(code.is_valid_codeword(&cw));
            let llrs: Vec<f32> = cw
                .iter()
                .map(|&b| scale * ((if b { 1.0 } else { -1.0 }) + sigma * gaussian(&mut rng)) as f32)
                .collect();
            let dec = code.decode_soft(&llrs, 50).unwrap();
            assert!(dec.converged);
            assert_eq!(dec.message, msg);
            assert_eq!(dec.codeword, cw);
        }
    }

    #[test]
    fn ag3_rejects_pure_noise() {
        let code = Ag3LineCode::frob9_512();
        let mut scratch = code.scratch();
        let mut rng = 0xDEAD_BEEF_CAFE_0001u64;
        let rate = 223.0 / 512.0;
        let sigma = (1.0 / (2.0 * rate * 10f64.powf(2.5 / 10.0))).sqrt();
        let scale = (2.0 / (sigma * sigma)) as f32;
        let mut llrs = vec![0.0f32; 512];

        for _ in 0..500 {
            for slot in llrs.iter_mut() {
                *slot = scale * ((sigma * gaussian(&mut rng)) as f32);
            }
            let (_, converged) = code.decode_into_scratch(&llrs, 50, &mut scratch).unwrap();
            assert!(!converged, "pure noise falsely accepted as valid Ag3 codeword");
        }
    }
}
