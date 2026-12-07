//! Hypercube Generalized LDPC (GLDPC) codes with exact-MAP Hartmann-Rudolph FWHT SISO decoding.
//!
//! Each codeword bit sits on a ring of `na = n / 16` 4D hypercubes `(a, x)` (`x ∈ GF(16)`) and
//! participates in two extended-Hamming hypercube check nodes (Tanner 1981):
//! - **Rate 3/8** (`GldpcRate::Rate3_8`): Group A = `RM(2, 4) = (16, 11)` 4-cubes,
//!   Group B = `RM(2, 4) = (16, 11)` 4-cubes (`(256, 97)`, `(512, 193)`, `(1024, 385)`, `(2048, 769)`).
//! - **Rate 1/2** (`GldpcRate::Rate1_2`): Group A = `RM(2, 4) = (16, 11)` 4-cubes,
//!   Group B = `RM(3, 5) = (32, 26)` 5-cubes (`(512, 257)`, `(1024, 513)`, `(2048, 1025)`).
//!
//! Group B connects to Group A via **pure finite-field multiplicative inversion** (`z ↦ z⁻¹`,
//! `0 ↦ 0` — zero PRNG shuffles, zero quadratic polynomials):
//! 1. Invert the local B-cube coordinate `s = y⁻¹` in `GF(16)` (`x⁴ + x + 1`) or `GF(32)` (`x⁵ + x² + 1`),
//!    bending `GF(2)`-affine 4-flats so weight-4 component words cannot form `4 × 4` product traps.
//! 2. Scatter subcube offsets via `(s ⊕ 1)⁻¹` in `GF(2^k)` (`k = ⌊log₂ na⌋` for `Rate3_8`, or
//!    `(t ⊕ 1)⁻¹` in `GF(2^⌊log₂ nb⌋)` paired with `s & 1` for `Rate1_2`), guaranteeing 16 or 32
//!    distinct A-cubes per B-cube (zero 4-cycles / girth ≥ 6).
//! 3. Apply the subcube-indexed `GF(16)` Möbius twist `x = ((a % 15) + 1) · (t ⊕ (a & 15))⁻¹`,
//!    whose `(scale, shift)` pair is unique for every `a < 240` by `gcd(15, 16) = 1`.
//!
//! Every check node is decoded with exact-MAP soft-in/soft-out (Hartmann & Rudolph 1976)
//! directly in the `tanh(-L/2)` domain using a 4- or 5-stage Walsh product butterfly and
//! fast Walsh-Hadamard transform (FWHT) over 8 hypercubes in lockstep (`[f32; 8]`).
//! Zero `tanh()` or `ln()` calls appear inside the iteration loop.

use alloc::{vec, vec::Vec};
use crate::{Bits, Error};

/// Supported Hypercube GLDPC rate families.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GldpcRate {
    /// Group A = `RM(2, 4)` (16, 11), Group B = `RM(2, 4)` (16, 11). Exact rate ≈ 3/8.
    Rate3_8,
    /// Group A = `RM(2, 4)` (16, 11), Group B = `RM(3, 5)` (32, 26). Exact rate ≈ 1/2.
    Rate1_2,
}

/// Result of soft-decision GLDPC decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GldpcDecision {
    /// Decoded systematic message bits (length `k`).
    pub message: Bits,
    /// Decoded codeword bits (length `n`).
    pub codeword: Bits,
    /// Number of half-iterations executed (`0` if hard decisions already satisfied all checks).
    pub half_iters: usize,
    /// `true` if all Group-A and Group-B hypercube syndromes were zero.
    pub converged: bool,
}

/// Reusable scratch buffers for zero-allocation GLDPC decoding.
#[derive(Debug, Clone)]
pub struct GldpcScratch {
    t_ch: Vec<f32>,
    t_tot: Vec<f32>,
    t_a: Vec<f32>,
    t_b: Vec<f32>,
}

impl GldpcScratch {
    pub fn new(n: usize) -> Self {
        Self {
            t_ch: vec![0.0; n],
            t_tot: vec![0.0; n],
            t_a: vec![0.0; n],
            t_b: vec![0.0; n],
        }
    }

    /// Inspect decoded bit `i` after `decode_into_scratch`.
    #[inline]
    pub fn bit(&self, idx: usize) -> bool {
        self.t_tot[idx] < 0.0
    }

    /// Returns `true` if any bit in the decoded codeword is `1` (`true`).
    /// Useful for all-zero codeword AWGN benchmarks without unpacking `Bits`.
    #[inline]
    pub fn any_bit_one(&self) -> bool {
        self.t_tot.iter().any(|&v| v < 0.0)
    }
}

/// Most rescue attempts [`HypercubeGldpc::decode_with_rescue_into_scratch`] makes per block.
const RESCUE_MAX: usize = 64;

/// The `cap` least reliable distinct bits offered so far, sorted by `|LLR|` (fixed size, no heap).
struct RescueCandidates {
    bit: [u32; RESCUE_MAX],
    mag: [f32; RESCUE_MAX],
    pin: [f32; RESCUE_MAX],
    len: usize,
    cap: usize,
}

impl RescueCandidates {
    fn new(cap: usize) -> Self {
        Self {
            bit: [0; RESCUE_MAX],
            mag: [0.0; RESCUE_MAX],
            pin: [0.0; RESCUE_MAX],
            len: 0,
            cap,
        }
    }

    fn offer(&mut self, bit: usize, mag: f32) {
        if self.cap == 0 || (self.len == self.cap && mag >= self.mag[self.len - 1]) {
            return;
        }
        if self.bit[..self.len].contains(&(bit as u32)) {
            return;
        }
        let mut j = if self.len < self.cap {
            self.len += 1;
            self.len - 1
        } else {
            self.cap - 1
        };
        while j > 0 && self.mag[j - 1] > mag {
            self.bit[j] = self.bit[j - 1];
            self.mag[j] = self.mag[j - 1];
            j -= 1;
        }
        self.bit[j] = bit as u32;
        self.mag[j] = mag;
    }
}

