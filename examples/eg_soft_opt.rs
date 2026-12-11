//! Part A: Optimizing `EgCyclic` soft decoding speed & low-overhead check rules (`experiment/eg-soft`).
//!
//! 1. A1 Check-rule & O(n)-state screen (`MODE=screen`).
//! 2. A2 Vectorized SoA + 2n doubled-buffer + loop-interchanged (`j` outer, `l` inner) decoders:
//!    - `NMS-SoA-f32` (exact match check vs scalar `NMS`)
//!    - `NMS-SoA-i16` (100% integer fixed-point, scale-invariant, half edge memory)
//!    - `NMS-SoA-On-i16` (O(n) compressed check-node state)
//!    - `LUT-SP-SoA` (512-entry phi LUT + SoA)
//! 3. A3 Pure-noise gate check for `(255, 175)`.
//! 4. A4 Realtime timing & +/-6 dB scale-mismatch check (`MODE=realtime` or `MODE=all`).

use ecc_hypercube::EgCyclic;
use std::time::Instant;

const MAX_WORDS: usize = 64;
const MAX_Q: usize = 64;
const MAX_N: usize = 4095;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn gaussian(&mut self) -> f64 {
        let a = ((self.next() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64);
        let b = ((self.next() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64);
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
}

#[inline(always)]
fn wrap_add(a: usize, b: usize, n: usize) -> usize {
    let s = a + b;
    if s >= n {
        s - n
    } else {
        s
    }
}

fn sigma_for_ebn0(db: f64, n: usize, k: usize) -> f64 {
    (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt()
}

fn seed_for(tag: u64, n: usize, db: f64) -> u64 {
    let mut z = tag ^ ((n as u64) << 32) ^ (((db * 1000.0).round() as i64 as u64) << 8);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

#[inline(always)]
fn pack_hard_f32(llrs: &[f32], out: &mut [u64]) {
    out.fill(0);
    for (c, &v) in llrs.iter().enumerate() {
        if v > 0.0 {
            out[c >> 6] |= 1u64 << (c & 63);
        }
    }
}

#[inline(always)]
fn pack_hard_i32(llrs: &[i32], out: &mut [u64]) {
    out.fill(0);
    for (c, &v) in llrs.iter().enumerate() {
        if v > 0 {
            out[c >> 6] |= 1u64 << (c & 63);
        }
    }
}

struct PhiLut {
    lo: [f32; 257], // [0.0 ..= 1.0], step 1/256
    hi: [f32; 257], // [1.0 ..= 17.0], step 16/256 = 1/16
}

impl PhiLut {
    fn new() -> Self {
        let exact = |x: f64| -> f32 {
            let x = x.clamp(1e-6, 30.0);
            ((-x).exp().ln_1p() - (-(-x).exp_m1()).ln()) as f32
        };
        let mut lo = [0.0f32; 257];
        let mut hi = [0.0f32; 257];
        for i in 0..=256 {
            let x_lo = (i as f64) / 256.0;
            lo[i] = exact(x_lo.max(1.0 / 512.0));
            let x_hi = 1.0 + (i as f64) / 16.0;
            hi[i] = exact(x_hi);
        }
        Self { lo, hi }
    }

    #[inline(always)]
    fn eval(&self, x: f32) -> f32 {
        let a = x.abs();
        if a <= 1.0 {
            let pos = (a * 256.0).clamp(0.0, 255.9999);
            let idx = pos as usize;
            let frac = pos - idx as f32;
            self.lo[idx] + frac * (self.lo[idx + 1] - self.lo[idx])
        } else {
            let pos = ((a - 1.0) * 16.0).clamp(0.0, 255.9999);
            let idx = pos as usize;
            let frac = pos - idx as f32;
            self.hi[idx] + frac * (self.hi[idx + 1] - self.hi[idx])
        }
    }
}

struct OptScratch {
    c2v_f32: Vec<f32>,
    c2v_i16: Vec<i16>,
    post_f32: Vec<f32>,
    post_next_f32: Vec<f32>,
    post_i32: Vec<i32>,
    post_next_i32: Vec<i32>,
    ch_i32: Vec<i32>,
    signs_u8: Vec<u8>,
    signs_prev_u8: Vec<u8>,
    nonzero_u8: Vec<u8>,
    v2c_f32: Vec<f32>,
    m1_f32: Vec<f32>,
    m2_f32: Vec<f32>,
    sm1_f32: Vec<f32>,
    sm2_f32: Vec<f32>,
    sum_phi_f32: Vec<f32>,
    m1_i16: Vec<i16>,
    m2_i16: Vec<i16>,
    sm1_i16: Vec<i16>,
    sm2_i16: Vec<i16>,
    m1_idx: Vec<u8>,
    par: Vec<u8>,
    lut: PhiLut,
}

impl OptScratch {
    fn new(n: usize, q: usize) -> Self {
        Self {
            c2v_f32: vec![0.0; n * q],
            c2v_i16: vec![0; n * q],
            post_f32: vec![0.0; 2 * n],
            post_next_f32: vec![0.0; 2 * n],
            post_i32: vec![0; 2 * n],
            post_next_i32: vec![0; 2 * n],
            ch_i32: vec![0; n],
            signs_u8: vec![0; n * q],
            signs_prev_u8: vec![0; n * q],
            nonzero_u8: vec![1; n * q],
            v2c_f32: vec![0.0; n * q],
            m1_f32: vec![0.0; n],
            m2_f32: vec![0.0; n],
            sm1_f32: vec![0.0; n],
            sm2_f32: vec![0.0; n],
            sum_phi_f32: vec![0.0; n],
            m1_i16: vec![0; n],
            m2_i16: vec![0; n],
            sm1_i16: vec![0; n],
            sm2_i16: vec![0; n],
            m1_idx: vec![0; n],
            par: vec![0; n],
            lut: PhiLut::new(),
        }
    }
}

#[derive(Clone, Copy)]
enum OptKind {
    ScalarNms { scale: f32, damp: f32, max_iter: usize },
    ScalarPostDampedNms { scale: f32, post_damp: f32, max_iter: usize },
    ScalarScms { scale: f32, max_iter: usize },
    SoaF32 { scale: f32, damp: f32, max_iter: usize },
    SoaI16 { scale_num: i32, scale_shift: u32, edge_damp_half: bool, max_iter: usize },
    SoaOnI16 { scale_num: i32, scale_shift: u32, post_damp_shift: Option<u32>, max_iter: usize },
    LutSpSoa { damp: f32, max_iter: usize },
}

struct OptConfig {
    name: String,
    kind: OptKind,
    scratch_bytes_fn: fn(usize, usize) -> usize,
}

fn decode_scalar_nms(
    eg: &EgCyclic,
    ch_llr: &[f32],
    scale: f32,
    damp: f32,
    max_iter: usize,
    sc: &mut OptScratch,
    out_words: &mut [u64; MAX_WORDS],
) -> (bool, usize) {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let q = eg.votes_per_bit();
    let d = eg.base_line_offsets();

    pack_hard_f32(ch_llr, &mut out_words[..w]);
    if eg.is_codeword_packed(&out_words[..w]).unwrap() {
        return (true, 0);
    }

    sc.c2v_f32[..n * q].fill(0.0);
    sc.post_f32[..n].copy_from_slice(ch_llr);
    let mut v2c = [0.0f32; MAX_Q];
    let one_minus = 1.0 - damp;

    for iter in 1..=max_iter {
        sc.post_next_f32[..n].copy_from_slice(ch_llr);
        for l in 0..n {
            let base = l * q;
            let mut min1 = f32::INFINITY;
            let mut min2 = f32::INFINITY;
            let mut min1_idx = 0usize;
            let mut total_p = 0u8;
            for j in 0..q {
                let c = wrap_add(l, d[j] as usize, n);
                let v = sc.post_f32[c] - sc.c2v_f32[base + j];
                v2c[j] = v;
                total_p ^= (v > 0.0) as u8;
                let a = v.abs();
                if a < min1 {
                    min2 = min1;
                    min1 = a;
                    min1_idx = j;
                } else if a < min2 {
                    min2 = a;
                }
            }
            let m1 = scale * min1;
            let m2 = scale * min2;
            for j in 0..q {
                let ext_p = total_p ^ ((v2c[j] > 0.0) as u8);
                let mag = if j == min1_idx { m2 } else { m1 };
                let raw = if ext_p == 1 { mag } else { -mag };
                let msg = if damp == 1.0 {
                    raw
                } else {
                    damp * raw + one_minus * sc.c2v_f32[base + j]
                };
                sc.c2v_f32[base + j] = msg;
                let c = wrap_add(l, d[j] as usize, n);
                sc.post_next_f32[c] += msg;
            }
        }
        sc.post_f32.copy_within(0..n, n);
        sc.post_f32[..n].copy_from_slice(&sc.post_next_f32[..n]);
        pack_hard_f32(&sc.post_f32[..n], &mut out_words[..w]);
        if eg.is_codeword_packed(&out_words[..w]).unwrap() {
            return (true, iter);
        }
    }
    (false, max_iter)
}

/// O(n)-edge-state candidate: posterior damping with compressed check state (still exact scalar AoS reference).
fn decode_scalar_post_damped_nms(
    eg: &EgCyclic,
    ch_llr: &[f32],
    scale: f32,
    post_damp: f32,
    max_iter: usize,
    sc: &mut OptScratch,
    out_words: &mut [u64; MAX_WORDS],
) -> (bool, usize) {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let q = eg.votes_per_bit();
    let d = eg.base_line_offsets();

    pack_hard_f32(ch_llr, &mut out_words[..w]);
    if eg.is_codeword_packed(&out_words[..w]).unwrap() {
        return (true, 0);
    }

    sc.m1_f32[..n].fill(0.0);
    sc.m2_f32[..n].fill(0.0);
    sc.m1_idx[..n].fill(0);
    sc.par[..n].fill(0);
    sc.signs_u8[..n * q].fill(0);
    sc.post_f32[..n].copy_from_slice(ch_llr);
    let one_minus = 1.0 - post_damp;

    for iter in 1..=max_iter {
        sc.post_next_f32[..n].copy_from_slice(ch_llr);
        for l in 0..n {
            let base = l * q;
            let old_m1 = sc.m1_f32[l];
            let old_m2 = sc.m2_f32[l];
            let old_idx = sc.m1_idx[l] as usize;
            let old_par = sc.par[l];

            let mut min1 = f32::INFINITY;
            let mut min2 = f32::INFINITY;
            let mut min1_idx = 0usize;
            let mut total_p = 0u8;

            for j in 0..q {
                let old_msg = if iter == 1 {
                    0.0
                } else {
                    let old_mag = if j == old_idx { old_m2 } else { old_m1 };
                    let old_ext_p = old_par ^ sc.signs_u8[base + j];
                    if old_ext_p == 1 { old_mag } else { -old_mag }
                };
                let c = wrap_add(l, d[j] as usize, n);
                let v = sc.post_f32[c] - old_msg;
                let sb = (v > 0.0) as u8;
                sc.signs_u8[base + j] = sb;
                total_p ^= sb;
                let a = v.abs();
                if a < min1 {
                    min2 = min1;
                    min1 = a;
                    min1_idx = j;
                } else if a < min2 {
                    min2 = a;
                }
            }
            let m1 = scale * min1;
            let m2 = scale * min2;
            sc.m1_f32[l] = m1;
            sc.m2_f32[l] = m2;
            sc.m1_idx[l] = min1_idx as u8;
            sc.par[l] = total_p;

            for j in 0..q {
                let ext_p = total_p ^ sc.signs_u8[base + j];
                let mag = if j == min1_idx { m2 } else { m1 };
                let msg = if ext_p == 1 { mag } else { -mag };
                let c = wrap_add(l, d[j] as usize, n);
                sc.post_next_f32[c] += msg;
            }
        }
        for c in 0..n {
            sc.post_f32[c] = post_damp * sc.post_next_f32[c] + one_minus * sc.post_f32[c];
        }
        pack_hard_f32(&sc.post_f32[..n], &mut out_words[..w]);
        if eg.is_codeword_packed(&out_words[..w]).unwrap() {
            return (true, iter);
        }
    }
    (false, max_iter)
}

/// Self-Corrected Min-Sum (Savin 2008): erases v2c when its sign flipped since the last non-erased step.
fn decode_scalar_scms(
    eg: &EgCyclic,
    ch_llr: &[f32],
    scale: f32,
    max_iter: usize,
    sc: &mut OptScratch,
    out_words: &mut [u64; MAX_WORDS],
) -> (bool, usize) {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let q = eg.votes_per_bit();
    let d = eg.base_line_offsets();

    pack_hard_f32(ch_llr, &mut out_words[..w]);
    if eg.is_codeword_packed(&out_words[..w]).unwrap() {
        return (true, 0);
    }

    sc.c2v_f32[..n * q].fill(0.0);
    sc.nonzero_u8[..n * q].fill(0); // iter 1 initializes signs_prev cleanly
    sc.post_f32[..n].copy_from_slice(ch_llr);
    let mut v2c_s = [0u8; MAX_Q];

    for iter in 1..=max_iter {
        sc.post_next_f32[..n].copy_from_slice(ch_llr);
        for l in 0..n {
            let base = l * q;
            let mut min1 = f32::INFINITY;
            let mut min2 = f32::INFINITY;
            let mut min1_idx = 0usize;
            let mut total_p = 0u8;
            for j in 0..q {
                let c = wrap_add(l, d[j] as usize, n);
                let raw_v = sc.post_f32[c] - sc.c2v_f32[base + j];
                let sb = (raw_v > 0.0) as u8;
                let erased = iter > 1
                    && sc.nonzero_u8[base + j] == 1
                    && sc.signs_prev_u8[base + j] != sb
                    && raw_v != 0.0;
                let v = if erased {
                    sc.nonzero_u8[base + j] = 0;
                    0.0
                } else {
                    sc.nonzero_u8[base + j] = 1;
                    sc.signs_prev_u8[base + j] = sb;
                    raw_v
                };
                let vsb = (v > 0.0) as u8;
                v2c_s[j] = vsb;
                total_p ^= vsb;
                let a = v.abs();
                if a < min1 {
                    min2 = min1;
                    min1 = a;
                    min1_idx = j;
                } else if a < min2 {
                    min2 = a;
                }
            }
            let m1 = scale * min1;
            let m2 = scale * min2;
            for j in 0..q {
                let ext_p = total_p ^ v2c_s[j];
                let mag = if j == min1_idx { m2 } else { m1 };
                let msg = if ext_p == 1 { mag } else { -mag };
                sc.c2v_f32[base + j] = msg;
                let c = wrap_add(l, d[j] as usize, n);
                sc.post_next_f32[c] += msg;
            }
        }
        sc.post_f32[..n].copy_from_slice(&sc.post_next_f32[..n]);
        pack_hard_f32(&sc.post_f32[..n], &mut out_words[..w]);
        if eg.is_codeword_packed(&out_words[..w]).unwrap() {
            return (true, iter);
        }
    }
    (false, max_iter)
}

/// Vectorized SoA + doubled-buffer (`2n`) + loop-interchanged (`j` outer, `l` inner) NMS in `f32`.
fn decode_soa_f32(
    eg: &EgCyclic,
    ch_llr: &[f32],
    scale: f32,
    damp: f32,
    max_iter: usize,
    sc: &mut OptScratch,
    out_words: &mut [u64; MAX_WORDS],
) -> (bool, usize) {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let q = eg.votes_per_bit();
    let d = eg.base_line_offsets();

    pack_hard_f32(ch_llr, &mut out_words[..w]);
    if eg.is_codeword_packed(&out_words[..w]).unwrap() {
        return (true, 0);
    }

    sc.c2v_f32[..n * q].fill(0.0);
    sc.post_f32[..n].copy_from_slice(ch_llr);
    sc.post_f32[n..2 * n].copy_from_slice(ch_llr);
    let one_minus = 1.0 - damp;

    for iter in 1..=max_iter {
        sc.m1_f32[..n].fill(f32::INFINITY);
        sc.m2_f32[..n].fill(f32::INFINITY);
        sc.m1_idx[..n].fill(0);
        sc.par[..n].fill(0);
        sc.post_next_f32[..n].copy_from_slice(ch_llr);
        sc.post_next_f32[n..2 * n].fill(0.0);

        for j in 0..q {
            let off = d[j] as usize;
            let p_slice = &sc.post_f32[off..off + n];
            let c_slice = &sc.c2v_f32[j * n..(j + 1) * n];
            let s_slice = &mut sc.signs_u8[j * n..(j + 1) * n];
            let j_u8 = j as u8;
            for l in 0..n {
                let v = p_slice[l] - c_slice[l];
                let sb = (v > 0.0) as u8;
                s_slice[l] = sb;
                sc.par[l] ^= sb;
                let a = v.abs();
                let m1 = sc.m1_f32[l];
                let m2 = sc.m2_f32[l];
                if a < m1 {
                    sc.m2_f32[l] = m1;
                    sc.m1_f32[l] = a;
                    sc.m1_idx[l] = j_u8;
                } else if a < m2 {
                    sc.m2_f32[l] = a;
                }
            }
        }

        for l in 0..n {
            sc.sm1_f32[l] = scale * sc.m1_f32[l];
            sc.sm2_f32[l] = scale * sc.m2_f32[l];
        }

        for j in 0..q {
            let off = d[j] as usize;
            let pn_slice = &mut sc.post_next_f32[off..off + n];
            let c_slice = &mut sc.c2v_f32[j * n..(j + 1) * n];
            let s_slice = &sc.signs_u8[j * n..(j + 1) * n];
            let j_u8 = j as u8;
            if damp == 1.0 {
                for l in 0..n {
                    let mag = if sc.m1_idx[l] == j_u8 { sc.sm2_f32[l] } else { sc.sm1_f32[l] };
                    let ext_p = sc.par[l] ^ s_slice[l];
                    let msg = if ext_p == 1 { mag } else { -mag };
                    c_slice[l] = msg;
                    pn_slice[l] += msg;
                }
            } else {
                for l in 0..n {
                    let mag = if sc.m1_idx[l] == j_u8 { sc.sm2_f32[l] } else { sc.sm1_f32[l] };
                    let ext_p = sc.par[l] ^ s_slice[l];
                    let raw = if ext_p == 1 { mag } else { -mag };
                    let msg = damp * raw + one_minus * c_slice[l];
                    c_slice[l] = msg;
                    pn_slice[l] += msg;
                }
            }
        }

        let (lo, hi) = sc.post_next_f32[..2 * n].split_at(n);
        for i in 0..n {
            let val = lo[i] + hi[i];
            sc.post_f32[i] = val;
            sc.post_f32[i + n] = val;
        }
        pack_hard_f32(&sc.post_f32[..n], &mut out_words[..w]);
        if eg.is_codeword_packed(&out_words[..w]).unwrap() {
            return (true, iter);
        }
    }
    (false, max_iter)
}

/// 100% integer fixed-point SoA + 2n doubled-buffer NMS (`i16` edges, `i32` accumulators).
fn decode_soa_i16(
    eg: &EgCyclic,
    ch_llr: &[f32],
    scale_num: i32,
    scale_shift: u32,
    edge_damp_half: bool,
    max_iter: usize,
    sc: &mut OptScratch,
    out_words: &mut [u64; MAX_WORDS],
) -> (bool, usize) {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let q = eg.votes_per_bit();
    let d = eg.base_line_offsets();

    pack_hard_f32(ch_llr, &mut out_words[..w]);
    if eg.is_codeword_packed(&out_words[..w]).unwrap() {
        return (true, 0);
    }

    let mut max_abs = 0.0f32;
    for &x in ch_llr {
        max_abs = max_abs.max(x.abs());
    }
    let quant_scale = if max_abs > 0.0 { 512.0 / max_abs } else { 1.0 };
    for i in 0..n {
        let qv = (ch_llr[i] * quant_scale).round() as i32;
        sc.ch_i32[i] = qv;
        sc.post_i32[i] = qv;
        sc.post_i32[i + n] = qv;
    }

    sc.c2v_i16[..n * q].fill(0);

    for iter in 1..=max_iter {
        sc.m1_i16[..n].fill(i16::MAX);
        sc.m2_i16[..n].fill(i16::MAX);
        sc.m1_idx[..n].fill(0);
        sc.par[..n].fill(0);
        sc.post_next_i32[..n].copy_from_slice(&sc.ch_i32[..n]);
        sc.post_next_i32[n..2 * n].fill(0);

        for j in 0..q {
            let off = d[j] as usize;
            let p_slice = &sc.post_i32[off..off + n];
            let c_slice = &sc.c2v_i16[j * n..(j + 1) * n];
            let s_slice = &mut sc.signs_u8[j * n..(j + 1) * n];
            let j_u8 = j as u8;
            for l in 0..n {
                let v = (p_slice[l] - c_slice[l] as i32).clamp(-16384, 16384) as i16;
                let sb = (v > 0) as u8;
                s_slice[l] = sb;
                sc.par[l] ^= sb;
                let a = v.abs();
                let m1 = sc.m1_i16[l];
                let m2 = sc.m2_i16[l];
                if a < m1 {
                    sc.m2_i16[l] = m1;
                    sc.m1_i16[l] = a;
                    sc.m1_idx[l] = j_u8;
                } else if a < m2 {
                    sc.m2_i16[l] = a;
                }
            }
        }

        for l in 0..n {
            sc.sm1_i16[l] = ((scale_num * sc.m1_i16[l] as i32) >> scale_shift) as i16;
            sc.sm2_i16[l] = ((scale_num * sc.m2_i16[l] as i32) >> scale_shift) as i16;
        }

        for j in 0..q {
            let off = d[j] as usize;
            let pn_slice = &mut sc.post_next_i32[off..off + n];
            let c_slice = &mut sc.c2v_i16[j * n..(j + 1) * n];
            let s_slice = &sc.signs_u8[j * n..(j + 1) * n];
            let j_u8 = j as u8;
            if !edge_damp_half {
                for l in 0..n {
                    let mag = if sc.m1_idx[l] == j_u8 { sc.sm2_i16[l] } else { sc.sm1_i16[l] };
                    let ext_p = sc.par[l] ^ s_slice[l];
                    let msg = if ext_p == 1 { mag } else { -mag };
                    c_slice[l] = msg;
                    pn_slice[l] += msg as i32;
                }
            } else {
                for l in 0..n {
                    let mag = if sc.m1_idx[l] == j_u8 { sc.sm2_i16[l] } else { sc.sm1_i16[l] };
                    let ext_p = sc.par[l] ^ s_slice[l];
                    let raw = if ext_p == 1 { mag } else { -mag } as i32;
                    let msg = ((raw + c_slice[l] as i32) >> 1) as i16;
                    c_slice[l] = msg;
                    pn_slice[l] += msg as i32;
                }
            }
        }

        let (lo, hi) = sc.post_next_i32[..2 * n].split_at(n);
        for i in 0..n {
            let val = lo[i] + hi[i];
            sc.post_i32[i] = val;
            sc.post_i32[i + n] = val;
        }
        pack_hard_i32(&sc.post_i32[..n], &mut out_words[..w]);
        if eg.is_codeword_packed(&out_words[..w]).unwrap() {
            return (true, iter);
        }
    }
    (false, max_iter)
}

/// O(n) compressed check-node state integer SoA decoder (`m1, m2, idx, par` + `signs`).
/// Uses bit-packed signs or `u8` signs (`u8` for speed; scratch comparison notes bit-packed option).
fn decode_soa_on_i16(
    eg: &EgCyclic,
    ch_llr: &[f32],
    scale_num: i32,
    scale_shift: u32,
    post_damp_shift: Option<u32>,
    max_iter: usize,
    sc: &mut OptScratch,
    out_words: &mut [u64; MAX_WORDS],
) -> (bool, usize) {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let q = eg.votes_per_bit();
    let d = eg.base_line_offsets();

    pack_hard_f32(ch_llr, &mut out_words[..w]);
    if eg.is_codeword_packed(&out_words[..w]).unwrap() {
        return (true, 0);
    }

    let mut max_abs = 0.0f32;
    for &x in ch_llr {
        max_abs = max_abs.max(x.abs());
    }
    let quant_scale = if max_abs > 0.0 { 512.0 / max_abs } else { 1.0 };
    for i in 0..n {
        let qv = (ch_llr[i] * quant_scale).round() as i32;
        sc.ch_i32[i] = qv;
        sc.post_i32[i] = qv;
        sc.post_i32[i + n] = qv;
    }

    sc.sm1_i16[..n].fill(0);
    sc.sm2_i16[..n].fill(0);
    sc.m1_idx[..n].fill(0);
    sc.par[..n].fill(0);
    sc.signs_u8[..n * q].fill(0);

    for iter in 1..=max_iter {
        sc.m1_i16[..n].fill(i16::MAX);
        sc.m2_i16[..n].fill(i16::MAX);
        // Save previous iter's check state in par_old / idx_old? Notice we update in-place AFTER pass 1!
        let mut idx_new = [0u8; MAX_N];
        let mut par_new = [0u8; MAX_N];

        for j in 0..q {
            let off = d[j] as usize;
            let p_slice = &sc.post_i32[off..off + n];
            let s_slice = &mut sc.signs_u8[j * n..(j + 1) * n];
            let j_u8 = j as u8;
            if iter == 1 {
                for l in 0..n {
                    let v = p_slice[l].clamp(-16384, 16384) as i16;
                    let sb = (v > 0) as u8;
                    s_slice[l] = sb;
                    par_new[l] ^= sb;
                    let a = v.abs();
                    let m1 = sc.m1_i16[l];
                    let m2 = sc.m2_i16[l];
                    if a < m1 {
                        sc.m2_i16[l] = m1;
                        sc.m1_i16[l] = a;
                        idx_new[l] = j_u8;
                    } else if a < m2 {
                        sc.m2_i16[l] = a;
                    }
                }
            } else {
                for l in 0..n {
                    let old_mag = if sc.m1_idx[l] == j_u8 { sc.sm2_i16[l] } else { sc.sm1_i16[l] };
                    let old_ext_p = sc.par[l] ^ s_slice[l];
                    let old_msg = if old_ext_p == 1 { old_mag as i32 } else { -(old_mag as i32) };
                    let v = (p_slice[l] - old_msg).clamp(-16384, 16384) as i16;
                    let sb = (v > 0) as u8;
                    s_slice[l] = sb;
                    par_new[l] ^= sb;
                    let a = v.abs();
                    let m1 = sc.m1_i16[l];
                    let m2 = sc.m2_i16[l];
                    if a < m1 {
                        sc.m2_i16[l] = m1;
                        sc.m1_i16[l] = a;
                        idx_new[l] = j_u8;
                    } else if a < m2 {
                        sc.m2_i16[l] = a;
                    }
                }
            }
        }

        for l in 0..n {
            sc.sm1_i16[l] = ((scale_num * sc.m1_i16[l] as i32) >> scale_shift) as i16;
            sc.sm2_i16[l] = ((scale_num * sc.m2_i16[l] as i32) >> scale_shift) as i16;
            sc.m1_idx[l] = idx_new[l];
            sc.par[l] = par_new[l];
        }

        sc.post_next_i32[..n].copy_from_slice(&sc.ch_i32[..n]);
        sc.post_next_i32[n..2 * n].fill(0);

        for j in 0..q {
            let off = d[j] as usize;
            let pn_slice = &mut sc.post_next_i32[off..off + n];
            let s_slice = &sc.signs_u8[j * n..(j + 1) * n];
            let j_u8 = j as u8;
            for l in 0..n {
                let mag = if sc.m1_idx[l] == j_u8 { sc.sm2_i16[l] } else { sc.sm1_i16[l] };
                let ext_p = sc.par[l] ^ s_slice[l];
                let msg = if ext_p == 1 { mag as i32 } else { -(mag as i32) };
                pn_slice[l] += msg;
            }
        }

        let (lo, hi) = sc.post_next_i32[..2 * n].split_at(n);
        match post_damp_shift {
            None => {
                for i in 0..n {
                    let val = lo[i] + hi[i];
                    sc.post_i32[i] = val;
                    sc.post_i32[i + n] = val;
                }
            }
            Some(1) => {
                for i in 0..n {
                    let raw = lo[i] + hi[i];
                    let val = (raw + sc.post_i32[i]) >> 1;
                    sc.post_i32[i] = val;
                    sc.post_i32[i + n] = val;
                }
            }
            Some(2) => {
                // 0.75 * raw + 0.25 * old
                for i in 0..n {
                    let raw = lo[i] + hi[i];
                    let val = (3 * raw + sc.post_i32[i]) >> 2;
                    sc.post_i32[i] = val;
                    sc.post_i32[i + n] = val;
                }
            }
            _ => unreachable!(),
        }

        pack_hard_i32(&sc.post_i32[..n], &mut out_words[..w]);
        if eg.is_codeword_packed(&out_words[..w]).unwrap() {
            return (true, iter);
        }
    }
    (false, max_iter)
}

/// Fast 512-entry phi LUT Sum-Product with transposed SoA + 2n doubled buffer.
fn decode_lut_sp_soa(
    eg: &EgCyclic,
    ch_llr: &[f32],
    damp: f32,
    max_iter: usize,
    sc: &mut OptScratch,
    out_words: &mut [u64; MAX_WORDS],
) -> (bool, usize) {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let q = eg.votes_per_bit();
    let d = eg.base_line_offsets();

    pack_hard_f32(ch_llr, &mut out_words[..w]);
    if eg.is_codeword_packed(&out_words[..w]).unwrap() {
        return (true, 0);
    }

    sc.c2v_f32[..n * q].fill(0.0);
    sc.post_f32[..n].copy_from_slice(ch_llr);
    sc.post_f32[n..2 * n].copy_from_slice(ch_llr);
    let one_minus = 1.0 - damp;

    for iter in 1..=max_iter {
        sc.sum_phi_f32[..n].fill(0.0);
        sc.par[..n].fill(0);
        sc.post_next_f32[..n].copy_from_slice(ch_llr);
        sc.post_next_f32[n..2 * n].fill(0.0);

        for j in 0..q {
            let off = d[j] as usize;
            let p_slice = &sc.post_f32[off..off + n];
            let c_slice = &sc.c2v_f32[j * n..(j + 1) * n];
            let v_slice = &mut sc.v2c_f32[j * n..(j + 1) * n];
            let s_slice = &mut sc.signs_u8[j * n..(j + 1) * n];
            for l in 0..n {
                let v = p_slice[l] - c_slice[l];
                let sb = (v > 0.0) as u8;
                s_slice[l] = sb;
                sc.par[l] ^= sb;
                let ph = sc.lut.eval(v);
                v_slice[l] = ph;
                sc.sum_phi_f32[l] += ph;
            }
        }

        for j in 0..q {
            let off = d[j] as usize;
            let pn_slice = &mut sc.post_next_f32[off..off + n];
            let c_slice = &mut sc.c2v_f32[j * n..(j + 1) * n];
            let v_slice = &sc.v2c_f32[j * n..(j + 1) * n];
            let s_slice = &sc.signs_u8[j * n..(j + 1) * n];
            if damp == 1.0 {
                for l in 0..n {
                    let ext_phi = (sc.sum_phi_f32[l] - v_slice[l]).max(1e-6);
                    let mag = sc.lut.eval(ext_phi);
                    let ext_p = sc.par[l] ^ s_slice[l];
                    let msg = if ext_p == 1 { mag } else { -mag };
                    c_slice[l] = msg;
                    pn_slice[l] += msg;
                }
            } else {
                for l in 0..n {
                    let ext_phi = (sc.sum_phi_f32[l] - v_slice[l]).max(1e-6);
                    let mag = sc.lut.eval(ext_phi);
                    let ext_p = sc.par[l] ^ s_slice[l];
                    let raw = if ext_p == 1 { mag } else { -mag };
                    let msg = damp * raw + one_minus * c_slice[l];
                    c_slice[l] = msg;
                    pn_slice[l] += msg;
                }
            }
        }

        let (lo, hi) = sc.post_next_f32[..2 * n].split_at(n);
        for i in 0..n {
            let val = lo[i] + hi[i];
            sc.post_f32[i] = val;
            sc.post_f32[i + n] = val;
        }
        pack_hard_f32(&sc.post_f32[..n], &mut out_words[..w]);
        if eg.is_codeword_packed(&out_words[..w]).unwrap() {
            return (true, iter);
        }
    }
    (false, max_iter)
}

fn decode_opt(
    eg: &EgCyclic,
    kind: OptKind,
    ch_llr: &[f32],
    sc: &mut OptScratch,
    out_w: &mut [u64; MAX_WORDS],
) -> (bool, usize) {
    match kind {
        OptKind::ScalarNms { scale, damp, max_iter } => {
            decode_scalar_nms(eg, ch_llr, scale, damp, max_iter, sc, out_w)
        }
        OptKind::ScalarPostDampedNms { scale, post_damp, max_iter } => {
            decode_scalar_post_damped_nms(eg, ch_llr, scale, post_damp, max_iter, sc, out_w)
        }
        OptKind::ScalarScms { scale, max_iter } => {
            decode_scalar_scms(eg, ch_llr, scale, max_iter, sc, out_w)
        }
        OptKind::SoaF32 { scale, damp, max_iter } => {
            decode_soa_f32(eg, ch_llr, scale, damp, max_iter, sc, out_w)
        }
        OptKind::SoaI16 { scale_num, scale_shift, edge_damp_half, max_iter } => {
            decode_soa_i16(eg, ch_llr, scale_num, scale_shift, edge_damp_half, max_iter, sc, out_w)
        }
        OptKind::SoaOnI16 { scale_num, scale_shift, post_damp_shift, max_iter } => {
            decode_soa_on_i16(eg, ch_llr, scale_num, scale_shift, post_damp_shift, max_iter, sc, out_w)
        }
        OptKind::LutSpSoa { damp, max_iter } => {
            decode_lut_sp_soa(eg, ch_llr, damp, max_iter, sc, out_w)
        }
    }
}

fn gen_block(
    eg: &EgCyclic,
    sigma: f64,
    mult: f64,
    noise_only: bool,
    rng: &mut Rng,
    cw_w: &mut [u64; MAX_WORDS],
    ch_llr: &mut [f32],
) {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let mw = eg.message_words_len();
    if !noise_only {
        let mut msg_w = [0u64; MAX_WORDS];
        for slot in &mut msg_w[..mw] {
            *slot = rng.next();
        }
        let top_k = eg.message_len() & 63;
        if top_k != 0 {
            msg_w[mw - 1] &= (1u64 << top_k) - 1;
        }
        eg.encode_packed(&msg_w[..mw], &mut cw_w[..w]).unwrap();
    } else {
        cw_w[..w].fill(0);
    }
    let scale = (2.0 / (sigma * sigma)) * mult;
    for c in 0..n {
        let sig = if noise_only {
            0.0
        } else if ((cw_w[c >> 6] >> (c & 63)) & 1) != 0 {
            1.0
        } else {
            -1.0
        };
        ch_llr[c] = (scale * (sig + sigma * rng.gaussian())) as f32;
    }
}

fn self_test() {
    // 1. Verify PhiLut accuracy on [0.05..12.0].
    let lut = PhiLut::new();
    let mut max_lut_err = 0.0f32;
    for i in 1..=200 {
        let x = 0.05 + (i as f32) * 0.06;
        let exact = ((-x as f64).exp().ln_1p() - (-(-x as f64).exp_m1()).ln()) as f32;
        max_lut_err = max_lut_err.max((exact - lut.eval(x)).abs());
    }
    assert!(max_lut_err < 0.02, "PhiLut accuracy bad: {max_lut_err}");

    // 2. Verify SoaF32 matches ScalarNms identically across 100 noisy blocks for s = 4, 5.
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    for &(s, db) in &[(4u32, 3.0f64), (5, 2.8)] {
        let eg = EgCyclic::new(s).unwrap();
        let n = eg.codeword_len();
        let w = eg.words_len();
        let q = eg.votes_per_bit();
        let sigma = sigma_for_ebn0(db, n, eg.message_len());
        let mut sc1 = OptScratch::new(n, q);
        let mut sc2 = OptScratch::new(n, q);
        let mut sc3 = OptScratch::new(n, q);
        let mut sc4 = OptScratch::new(n, q);
        let mut cw_w = [0u64; MAX_WORDS];
        let mut ch_llr = vec![0.0f32; n];
        let mut o1 = [0u64; MAX_WORDS];
        let mut o2 = [0u64; MAX_WORDS];

        for _ in 0..100 {
            gen_block(&eg, sigma, 1.0, false, &mut rng, &mut cw_w, &mut ch_llr);
            let r1 = decode_scalar_nms(&eg, &ch_llr, 0.375, 0.5, 20, &mut sc1, &mut o1);
            let r2 = decode_soa_f32(&eg, &ch_llr, 0.375, 0.5, 20, &mut sc2, &mut o2);
            assert_eq!(r1, r2, "SoaF32 mismatch vs ScalarNms at s={s}");
            if r1.0 {
                assert_eq!(o1[..w], o2[..w]);
            }
        }

        // Check clean and mildly noisy recovery for i16, On-i16, and LUT-SP.
        gen_block(&eg, 0.25, 1.0, false, &mut rng, &mut cw_w, &mut ch_llr);
        let mut o_i16 = [0u64; MAX_WORDS];
        let mut o_on = [0u64; MAX_WORDS];
        let mut o_sp = [0u64; MAX_WORDS];
        // Corrupt 3 bits slightly.
        for idx in [2usize, 19, 41] {
            ch_llr[idx] = -0.3 * ch_llr[idx].signum();
        }
        let ri = decode_soa_i16(&eg, &ch_llr, 3, 3, true, 20, &mut sc3, &mut o_i16);
        let ron = decode_soa_on_i16(&eg, &ch_llr, 1, 2, None, 20, &mut sc4, &mut o_on);
        let rsp = decode_lut_sp_soa(&eg, &ch_llr, 0.75, 20, &mut sc1, &mut o_sp);
        assert!(ri.0 && o_i16[..w] == cw_w[..w]);
        assert!(ron.0 && o_on[..w] == cw_w[..w]);
        assert!(rsp.0 && o_sp[..w] == cw_w[..w]);
    }

    // Also test s = 6 encode/decode recovery for i16 + LUT-SP.
    let eg6 = EgCyclic::new(6).unwrap();
    let n6 = eg6.codeword_len();
    let w6 = eg6.words_len();
    let mut sc6 = OptScratch::new(n6, eg6.votes_per_bit());
    let mut cw6 = [0u64; MAX_WORDS];
    let mut ch6 = vec![0.0f32; n6];
    let mut o6 = [0u64; MAX_WORDS];
    gen_block(&eg6, 0.25, 1.0, false, &mut rng, &mut cw6, &mut ch6);
    for idx in [1usize, 100, 500] {
        ch6[idx] = -0.3 * ch6[idx].signum();
    }
    let ri6 = decode_soa_i16(&eg6, &ch6, 3, 3, true, 20, &mut sc6, &mut o6);
    assert!(ri6.0 && o6[..w6] == cw6[..w6]);
    let rsp6 = decode_lut_sp_soa(&eg6, &ch6, 0.75, 20, &mut sc6, &mut o6);
    assert!(rsp6.0 && o6[..w6] == cw6[..w6]);

    eprintln!("SELF-TEST PASS: PhiLut max_err={max_lut_err:.4e}, SoaF32 == ScalarNms exact across 100+100 blocks, s=4..6 i16/On/LUT-SP ok");
}

fn eval_point(eg: &EgCyclic, db: f64, mult: f64, max_blocks: usize, stop_errs: usize, cfgs: &[OptConfig]) {
    let n = eg.codeword_len();
    let k = eg.message_len();
    let q = eg.votes_per_bit();
    let w = eg.words_len();
    let sigma = sigma_for_ebn0(db, n, k);

    struct Tally {
        blocks: usize,
        errors: usize,
        undetected: usize,
        iters: usize,
        us: f64,
        done: bool,
    }
    let mut tallies: Vec<Tally> = cfgs
        .iter()
        .map(|_| Tally {
            blocks: 0,
            errors: 0,
            undetected: 0,
            iters: 0,
            us: 0.0,
            done: false,
        })
        .collect();
    let mut scratches: Vec<OptScratch> = cfgs.iter().map(|_| OptScratch::new(n, q)).collect();
    let mut rng = Rng(seed_for(0x50F7_E600, n, db));
    let mut cw_w = [0u64; MAX_WORDS];
    let mut ch_llr = vec![0.0f32; n];
    let mut out_w = [0u64; MAX_WORDS];

    for _ in 0..max_blocks {
        gen_block(eg, sigma, mult, false, &mut rng, &mut cw_w, &mut ch_llr);
        let mut all_done = true;
        for (i, cfg) in cfgs.iter().enumerate() {
            let t = &mut tallies[i];
            if t.done {
                continue;
            }
            all_done = false;
            let t0 = Instant::now();
            let (conv, it) = decode_opt(eg, cfg.kind, &ch_llr, &mut scratches[i], &mut out_w);
            t.us += t0.elapsed().as_secs_f64() * 1e6;
            t.blocks += 1;
            t.iters += it;
            if !conv || out_w[..w] != cw_w[..w] {
                t.errors += 1;
                if conv {
                    t.undetected += 1;
                }
                if stop_errs > 0 && t.errors >= stop_errs && t.blocks >= 200 {
                    t.done = true;
                }
            }
        }
        if all_done {
            break;
        }
    }

    for (cfg, t) in cfgs.iter().zip(&tallies) {
        println!(
            "({n},{k}),{:.2},{:.2},{},{},{},{},{:.4e},{:.2},{:.2},{}",
            db,
            mult,
            cfg.name,
            t.blocks,
            t.errors,
            t.undetected,
            t.errors as f64 / t.blocks as f64,
            t.iters as f64 / t.blocks as f64,
            t.us / t.blocks as f64,
            (cfg.scratch_bytes_fn)(n, q),
        );
    }
}

struct Stats {
    mean: f64,
    p99: f64,
    p999: f64,
    max: f64,
}

fn summarize(mut v: Vec<f64>) -> Stats {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |q: f64| v[((v.len() as f64 - 1.0) * q).round() as usize];
    Stats {
        mean: v.iter().sum::<f64>() / v.len() as f64,
        p99: at(0.99),
        p999: at(0.999),
        max: at(1.0),
    }
}

fn run_realtime(eg: &EgCyclic, db: f64, cfg: &OptConfig, sb: usize, nb: usize) {
    let n = eg.codeword_len();
    let k = eg.message_len();
    let q = eg.votes_per_bit();
    let w = eg.words_len();
    let sigma = sigma_for_ebn0(db, n, k);
    let mut sc = OptScratch::new(n, q);
    let mut cw_w = [0u64; MAX_WORDS];
    let mut ch_llr = vec![0.0f32; n];
    let mut out_w = [0u64; MAX_WORDS];

    let mut best_s: Option<Stats> = None;
    let mut best_n: Option<Stats> = None;
    let (mut sig_err, mut sig_und, mut noise_acc) = (0usize, 0usize, 0usize);

    for rep in 0..3 {
        let mut rng = Rng(seed_for(0x9E37_79B9, n, db));
        for _ in 0..20 {
            gen_block(eg, sigma, 1.0, false, &mut rng, &mut cw_w, &mut ch_llr);
            let _ = decode_opt(eg, cfg.kind, &ch_llr, &mut sc, &mut out_w);
        }
        let mut sv = Vec::with_capacity(sb);
        for _ in 0..sb {
            gen_block(eg, sigma, 1.0, false, &mut rng, &mut cw_w, &mut ch_llr);
            let t0 = Instant::now();
            let (conv, _) = decode_opt(eg, cfg.kind, &ch_llr, &mut sc, &mut out_w);
            sv.push(t0.elapsed().as_secs_f64() * 1e6);
            if rep == 0 && (!conv || out_w[..w] != cw_w[..w]) {
                sig_err += 1;
                if conv {
                    sig_und += 1;
                }
            }
        }
        let st = summarize(sv);
        best_s = Some(match best_s {
            None => st,
            Some(p) => Stats {
                mean: p.mean.min(st.mean),
                p99: p.p99.min(st.p99),
                p999: p.p999.min(st.p999),
                max: p.max.min(st.max),
            },
        });

        let mut nv = Vec::with_capacity(nb);
        for _ in 0..nb {
            gen_block(eg, sigma, 1.0, true, &mut rng, &mut cw_w, &mut ch_llr);
            let t0 = Instant::now();
            let (conv, _) = decode_opt(eg, cfg.kind, &ch_llr, &mut sc, &mut out_w);
            nv.push(t0.elapsed().as_secs_f64() * 1e6);
            if rep == 0 && conv {
                noise_acc += 1;
            }
        }
        let nt = summarize(nv);
        best_n = Some(match best_n {
            None => nt,
            Some(p) => Stats {
                mean: p.mean.min(nt.mean),
                p99: p.p99.min(nt.p99),
                p999: p.p999.min(nt.p999),
                max: p.max.min(nt.max),
            },
        });
    }
    let ss = best_s.unwrap();
    let ns = best_n.unwrap();
    println!(
        "({n},{k}),{:.2},{},{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{}",
        db,
        cfg.name,
        sb,
        sig_err,
        sig_und,
        nb,
        noise_acc,
        ss.mean,
        ss.p999,
        ns.mean,
        ns.p999,
        (cfg.scratch_bytes_fn)(n, q),
    );
}

/// A3: Measure flip count and scale-invariant disagreement fraction on (255, 175) signal vs pure noise.
fn run_noise_gate_check() {
    let eg = EgCyclic::new(4).unwrap();
    let n = eg.codeword_len();
    let k = eg.message_len();
    let q = eg.votes_per_bit();
    let w = eg.words_len();
    let db = 3.50;
    let sigma = sigma_for_ebn0(db, n, k);
    let mut sc = OptScratch::new(n, q);
    let mut cw_w = [0u64; MAX_WORDS];
    let mut ch_llr = vec![0.0f32; n];
    let mut out_w = [0u64; MAX_WORDS];
    let mut rng = Rng(seed_for(0xA3A3_0001, n, db));

    let kind = OptKind::SoaI16 {
        scale_num: 3,
        scale_shift: 3,
        edge_damp_half: true,
        max_iter: 20,
    };

    let stats_of = |ch_llr: &[f32], out_w: &[u64]| -> (usize, f64) {
        let mut flips = 0usize;
        let mut dis_cost = 0.0f64;
        let mut tot_cost = 0.0f64;
        for c in 0..n {
            let hard = ch_llr[c] > 0.0;
            let dec = ((out_w[c >> 6] >> (c & 63)) & 1) != 0;
            let mag = ch_llr[c].abs() as f64;
            tot_cost += mag;
            if hard != dec {
                flips += 1;
                dis_cost += mag;
            }
        }
        (flips, dis_cost / tot_cost)
    };

    let mut sig_ok = Vec::new();
    let mut sig_err_und = Vec::new();
    let mut sig_tot = 0usize;
    let mut sig_fail_conv = 0usize;
    for _ in 0..10_000 {
        sig_tot += 1;
        gen_block(&eg, sigma, 1.0, false, &mut rng, &mut cw_w, &mut ch_llr);
        let (conv, _) = decode_opt(&eg, kind, &ch_llr, &mut sc, &mut out_w);
        if conv {
            let st = stats_of(&ch_llr, &out_w);
            if out_w[..w] == cw_w[..w] {
                sig_ok.push(st);
            } else {
                sig_err_und.push(st);
            }
        } else {
            sig_fail_conv += 1;
        }
    }

    let mut noise_acc = Vec::new();
    for _ in 0..1_000 {
        gen_block(&eg, sigma, 1.0, true, &mut rng, &mut cw_w, &mut ch_llr);
        let (conv, _) = decode_opt(&eg, kind, &ch_llr, &mut sc, &mut out_w);
        if conv {
            noise_acc.push(stats_of(&ch_llr, &out_w));
        }
    }

    let mut ok_flips: Vec<usize> = sig_ok.iter().map(|x| x.0).collect();
    let mut ok_frac: Vec<f64> = sig_ok.iter().map(|x| x.1).collect();
    ok_flips.sort_unstable();
    ok_frac.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let mut n_flips: Vec<usize> = noise_acc.iter().map(|x| x.0).collect();
    let mut n_frac: Vec<f64> = noise_acc.iter().map(|x| x.1).collect();
    n_flips.sort_unstable();
    n_frac.sort_by(|a, b| a.partial_cmp(b).unwrap());

    println!("\n# A3 Pure-noise gate check on (255, 175) @ 3.50 dB (SoaI16):");
    println!(
        "signal_correct={} signal_undetected={} signal_nonconv={} | ok_flips(p50,p99,max)=({},{},{}) | ok_dis_frac(p50,p99,max)=({:.4},{:.4},{:.4})",
        sig_ok.len(),
        sig_err_und.len(),
        sig_fail_conv,
        ok_flips[ok_flips.len() / 2],
        ok_flips[(ok_flips.len() * 99) / 100],
        ok_flips[ok_flips.len() - 1],
        ok_frac[ok_frac.len() / 2],
        ok_frac[(ok_frac.len() * 99) / 100],
        ok_frac[ok_frac.len() - 1],
    );
    if !n_flips.is_empty() {
        println!(
            "noise_accepted={}/1000 | noise_flips(min,p50,max)=({},{},{}) | noise_dis_frac(min,p50,max)=({:.4},{:.4},{:.4})",
            noise_acc.len(),
            n_flips[0],
            n_flips[n_flips.len() / 2],
            n_flips[n_flips.len() - 1],
            n_frac[0],
            n_frac[n_frac.len() / 2],
            n_frac[n_frac.len() - 1],
        );
    }
    for &tau in &[0.12, 0.15, 0.18, 0.20, 0.25] {
        let sig_rej = sig_ok.iter().filter(|x| x.1 > tau).count();
        let und_rej = sig_err_und.iter().filter(|x| x.1 > tau).count();
        let n_rem = noise_acc.iter().filter(|x| x.1 <= tau).count();
        println!(
            "gate dis_frac<={tau:.2}: sig_ok_rejected={sig_rej}/{} (new_wer={:.4e}), undetected_caught={und_rej}/{}, noise_left={n_rem}/1000",
            sig_tot,
            (sig_rej + sig_fail_conv + (sig_err_und.len() - und_rej)) as f64 / sig_tot as f64,
            sig_err_und.len(),
        );
    }
}

fn scratch_f32(n: usize, q: usize) -> usize {
    // c2v_f32(q*n) + signs_u8(q*n) + post/post_next(4*n)
    4 * n * q + n * q + 16 * n
}
fn scratch_i16(n: usize, q: usize) -> usize {
    // c2v_i16(q*n) + signs_u8(q*n) [or (q*n)/8 bit-packed] + post/post_next/ch(5*n i32)
    2 * n * q + n * q + 20 * n
}
fn scratch_on_i16(n: usize, q: usize) -> usize {
    // signs_u8(q*n) [note: bit-packed signs would be n*q/8] + m1,m2,sm1,sm2,idx,par + post/ch
    n * q + 10 * n + 20 * n
}

fn build_a1_configs() -> Vec<OptConfig> {
    let mut v = vec![OptConfig {
        name: "Scalar-NMS(a=0.375,d=0.5)".into(),
        kind: OptKind::ScalarNms { scale: 0.375, damp: 0.5, max_iter: 20 },
        scratch_bytes_fn: scratch_f32,
    }];
    // Undamped NMS with small alpha (enables O(n) compressed state!)
    for &a in &[0.1875f32, 0.25, 0.3125, 0.375] {
        v.push(OptConfig {
            name: format!("NMS(a={a},d=1)"),
            kind: OptKind::ScalarNms { scale: a, damp: 1.0, max_iter: 20 },
            scratch_bytes_fn: scratch_on_i16,
        });
    }
    // O(n) compressed posterior-damped NMS
    for &a in &[0.25f32, 0.375] {
        for &pd in &[0.5f32, 0.75] {
            v.push(OptConfig {
                name: format!("PostDamp(a={a},pd={pd})"),
                kind: OptKind::ScalarPostDampedNms { scale: a, post_damp: pd, max_iter: 20 },
                scratch_bytes_fn: scratch_on_i16,
            });
        }
    }
    // SCMS (Savin 2008) with damp=1.0
    for &a in &[0.25f32, 0.375, 0.5] {
        v.push(OptConfig {
            name: format!("SCMS(a={a},d=1)"),
            kind: OptKind::ScalarScms { scale: a, max_iter: 20 },
            scratch_bytes_fn: scratch_f32,
        });
    }
    v
}

fn build_a2_configs() -> Vec<OptConfig> {
    vec![
        OptConfig {
            name: "Scalar-NMS(a=0.375,d=0.5)".into(),
            kind: OptKind::ScalarNms { scale: 0.375, damp: 0.5, max_iter: 20 },
            scratch_bytes_fn: scratch_f32,
        },
        OptConfig {
            name: "SoA-f32(a=0.375,d=0.5)".into(),
            kind: OptKind::SoaF32 { scale: 0.375, damp: 0.5, max_iter: 20 },
            scratch_bytes_fn: scratch_f32,
        },
        OptConfig {
            name: "SoA-i16(a=3/8,d=0.5)".into(),
            kind: OptKind::SoaI16 { scale_num: 3, scale_shift: 3, edge_damp_half: true, max_iter: 20 },
            scratch_bytes_fn: scratch_i16,
        },
        OptConfig {
            name: "SoA-On-i16(a=1/4,pd=none)".into(),
            kind: OptKind::SoaOnI16 { scale_num: 1, scale_shift: 2, post_damp_shift: None, max_iter: 20 },
            scratch_bytes_fn: scratch_on_i16,
        },
        OptConfig {
            name: "SoA-On-i16(a=3/8,pd=0.75)".into(),
            kind: OptKind::SoaOnI16 { scale_num: 3, scale_shift: 3, post_damp_shift: Some(2), max_iter: 20 },
            scratch_bytes_fn: scratch_on_i16,
        },
        OptConfig {
            name: "LUT-SP-SoA(d=0.75)".into(),
            kind: OptKind::LutSpSoa { damp: 0.75, max_iter: 20 },
            scratch_bytes_fn: |n, q| 8 * n * q + n * q + 16 * n,
        },
    ]
}

fn main() {
    self_test();
    let mode = std::env::var("MODE").unwrap_or_else(|_| "all".to_string());
    let eg4 = EgCyclic::new(4).unwrap();
    let eg5 = EgCyclic::new(5).unwrap();
    let eg6 = EgCyclic::new(6).unwrap();

    if mode == "screen" || mode == "all" {
        println!("# A1 Check-rule & O(n) screen:");
        println!("code,ebn0,scale,decoder,blocks,errors,undetected,wer,avg_iter,mean_us,scratch_bytes");
        let a1 = build_a1_configs();
        for &db in &[3.0, 3.5] {
            eval_point(&eg4, db, 1.0, 20_000, 100, &a1);
        }
        for &db in &[3.0, 3.25, 3.5] {
            eval_point(&eg5, db, 1.0, 10_000, 100, &a1);
        }
    }

    if mode == "curve" || mode == "all" {
        println!("\n# A2 Vectorized SoA accuracy & speed curves:");
        println!("code,ebn0,scale,decoder,blocks,errors,undetected,wer,avg_iter,mean_us,scratch_bytes");
        let a2 = build_a2_configs();
        for &(db, mb) in &[(3.0, 40_000usize), (3.5, 40_000), (4.0, 20_000)] {
            eval_point(&eg4, db, 1.0, mb, 100, &a2);
        }
        for &(db, mb) in &[(3.0, 10_000usize), (3.25, 10_000), (3.5, 10_000)] {
            eval_point(&eg5, db, 1.0, mb, 100, &a2);
        }
    }

    if mode == "realtime" || mode == "all" {
        run_noise_gate_check();
        println!("\n# A4 Realtime timing & pure-noise worst case:");
        println!("code,ebn0,decoder,sig_blocks,sig_errs,sig_und,noise_blocks,noise_acc,sig_mean_us,sig_p999_us,noise_mean_us,noise_p999_us,scratch_bytes");
        let a2 = build_a2_configs();
        for cfg in &a2 {
            run_realtime(&eg4, 3.65, cfg, 2_000, 1_000);
        }
        for cfg in &a2 {
            run_realtime(&eg5, 3.50, cfg, 1_000, 500);
        }
        for cfg in &a2 {
            run_realtime(&eg6, 3.85, cfg, 200, 100);
        }

        println!("\n# A4 LLR scale mismatch (+/-6 dB) on s=4,5:");
        println!("code,ebn0,scale,decoder,blocks,errors,undetected,wer,avg_iter,mean_us,scratch_bytes");
        let mm = &a2[1..]; // skip scalar baseline
        for &mult in &[10f64.powf(0.6), 1.0, 10f64.powf(-0.6)] {
            eval_point(&eg4, 3.50, mult, 5_000, 100, mm);
            eval_point(&eg5, 3.00, mult, 2_000, 100, mm);
        }
    }
}