/// Hypercube GLDPC code with systematic GF(2) encoding and Hartmann-Rudolph FWHT decoding.
#[derive(Debug, Clone)]
pub struct HypercubeGldpc {
    n: usize,
    k: usize,
    rate: GldpcRate,
    /// Group-B permutation in flat bit order (`0..n`).
    perm: Vec<usize>,
    /// Indices of the `k` systematic information bits in `0..n`.
    info_cols: Vec<usize>,
    /// Indices of the `n - k` parity bits in `0..n`.
    parity_cols: Vec<usize>,
    /// For each parity bit `p`, bitmask over `0..k` (in `u64` words) specifying which info bits XOR into `parity_cols[p]`.
    parity_masks: Vec<Vec<u64>>,
}

#[inline(always)]
fn is_valid_ehamming16(bits: u32) -> bool {
    let p0 = bits.count_ones();
    let p1 = (bits & 0xAAAA).count_ones();
    let p2 = (bits & 0xCCCC).count_ones();
    let p3 = (bits & 0xF0F0).count_ones();
    let p4 = (bits & 0xFF00).count_ones();
    ((p0 | p1 | p2 | p3 | p4) & 1) == 0
}

#[inline(always)]
fn is_valid_ehamming32(bits: u32) -> bool {
    let p0 = bits.count_ones();
    let p1 = (bits & 0xAAAA_AAAA).count_ones();
    let p2 = (bits & 0xCCCC_CCCC).count_ones();
    let p3 = (bits & 0xF0F0_F0F0).count_ones();
    let p4 = (bits & 0xFF00_FF00).count_ones();
    let p5 = (bits & 0xFFFF_0000).count_ones();
    ((p0 | p1 | p2 | p3 | p4 | p5) & 1) == 0
}

/// Branchless, vectorizable `tanh(x)` via Padé `[5/4]` on `x/2` + exact half-angle doubling
/// `2*n*d / (d^2 + n^2)`. Strictly in `(-1, 1)` and accurate to `< 1.4e-6` on `[-5.2, 5.2]`.
#[inline(always)]
fn fast_tanh_f32(x: f32) -> f32 {
    let u = 0.5 * x.clamp(-5.2, 5.2);
    let u2 = u * u;
    let n = u * (945.0 + u2 * (105.0 + u2));
    let d = 945.0 + u2 * (420.0 + 15.0 * u2);
    (2.0 * n * d) / (d * d + n * n)
}

#[inline(always)]
fn clamp_t(v: f32) -> f32 {
    v.abs().clamp(1e-4, 0.99995).copysign(v)
}

/// Hartmann-Rudolph (1976) exact-MAP SISO in pure `tanh` domain for 8 `RM(2, 4) = (16, 11)` 4-cubes.
#[inline]
fn hr_map_siso_tanh_16x8(t_in: &[[f32; 8]; 16], t_ext: &mut [[f32; 8]; 16]) {
    let mut e = *t_in;
    let mut o = [[1.0f32; 8]; 16];

    let mut half = 1usize;
    while half < 16 {
        let mut base = 0;
        while base < 16 {
            for i in 0..half {
                let i0 = base + i;
                let i1 = base + half + i;
                for k in 0..8 {
                    let e0 = e[i0][k];
                    let o0 = o[i0][k];
                    let e1 = e[i1][k];
                    let o1 = o[i1][k];
                    e[i0][k] = e0 * e1;
                    o[i0][k] = o0 * o1;
                    e[i1][k] = e0 * o1;
                    o[i1][k] = o0 * e1;
                }
            }
            base += 2 * half;
        }
        half *= 2;
    }

    let mut s0 = [0.0f32; 8];
    let mut w = [[0.0f32; 8]; 16];
    for a in 0..16 {
        for k in 0..8 {
            s0[k] += o[a][k] + e[a][k];
            w[a][k] = o[a][k] - e[a][k];
        }
    }

    let mut half = 1usize;
    while half < 16 {
        let mut base = 0;
        while base < 16 {
            for i in 0..half {
                let i0 = base + i;
                let i1 = base + half + i;
                for k in 0..8 {
                    let u = w[i0][k];
                    let v = w[i1][k];
                    w[i0][k] = u + v;
                    w[i1][k] = u - v;
                }
            }
            base += 2 * half;
        }
        half *= 2;
    }

    for x in 0..16 {
        for k in 0..8 {
            let num = s0[k] - w[x][k];
            let den = t_in[x][k] * (s0[k] + w[x][k]);
            let v = if den.abs() > 1e-12 { num / den } else { 0.0 };
            t_ext[x][k] = v.clamp(-0.99995, 0.99995);
        }
    }
}

/// Hartmann-Rudolph (1976) exact-MAP SISO in pure `tanh` domain for 8 `RM(3, 5) = (32, 26)` 5-cubes.
#[inline]
fn hr_map_siso_tanh_32x8(t_in: &[[f32; 8]; 32], t_ext: &mut [[f32; 8]; 32]) {
    let mut e = *t_in;
    let mut o = [[1.0f32; 8]; 32];

    let mut half = 1usize;
    while half < 32 {
        let mut base = 0;
        while base < 32 {
            for i in 0..half {
                let i0 = base + i;
                let i1 = base + half + i;
                for k in 0..8 {
                    let e0 = e[i0][k];
                    let o0 = o[i0][k];
                    let e1 = e[i1][k];
                    let o1 = o[i1][k];
                    e[i0][k] = e0 * e1;
                    o[i0][k] = o0 * o1;
                    e[i1][k] = e0 * o1;
                    o[i1][k] = o0 * e1;
                }
            }
            base += 2 * half;
        }
        half *= 2;
    }

    let mut s0 = [0.0f32; 8];
    let mut w = [[0.0f32; 8]; 32];
    for a in 0..32 {
        for k in 0..8 {
            s0[k] += o[a][k] + e[a][k];
            w[a][k] = o[a][k] - e[a][k];
        }
    }

    let mut half = 1usize;
    while half < 32 {
        let mut base = 0;
        while base < 32 {
            for i in 0..half {
                let i0 = base + i;
                let i1 = base + half + i;
                for k in 0..8 {
                    let u = w[i0][k];
                    let v = w[i1][k];
                    w[i0][k] = u + v;
                    w[i1][k] = u - v;
                }
            }
            base += 2 * half;
        }
        half *= 2;
    }

    for x in 0..32 {
        for k in 0..8 {
            let num = s0[k] - w[x][k];
            let den = t_in[x][k] * (s0[k] + w[x][k]);
            let v = if den.abs() > 1e-12 { num / den } else { 0.0 };
            t_ext[x][k] = v.clamp(-0.99995, 0.99995);
        }
    }
}

/// Carry-less multiplication in `GF(2^deg)` modulo `poly` (`0x13` for `GF(16)`, `0x25` for `GF(32)`).
#[inline]
fn gf_mul(mut a: usize, mut b: usize, deg: u32, poly: usize) -> usize {
    let mask = (1usize << deg) - 1;
    let hi_bit = 1usize << (deg - 1);
    let mut p = 0usize;
    for _ in 0..deg {
        if (b & 1) != 0 {
            p ^= a;
        }
        let hi = a & hi_bit;
        a = (a << 1) & mask;
        if hi != 0 {
            a ^= poly & mask;
        }
        b >>= 1;
    }
    p
}

/// Multiplicative inverse `x^(2^deg - 2)` in `GF(2^deg)` (`0 -> 0`).
#[inline]
fn gf_inv(x: usize, deg: u32, poly: usize) -> usize {
    if x == 0 {
        return 0;
    }
    let mut base = x;
    let mut acc = 1usize;
    let mut e = (1usize << deg) - 2;
    while e > 0 {
        if (e & 1) != 0 {
            acc = gf_mul(acc, base, deg, poly);
        }
        base = gf_mul(base, base, deg, poly);
        e >>= 1;
    }
    acc
}

/// Standard primitive polynomials over `GF(2)` for degrees `4..=20` (Peterson & Weldon 1972).
#[inline]
fn gf_poly(deg: u32) -> Option<usize> {
    Some(match deg {
        4 => 0x13,
        5 => 0x25,
        6 => 0x43,
        7 => 0x83,
        8 => 0x11D,
        9 => 0x211,
        10 => 0x409,
        11 => 0x805,
        12 => 0x1053,
        13 => 0x201B,
        14 => 0x402B,
        15 => 0x8003,
        16 => 0x1100B,
        17 => 0x20009,
        18 => 0x40081,
        19 => 0x80027,
        20 => 0x100009,
        _ => return None,
    })
}

/// Deterministic zero-4-cycle pure `GF`-inversion permutation connecting `na = n/16` `RM(2, 4)`
/// A-cubes and `na = n/16` `RM(2, 4)` B-cubes:
/// - `s = y⁻¹` in `GF(16)` (`x⁴ + x + 1`),
/// - `step = (s ⊕ 1)⁻¹` in `GF(2^⌊log₂ na⌋)`, `a = (b + step) mod na` (16 distinct A-cubes per B-cube),
/// - `x = ((a % 15) + 1) · (s ⊕ (a & 15))⁻¹` in `GF(16)`.
fn make_girth6_perm_16(n: usize) -> Result<Vec<usize>, Error> {
    let na = n / 16;
    let k = na.ilog2();
    let poly_k = gf_poly(k).ok_or(Error::Unsupported("HypercubeGldpc block length too large"))?;
    let mut perm = vec![0usize; n];
    for b in 0..na {
        for y in 0..16 {
            let s = gf_inv(y, 4, 0x13);
            let step = gf_inv(s ^ 1, k, poly_k);
            let a = (b + step) % na;
            let x = gf_mul((a % 15) + 1, gf_inv(s ^ (a & 15), 4, 0x13), 4, 0x13);
            perm[b * 16 + y] = a * 16 + x;
        }
    }
    Ok(perm)
}

/// Deterministic zero-4-cycle pure `GF`-inversion permutation connecting `na = n/16` `RM(2, 4)`
/// A-cubes and `nb = n/32` `RM(3, 5)` B-cubes:
/// - `s = y⁻¹` in `GF(32)` (`x⁵ + x² + 1`), `t = s >> 1` (`0..16` bijection on both parities of `s`),
/// - `step = ((t ⊕ 1)⁻¹ << 1) | (s & 1)` with `(t ⊕ 1)⁻¹` in `GF(2^⌊log₂ nb⌋)`,
///   `a = (2b + step) mod na` (16 even + 16 odd distinct A-cubes per B-cube),
/// - `x = ((a % 15) + 1) · (t ⊕ (a & 15))⁻¹` in `GF(16)`.
fn make_girth6_perm_16_32(n: usize) -> Result<Vec<usize>, Error> {
    let na = n / 16;
    let nb = n / 32;
    let k_half = nb.ilog2();
    let poly_kh =
        gf_poly(k_half).ok_or(Error::Unsupported("HypercubeGldpc block length too large"))?;
    let mut perm = vec![0usize; n];
    for b in 0..nb {
        for y in 0..32 {
            let s = gf_inv(y, 5, 0x25);
            let t = s >> 1;
            let step = (gf_inv(t ^ 1, k_half, poly_kh) << 1) | (s & 1);
            let a = (2 * b + step) % na;
            let x = gf_mul((a % 15) + 1, gf_inv(t ^ (a & 15), 4, 0x13), 4, 0x13);
            perm[b * 32 + y] = a * 16 + x;
        }
    }
    Ok(perm)
}

/// Build the combined parity-check matrix `H` and reduce it to RREF over GF(2) to obtain
/// systematic `(info_cols, parity_cols, parity_masks)`.
fn build_systematic_encoder(
    n: usize,
    perm: &[usize],
    rate: GldpcRate,
) -> (Vec<usize>, Vec<usize>, Vec<Vec<u64>>) {
    let words = n.div_ceil(64);
    let mut rows: Vec<Vec<u64>> = Vec::new();
    let masks16 = [0xFFFFu32, 0xAAAA, 0xCCCC, 0xF0F0, 0xFF00];
    for a in 0..(n / 16) {
        let base = a * 16;
        for &m in &masks16 {
            let mut row = vec![0u64; words];
            for i in 0..16 {
                if (m >> i) & 1 != 0 {
                    let idx = base + i;
                    row[idx / 64] |= 1u64 << (idx % 64);
                }
            }
            rows.push(row);
        }
    }
    match rate {
        GldpcRate::Rate3_8 => {
            for b in 0..(n / 16) {
                let base = b * 16;
                for &m in &masks16 {
                    let mut row = vec![0u64; words];
                    for i in 0..16 {
                        if (m >> i) & 1 != 0 {
                            let idx = perm[base + i];
                            row[idx / 64] |= 1u64 << (idx % 64);
                        }
                    }
                    rows.push(row);
                }
            }
        }
        GldpcRate::Rate1_2 => {
            let masks32 = [
                0xFFFF_FFFFu32,
                0xAAAA_AAAA,
                0xCCCC_CCCC,
                0xF0F0_F0F0,
                0xFF00_FF00,
                0xFFFF_0000,
            ];
            for b in 0..(n / 32) {
                let base = b * 32;
                for &m in &masks32 {
                    let mut row = vec![0u64; words];
                    for i in 0..32 {
                        if (m >> i) & 1 != 0 {
                            let idx = perm[base + i];
                            row[idx / 64] |= 1u64 << (idx % 64);
                        }
                    }
                    rows.push(row);
                }
            }
        }
    }

    let mut parity_cols = Vec::new();
    let mut info_cols = Vec::new();
    let mut rank = 0usize;
    for col in 0..n {
        let w = col / 64;
        let bit = 1u64 << (col % 64);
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
            if (row[col / 64] >> (col % 64)) & 1 != 0 {
                mask[j / 64] |= 1u64 << (j % 64);
            }
        }
        parity_masks.push(mask);
    }

    (info_cols, parity_cols, parity_masks)
}

impl HypercubeGldpc {
    /// Construct a Hypercube GLDPC code of length `n` and rate family `rate`.
    ///
    /// - `Rate3_8` requires `n >= 256` and `n % 128 == 0` (e.g. `512`, `1024`).
    /// - `Rate1_2` requires `n >= 512` and `n % 256 == 0` (e.g. `512`, `1024`).
    pub fn new(n: usize, rate: GldpcRate) -> Result<Self, Error> {
        let ok = match rate {
            GldpcRate::Rate3_8 => n >= 256 && n % 128 == 0,
            GldpcRate::Rate1_2 => n >= 512 && n % 256 == 0,
        };
        if !ok {
            return Err(Error::Unsupported(
                "invalid HypercubeGldpc block length for selected rate",
            ));
        }
        let perm = match rate {
            GldpcRate::Rate3_8 => make_girth6_perm_16(n)?,
            GldpcRate::Rate1_2 => make_girth6_perm_16_32(n)?,
        };
        let (info_cols, parity_cols, parity_masks) = build_systematic_encoder(n, &perm, rate);
        let k = info_cols.len();
        Ok(Self {
            n,
            k,
            rate,
            perm,
            info_cols,
            parity_cols,
            parity_masks,
        })
    }

    /// Group-B wiring for diagnostics: Group-B cube `b`, slot `j` (`j < 16` or `32`) holds codeword
    /// bit `group_b_order()[b * cube_len + j]`. Group-A cube `a` holds bits `16a..16a + 16`.
    #[doc(hidden)]
    pub fn group_b_order(&self) -> &[usize] {
        &self.perm
    }

    /// Codeword length `n`.
    pub fn codeword_len(&self) -> usize {
        self.n
    }

    /// Exact message length `k = n - rank(H)`.
    pub fn message_len(&self) -> usize {
        self.k
    }

    /// Rate family (`Rate3_8` or `Rate1_2`).
    pub fn rate(&self) -> GldpcRate {
        self.rate
    }

    /// Allocate a reusable scratch buffer for zero-allocation decoding.
    pub fn scratch(&self) -> GldpcScratch {
        GldpcScratch::new(self.n)
    }

    /// Systematically encode a `k`-bit message into an `n`-bit codeword.
    pub fn encode(&self, msg: &[bool]) -> Result<Bits, Error> {
        if msg.len() != self.k {
            return Err(Error::Length {
                expected: self.k,
                got: msg.len(),
            });
        }
        let k_words = self.k.div_ceil(64);
        let mut msg_packed = vec![0u64; k_words];
        let mut cw = vec![false; self.n];
        for (j, &bit) in msg.iter().enumerate() {
            if bit {
                msg_packed[j / 64] |= 1u64 << (j % 64);
                cw[self.info_cols[j]] = true;
            }
        }
        for (&pcol, mask) in self.parity_cols.iter().zip(&self.parity_masks) {
            let mut parity = 0u32;
            for (&mw, &bw) in mask.iter().zip(&msg_packed) {
                parity ^= (mw & bw).count_ones();
            }
            cw[pcol] = (parity & 1) != 0;
        }
        Ok(cw)
    }

    /// Extract the `k` systematic message bits from an `n`-bit codeword.
    pub fn extract_message(&self, codeword: &[bool]) -> Result<Bits, Error> {
        if codeword.len() != self.n {
            return Err(Error::Length {
                expected: self.n,
                got: codeword.len(),
            });
        }
        Ok(self.info_cols.iter().map(|&col| codeword[col]).collect())
    }

    /// Check whether all Group-A and Group-B hypercube parity constraints hold.
    pub fn is_valid_codeword(&self, bits: &[bool]) -> bool {
        if bits.len() != self.n {
            return false;
        }
        for a in 0..(self.n / 16) {
            let base = a * 16;
            let mut m = 0u32;
            for i in 0..16 {
                if bits[base + i] {
                    m |= 1u32 << i;
                }
            }
            if !is_valid_ehamming16(m) {
                return false;
            }
        }
        match self.rate {
            GldpcRate::Rate3_8 => {
                for b in 0..(self.n / 16) {
                    let base = b * 16;
                    let mut m = 0u32;
                    for i in 0..16 {
                        if bits[self.perm[base + i]] {
                            m |= 1u32 << i;
                        }
                    }
                    if !is_valid_ehamming16(m) {
                        return false;
                    }
                }
            }
            GldpcRate::Rate1_2 => {
                for b in 0..(self.n / 32) {
                    let base = b * 32;
                    let mut m = 0u32;
                    for i in 0..32 {
                        if bits[self.perm[base + i]] {
                            m |= 1u32 << i;
                        }
                    }
                    if !is_valid_ehamming32(m) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Soft-decision Hartmann-Rudolph FWHT decoding.
    ///
    /// Convention (matches [`crate::CubeCode::decode_soft`]):
    /// `llrs[i] > 0.0` favors bit `1` (`true`), `llrs[i] < 0.0` favors bit `0` (`false`).
    ///
    /// The decoder uses the LLR magnitudes, so they should be true LLRs (`2y/σ²` for BPSK/AWGN):
    /// a noise estimate off by more than about 3 dB costs error rate. If `σ²` is unknown or
    /// unreliable, rescale the LLRs first with [`crate::LlrScaleEstimator`].
    pub fn decode_soft(&self, llrs: &[f32], max_iters: usize) -> Result<GldpcDecision, Error> {
        let mut scratch = self.scratch();
        self.decode_soft_with_scratch(llrs, max_iters, &mut scratch)
    }

    /// Soft-decision decoding reusing `scratch` (still allocates the returned `Bits`).
    pub fn decode_soft_with_scratch(
        &self,
        llrs: &[f32],
        max_iters: usize,
        scratch: &mut GldpcScratch,
    ) -> Result<GldpcDecision, Error> {
        let (half_iters, converged) = self.decode_into_scratch(llrs, max_iters, scratch)?;
        let codeword: Bits = (0..self.n).map(|i| scratch.bit(i)).collect();
        let message: Bits = self.info_cols.iter().map(|&col| codeword[col]).collect();
        Ok(GldpcDecision {
            message,
            codeword,
            half_iters,
            converged,
        })
    }

    /// Zero-allocation soft decode into `scratch`. Returns `(half_iters, converged)`.
    pub fn decode_into_scratch(
        &self,
        llrs: &[f32],
        max_iters: usize,
        scratch: &mut GldpcScratch,
    ) -> Result<(usize, bool), Error> {
        if llrs.len() != self.n {
            return Err(Error::Length {
                expected: self.n,
                got: llrs.len(),
            });
        }
        debug_assert_eq!(scratch.t_ch.len(), self.n);
        if self.all_syndromes_zero_llr(llrs) {
            for (dst, &l) in scratch.t_tot.iter_mut().zip(llrs) {
                *dst = -l;
            }
            return Ok((0, true));
        }

        for (dst, &l) in scratch.t_ch.iter_mut().zip(llrs) {
            *dst = clamp_t(fast_tanh_f32(-0.5 * l));
        }
        Ok(self.run_bp_from_t_ch(max_iters, scratch))
    }

    /// Like [`decode_into_scratch`](Self::decode_into_scratch), but if belief propagation does not
    /// converge, retries with one bit pinned: up to `attempts` (at most 64) re-decodes of
    /// `attempt_iters` iterations each, stopping at the first that converges. Returns
    /// `(half_iters, converged)` with `half_iters` summed over every decode.
    ///
    /// The candidates are the bits of the components the failed decision leaves unsatisfied,
    /// least reliable channel LLR first; each attempt pins one of them hard to the opposite of
    /// the failed decision (a Chase-style search, Chase 1972, over BP). Floor failures leave a few
    /// wrong bits that BP cannot move; pinning one is usually enough to free the rest.
    ///
    /// It only runs on blocks plain decoding fails on, so the average time barely changes, but
    /// the worst case (pure noise, or a block it cannot fix) grows to `max_iters + attempts ×
    /// attempt_iters` iterations. A converged result still satisfies every check, so failures
    /// stay detected; whether a rescue lands on a wrong codeword is measured in
    /// `docs/RESULTS.md` ("Error floor"). Without convergence the bits in `scratch` are those of
    /// the last attempt.
    pub fn decode_with_rescue_into_scratch(
        &self,
        llrs: &[f32],
        max_iters: usize,
        attempts: usize,
        attempt_iters: usize,
        scratch: &mut GldpcScratch,
    ) -> Result<(usize, bool), Error> {
        let (mut half_iters, converged) = self.decode_into_scratch(llrs, max_iters, scratch)?;
        if converged || attempts == 0 || attempt_iters == 0 {
            return Ok((half_iters, converged));
        }
        let mut cand = RescueCandidates::new(attempts.min(RESCUE_MAX));
        for a in 0..(self.n / 16) {
            let base = a * 16;
            let mut bits = 0u32;
            for i in 0..16 {
                bits |= (scratch.t_tot[base + i].to_bits() >> 31) << i;
            }
            if !is_valid_ehamming16(bits) {
                for i in 0..16 {
                    cand.offer(base + i, llrs[base + i].abs());
                }
            }
        }
        let cube = match self.rate {
            GldpcRate::Rate3_8 => 16,
            GldpcRate::Rate1_2 => 32,
        };
        for b in 0..(self.n / cube) {
            let slots = &self.perm[b * cube..(b + 1) * cube];
            let mut bits = 0u32;
            for (i, &p) in slots.iter().enumerate() {
                bits |= (scratch.t_tot[p].to_bits() >> 31) << i;
            }
            let ok = if cube == 16 {
                is_valid_ehamming16(bits)
            } else {
                is_valid_ehamming32(bits)
            };
            if !ok {
                for &p in slots {
                    cand.offer(p, llrs[p].abs());
                }
            }
        }
        // pin direction from the failed decision: bit 1 (t < 0) is pinned towards 0 (t -> +1)
        for j in 0..cand.len {
            cand.pin[j] = if scratch.bit(cand.bit[j] as usize) {
                1.0
            } else {
                -1.0
            };
        }
        for j in 0..cand.len {
            let i = cand.bit[j] as usize;
            let original = scratch.t_ch[i];
            scratch.t_ch[i] = clamp_t(cand.pin[j]);
            let (h, ok) = self.run_bp_from_t_ch(attempt_iters, scratch);
            scratch.t_ch[i] = original;
            half_iters += h;
            if ok {
                return Ok((half_iters, true));
            }
        }
        Ok((half_iters, false))
    }

    fn run_bp_from_t_ch(&self, max_iters: usize, scratch: &mut GldpcScratch) -> (usize, bool) {
        if max_iters == 0 {
            // no iterations: the decision is the channel's (same sign convention), not the
            // previous block's
            scratch.t_tot.copy_from_slice(&scratch.t_ch);
            return (0, false);
        }
        scratch.t_a.fill(0.0);
        scratch.t_b.fill(0.0);

        let num_grps_a = self.n / 128;
        let mut in_a = [[0.0f32; 8]; 16];
        let mut ext_a = [[0.0f32; 8]; 16];
        let mut in_b16 = [[0.0f32; 8]; 16];
        let mut ext_b16 = [[0.0f32; 8]; 16];
        let mut in_b32 = [[0.0f32; 8]; 32];
        let mut ext_b32 = [[0.0f32; 8]; 32];
        let mut half_iters = 0usize;

        for iter in 0..max_iters {
            // Half-iter 1: Group A — RM(2, 4) = (16, 11), 8 cubes at a time.
            for grp in 0..num_grps_a {
                let gbase = grp * 128;
                if iter == 0 {
                    for x in 0..16 {
                        for k in 0..8 {
                            in_a[x][k] = scratch.t_ch[gbase + k * 16 + x];
                        }
                    }
                } else {
                    for x in 0..16 {
                        let mut tc = [0.0f32; 8];
                        let mut tb = [0.0f32; 8];
                        for k in 0..8 {
                            let idx = gbase + k * 16 + x;
                            tc[k] = scratch.t_ch[idx];
                            tb[k] = scratch.t_b[idx];
                        }
                        for k in 0..8 {
                            in_a[x][k] = clamp_t((tc[k] + tb[k]) / (1.0 + tc[k] * tb[k]));
                        }
                    }
                }
                hr_map_siso_tanh_16x8(&in_a, &mut ext_a);
                if iter == 0 {
                    for x in 0..16 {
                        for k in 0..8 {
                            let idx = gbase + k * 16 + x;
                            let ta = ext_a[x][k];
                            scratch.t_a[idx] = ta;
                            scratch.t_tot[idx] = in_a[x][k] + ta;
                        }
                    }
                } else {
                    for x in 0..16 {
                        for k in 0..8 {
                            let idx = gbase + k * 16 + x;
                            let ta = 0.75 * ext_a[x][k] + 0.25 * scratch.t_a[idx];
                            scratch.t_a[idx] = ta;
                            scratch.t_tot[idx] = in_a[x][k] + ta;
                        }
                    }
                }
            }
            half_iters += 1;
            if self.all_syndromes_zero_tanh(&scratch.t_tot) {
                return (half_iters, true);
            }

            // Half-iter 2: Group B — RM(2, 4) for Rate3_8 or RM(3, 5) for Rate1_2.
            match self.rate {
                GldpcRate::Rate3_8 => {
                    for grp in 0..num_grps_a {
                        let gbase = grp * 128;
                        for x in 0..16 {
                            let mut tc = [0.0f32; 8];
                            let mut ta = [0.0f32; 8];
                            for k in 0..8 {
                                let p = self.perm[gbase + k * 16 + x];
                                tc[k] = scratch.t_ch[p];
                                ta[k] = scratch.t_a[p];
                            }
                            for k in 0..8 {
                                in_b16[x][k] = clamp_t((tc[k] + ta[k]) / (1.0 + tc[k] * ta[k]));
                            }
                        }
                        hr_map_siso_tanh_16x8(&in_b16, &mut ext_b16);
                        if iter == 0 {
                            for x in 0..16 {
                                for k in 0..8 {
                                    let p = self.perm[gbase + k * 16 + x];
                                    let tb = ext_b16[x][k];
                                    scratch.t_b[p] = tb;
                                    scratch.t_tot[p] = in_b16[x][k] + tb;
                                }
                            }
                        } else {
                            for x in 0..16 {
                                for k in 0..8 {
                                    let p = self.perm[gbase + k * 16 + x];
                                    let tb = 0.75 * ext_b16[x][k] + 0.25 * scratch.t_b[p];
                                    scratch.t_b[p] = tb;
                                    scratch.t_tot[p] = in_b16[x][k] + tb;
                                }
                            }
                        }
                    }
                }
                GldpcRate::Rate1_2 => {
                    let num_grps_b = self.n / 256;
                    for grp in 0..num_grps_b {
                        let gbase = grp * 256;
                        for x in 0..32 {
                            let mut tc = [0.0f32; 8];
                            let mut ta = [0.0f32; 8];
                            for k in 0..8 {
                                let p = self.perm[gbase + k * 32 + x];
                                tc[k] = scratch.t_ch[p];
                                ta[k] = scratch.t_a[p];
                            }
                            for k in 0..8 {
                                in_b32[x][k] = clamp_t((tc[k] + ta[k]) / (1.0 + tc[k] * ta[k]));
                            }
                        }
                        hr_map_siso_tanh_32x8(&in_b32, &mut ext_b32);
                        if iter == 0 {
                            for x in 0..32 {
                                for k in 0..8 {
                                    let p = self.perm[gbase + k * 32 + x];
                                    let tb = ext_b32[x][k];
                                    scratch.t_b[p] = tb;
                                    scratch.t_tot[p] = in_b32[x][k] + tb;
                                }
                            }
                        } else {
                            for x in 0..32 {
                                for k in 0..8 {
                                    let p = self.perm[gbase + k * 32 + x];
                                    let tb = 0.75 * ext_b32[x][k] + 0.25 * scratch.t_b[p];
                                    scratch.t_b[p] = tb;
                                    scratch.t_tot[p] = in_b32[x][k] + tb;
                                }
                            }
                        }
                    }
                }
            }
            half_iters += 1;
            if self.all_syndromes_zero_tanh(&scratch.t_tot) {
                return (half_iters, true);
            }
        }
        (half_iters, false)
    }

    #[inline]
    fn all_syndromes_zero_llr(&self, ch: &[f32]) -> bool {
        for a in 0..(self.n / 16) {
            let base = a * 16;
            let mut bits = 0u32;
            for i in 0..16 {
                bits |= (((-ch[base + i]).to_bits()) >> 31) << i;
            }
            if !is_valid_ehamming16(bits) {
                return false;
            }
        }
        match self.rate {
            GldpcRate::Rate3_8 => {
                for b in 0..(self.n / 16) {
                    let base = b * 16;
                    let mut bits = 0u32;
                    for i in 0..16 {
                        bits |= (((-ch[self.perm[base + i]]).to_bits()) >> 31) << i;
                    }
                    if !is_valid_ehamming16(bits) {
                        return false;
                    }
                }
            }
            GldpcRate::Rate1_2 => {
                for b in 0..(self.n / 32) {
                    let base = b * 32;
                    let mut bits = 0u32;
                    for i in 0..32 {
                        bits |= (((-ch[self.perm[base + i]]).to_bits()) >> 31) << i;
                    }
                    if !is_valid_ehamming32(bits) {
                        return false;
                    }
                }
            }
        }
        true
    }

    #[inline]
    fn all_syndromes_zero_tanh(&self, t_tot: &[f32]) -> bool {
        for a in 0..(self.n / 16) {
            let base = a * 16;
            let mut bits = 0u32;
            for i in 0..16 {
                bits |= (t_tot[base + i].to_bits() >> 31) << i;
            }
            if !is_valid_ehamming16(bits) {
                return false;
            }
        }
        match self.rate {
            GldpcRate::Rate3_8 => {
                for b in 0..(self.n / 16) {
                    let base = b * 16;
                    let mut bits = 0u32;
                    for i in 0..16 {
                        bits |= (t_tot[self.perm[base + i]].to_bits() >> 31) << i;
                    }
                    if !is_valid_ehamming16(bits) {
                        return false;
                    }
                }
            }
            GldpcRate::Rate1_2 => {
                for b in 0..(self.n / 32) {
                    let base = b * 32;
                    let mut bits = 0u32;
                    for i in 0..32 {
                        bits |= (t_tot[self.perm[base + i]].to_bits() >> 31) << i;
                    }
                    if !is_valid_ehamming32(bits) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }

    #[test]
    fn gf_inversion_bijection_and_girth6() {
        for deg in 4..=20 {
            let poly = gf_poly(deg).unwrap();
            assert_eq!(gf_inv(0, deg, poly), 0);
            for x in 1..16usize {
                let inv = gf_inv(x, deg, poly);
                assert_eq!(gf_mul(x, inv, deg, poly), 1, "bad inverse at deg={deg}, x={x}");
            }
        }
        for &(n, rate) in &[
            (256, GldpcRate::Rate3_8),
            (384, GldpcRate::Rate3_8),
            (512, GldpcRate::Rate3_8),
            (640, GldpcRate::Rate3_8),
            (1024, GldpcRate::Rate3_8),
            (2048, GldpcRate::Rate3_8),
            (512, GldpcRate::Rate1_2),
            (768, GldpcRate::Rate1_2),
            (1024, GldpcRate::Rate1_2),
            (1536, GldpcRate::Rate1_2),
            (2048, GldpcRate::Rate1_2),
        ] {
            let code = HypercubeGldpc::new(n, rate).unwrap();
            let mut seen = vec![false; n];
            for &p in &code.perm {
                assert!(!seen[p], "duplicate vertex {p} at n={n}");
                seen[p] = true;
            }
            let na = n / 16;
            let b_sz = match rate {
                GldpcRate::Rate3_8 => 16,
                GldpcRate::Rate1_2 => 32,
            };
            let nb = n / b_sz;
            for b in 0..nb {
                let mut visited_a = vec![false; na];
                for y in 0..b_sz {
                    let a = code.perm[b * b_sz + y] / 16;
                    assert!(!visited_a[a], "4-cycle between A={a} and B={b} at n={n}");
                    visited_a[a] = true;
                }
            }
        }
    }

    #[test]
    fn rejects_pure_noise() {
        let mut rng = XorShift64(0xDEAD_BEEF_1234_5678);
        for &(n, rate) in &[
            (256, GldpcRate::Rate3_8),
            (512, GldpcRate::Rate1_2),
            (1024, GldpcRate::Rate1_2),
        ] {
            let code = HypercubeGldpc::new(n, rate).unwrap();
            let r = code.message_len() as f64 / n as f64;
            let sigma = (1.0 / (2.0 * r * 10f64.powf(2.5 / 10.0))).sqrt();
            let scale = (2.0 / (sigma * sigma)) as f32;
            let mut scratch = code.scratch();
            let mut llrs = vec![0.0f32; n];
            for _ in 0..300 {
                for slot in llrs.iter_mut() {
                    *slot = scale * ((sigma * gaussian(&mut rng)) as f32);
                }
                let (_, converged) = code.decode_into_scratch(&llrs, 50, &mut scratch).unwrap();
                assert!(!converged, "pure noise falsely accepted at n={n}");
            }
        }
    }

    #[test]
    fn exact_dimensions() {
        assert_eq!(HypercubeGldpc::new(256, GldpcRate::Rate3_8).unwrap().message_len(), 97);
        assert_eq!(HypercubeGldpc::new(512, GldpcRate::Rate3_8).unwrap().message_len(), 193);
        assert_eq!(HypercubeGldpc::new(1024, GldpcRate::Rate3_8).unwrap().message_len(), 385);
        assert_eq!(HypercubeGldpc::new(2048, GldpcRate::Rate3_8).unwrap().message_len(), 769);
        assert_eq!(HypercubeGldpc::new(512, GldpcRate::Rate1_2).unwrap().message_len(), 257);
        assert_eq!(HypercubeGldpc::new(1024, GldpcRate::Rate1_2).unwrap().message_len(), 513);
        assert_eq!(HypercubeGldpc::new(2048, GldpcRate::Rate1_2).unwrap().message_len(), 1025);
        assert!(HypercubeGldpc::new(128, GldpcRate::Rate3_8).is_err());
        assert!(HypercubeGldpc::new(256, GldpcRate::Rate1_2).is_err());
    }

    #[test]
    fn systematic_encode_and_noisy_decode_round_trip() {
        let mut rng = XorShift64(0xCAFE_BABE_1234_5678);
        for &(n, rate) in &[
            (256, GldpcRate::Rate3_8),
            (512, GldpcRate::Rate3_8),
            (1024, GldpcRate::Rate3_8),
            (2048, GldpcRate::Rate3_8),
            (512, GldpcRate::Rate1_2),
            (1024, GldpcRate::Rate1_2),
            (2048, GldpcRate::Rate1_2),
        ] {
            let code = HypercubeGldpc::new(n, rate).unwrap();
            let msg: Bits = (0..code.message_len()).map(|_| (rng.next() & 1) != 0).collect();
            let cw = code.encode(&msg).unwrap();
            assert!(code.is_valid_codeword(&cw));
            assert_eq!(code.extract_message(&cw).unwrap(), msg);

            let mut llrs: Vec<f32> = cw.iter().map(|&b| if b { 2.5 } else { -2.5 }).collect();
            for i in (0..n).step_by(47) {
                llrs[i] = -llrs[i] * 0.4;
            }
            let dec = code.decode_soft(&llrs, 50).unwrap();
            assert!(dec.converged);
            assert_eq!(dec.codeword, cw);
            assert_eq!(dec.message, msg);
        }
    }

    #[test]
    fn random_codeword_awgn_converged_matches_valid() {
        let mut rng = XorShift64(0x5EED_A764_1234_9999);
        for &(n, rate, db) in &[
            (512, GldpcRate::Rate1_2, 3.0f64),
            (1024, GldpcRate::Rate1_2, 2.5f64),
        ] {
            let code = HypercubeGldpc::new(n, rate).unwrap();
            let r = code.message_len() as f64 / n as f64;
            let sigma = (1.0 / (2.0 * r * 10f64.powf(db / 10.0))).sqrt();
            let scale = (2.0 / (sigma * sigma)) as f32;
            let mut scratch = code.scratch();
            let mut llrs = vec![0.0f32; n];
            let mut converged_count = 0usize;

            for _ in 0..40 {
                let msg: Bits = (0..code.message_len()).map(|_| (rng.next() & 1) != 0).collect();
                let cw = code.encode(&msg).unwrap();
                for (dst, &bit) in llrs.iter_mut().zip(&cw) {
                    let tx = if bit { 1.0 } else { -1.0 };
                    *dst = scale * (tx + sigma * gaussian(&mut rng)) as f32;
                }
                let (_, converged) = code.decode_into_scratch(&llrs, 50, &mut scratch).unwrap();
                let dec_cw: Bits = (0..n).map(|i| scratch.bit(i)).collect();
                assert_eq!(converged, code.is_valid_codeword(&dec_cw));
                if converged {
                    assert_eq!(dec_cw, cw);
                    assert_eq!(code.extract_message(&dec_cw).unwrap(), msg);
                    converged_count += 1;
                }
            }
            assert!(
                converged_count >= 38,
                "expected >=38/40 converged, got {converged_count}"
            );
        }
    }

    #[test]
    fn rescue_frees_stuck_blocks_and_keeps_detection() {
        let mut rng = XorShift64(0x7E5C_0E00_0000_0001);
        let (n, db) = (512, 2.25f64);
        let code = HypercubeGldpc::new(n, GldpcRate::Rate1_2).unwrap();
        let r = code.message_len() as f64 / n as f64;
        let sigma = (1.0 / (2.0 * r * 10f64.powf(db / 10.0))).sqrt();
        let scale = (2.0 / (sigma * sigma)) as f32;
        let (mut plain, mut rescue) = (code.scratch(), code.scratch());
        let mut llrs = vec![0.0f32; n];
        let (mut failed, mut fixed) = (0, 0);
        for _ in 0..1500 {
            let msg: Bits = (0..code.message_len()).map(|_| (rng.next() & 1) != 0).collect();
            let cw = code.encode(&msg).unwrap();
            for (dst, &bit) in llrs.iter_mut().zip(&cw) {
                let tx = if bit { 1.0 } else { -1.0 };
                *dst = scale * (tx + sigma * gaussian(&mut rng)) as f32;
            }
            let (h0, c0) = code.decode_into_scratch(&llrs, 50, &mut plain).unwrap();
            let (h, c) = code
                .decode_with_rescue_into_scratch(&llrs, 50, 16, 20, &mut rescue)
                .unwrap();
            let out: Bits = (0..n).map(|i| rescue.bit(i)).collect();
            assert_eq!(c, code.is_valid_codeword(&out));
            assert!(h <= 2 * (50 + 16 * 20));
            if c0 {
                // converged blocks are untouched
                assert!(c && h == h0);
                assert!((0..n).all(|i| plain.bit(i) == rescue.bit(i)));
            } else {
                failed += 1;
                fixed += (c && out == cw) as usize;
            }
        }
        assert!(failed >= 5, "too few plain failures to test: {failed}");
        // in the waterfall (here) it frees fewer blocks than in the floor, where most stuck
        // blocks are a few wrong bits deep
        assert!(4 * fixed >= failed, "rescued {fixed} of {failed}");
    }

    #[test]
    fn zero_iterations_decide_from_the_channel() {
        let code = HypercubeGldpc::new(512, GldpcRate::Rate1_2).unwrap();
        let mut scratch = code.scratch();
        // a previous block leaves its decision in the scratch
        let ones = vec![5.0f32; 512];
        code.decode_into_scratch(&ones, 50, &mut scratch).unwrap();
        let mut llrs = vec![-3.0f32; 512];
        llrs[7] = 1.0; // one wrong bit: not a codeword, so decoding would start
        for (iters, attempts, attempt_iters) in [(0, 0, 0), (0, 4, 0), (0, 4, 10), (50, 4, 0)] {
            let (h, _) = code
                .decode_with_rescue_into_scratch(&llrs, iters, attempts, attempt_iters, &mut scratch)
                .unwrap();
            if iters == 0 && attempt_iters == 0 {
                assert_eq!(h, 0);
                assert!((0..512).all(|i| scratch.bit(i) == (i == 7)));
            }
            if iters == 50 {
                assert_eq!(h, code.decode_into_scratch(&llrs, 50, &mut code.scratch()).unwrap().0);
            }
        }
    }

    #[test]
    fn rescue_rejects_pure_noise() {
        let mut rng = XorShift64(0x0B5E_55ED_0000_0002);
        let n = 512;
        let code = HypercubeGldpc::new(n, GldpcRate::Rate1_2).unwrap();
        let r = code.message_len() as f64 / n as f64;
        let sigma = (1.0 / (2.0 * r * 10f64.powf(3.0 / 10.0))).sqrt();
        let scale = (2.0 / (sigma * sigma)) as f32;
        let mut scratch = code.scratch();
        let mut llrs = vec![0.0f32; n];
        for _ in 0..40 {
            for slot in llrs.iter_mut() {
                *slot = scale * ((sigma * gaussian(&mut rng)) as f32);
            }
            let (h, c) = code
                .decode_with_rescue_into_scratch(&llrs, 50, 16, 20, &mut scratch)
                .unwrap();
            assert!(!c, "pure noise accepted after rescue");
            assert_eq!(h, 2 * (50 + 16 * 20));
        }
    }
}
