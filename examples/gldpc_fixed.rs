//! Bit-true fixed-point SISO comparison and quantization benchmark for `HypercubeGldpc`.
//!
//! Compares floating-point `HypercubeGldpc` (`f32`) against three pure-integer component SISO
//! decoders under the same flooding schedule (`max_iters = 50`) and quantized channel inputs:
//! 1. **Sign/log-magnitude FWHT Hartmann–Rudolph (`hr-fixed`)**: integer `phi_lut`, additive
//!    FWHT + 1-bit XOR-parity butterfly, 32- or 64-entry `exp2` LUT, signed additive inverse
//!    FWHT in `Q_acc = q_frac + m + 2` bits, and `log2` LUT extrinsic conversion.
//! 2. **Chase-II / Pyndiah (`chase`)**: `2^p` test patterns (`p = 3` or `4`) on the least-reliable
//!    bits, integer extended-Hamming syndrome decoding, and competing-codeword extrinsic LLRs.
//! 3. **Syndrome Min-Sum (`minsum`)**: pure add/compare/select over weight-0/1/2/3 minimum
//!    disagreement patterns matching the bit-level extended-Hamming syndrome.
//!
//! ```sh
//! cargo run --release --example gldpc_fixed -- selftest
//! cargo run --release --example gldpc_fixed -- tune
//! cargo run --release --example gldpc_fixed -- sweep > docs/wer/gldpc_fixed.csv
//! ```

use ecc_hypercube::{GldpcRate, HypercubeGldpc};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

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

fn seed(tag: u64, db: f64, thread: usize) -> u64 {
    let mut z = tag ^ (((db * 1000.0).round() as i64 as u64) << 32) ^ thread as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

/// Exact extended-Hamming syndrome: returns `(overall_parity, pos_syndrome)`.
/// A word is valid iff `p0 == 0 && s == 0`. Flipping bit `s` toggles `p0` and XORs `s` with `s`.
#[inline(always)]
fn ehamming_syndrome(bits: u32, n_cube: usize) -> (u32, usize) {
    let p0 = bits.count_ones() & 1;
    let mut s = ((bits & 0xAAAA_AAAA).count_ones() & 1)
        | (((bits & 0xCCCC_CCCC).count_ones() & 1) << 1)
        | (((bits & 0xF0F0_F0F0).count_ones() & 1) << 2)
        | (((bits & 0xFF00_FF00).count_ones() & 1) << 3);
    if n_cube == 32 {
        s |= ((bits & 0xFFFF_0000).count_ones() & 1) << 4;
    }
    (p0, s as usize)
}

#[inline(always)]
fn hard_mask_from_llrs(llrs: &[i32]) -> u32 {
    let mut m = 0u32;
    for (i, &l) in llrs.iter().enumerate() {
        if l > 0 {
            m |= 1u32 << i;
        }
    }
    m
}

fn all_syndromes_zero_i32(n: usize, rate: GldpcRate, perm: &[usize], l_tot: &[i32]) -> bool {
    for a in 0..(n / 16) {
        let base = a * 16;
        let bits = hard_mask_from_llrs(&l_tot[base..base + 16]);
        let (p0, s) = ehamming_syndrome(bits, 16);
        if p0 != 0 || s != 0 {
            return false;
        }
    }
    let nb_len = match rate {
        GldpcRate::Rate3_8 => 16,
        GldpcRate::Rate1_2 => 32,
    };
    for b in 0..(n / nb_len) {
        let base = b * nb_len;
        let mut bits = 0u32;
        for (i, &p) in perm[base..base + nb_len].iter().enumerate() {
            if l_tot[p] > 0 {
                bits |= 1u32 << i;
            }
        }
        let (p0, s) = ehamming_syndrome(bits, nb_len);
        if p0 != 0 || s != 0 {
            return false;
        }
    }
    true
}

/// Bit-level soft-in/soft-out component decoder operating solely on signed integer LLRs.
trait ComponentSiso: Sync {
    fn label(&self) -> &'static str;
    fn q_msg(&self) -> u32;
    fn q_acc(&self) -> u32;
    fn delta(&self) -> f64;
    fn lut_entries(&self) -> usize;
    fn max_msg(&self) -> i32 {
        (1i32 << (self.q_msg() - 1)) - 1
    }
    fn decode_cube(&self, n_cube: usize, l_in: &[i32], l_ext: &mut [i32]);
}

/// Forward/inverse unnormalized Walsh–Hadamard transform in place (`sum_a (-1)^{<a,x>} v[a]`).
#[inline]
fn fwht_i32(buf: &mut [i32]) {
    let n = buf.len();
    let mut half = 1usize;
    while half < n {
        let mut base = 0usize;
        while base < n {
            for i in 0..half {
                let u = buf[base + i];
                let v = buf[base + half + i];
                buf[base + i] = u + v;
                buf[base + half + i] = u - v;
            }
            base += 2 * half;
        }
        half *= 2;
    }
}

/// 1-bit XOR butterfly matching `e0' = e0*e1, o0' = o0*o1, e1' = e0*o1, o1' = o0*e1` in `GF(2)`.
#[inline]
fn xor_product_butterfly(e_p: &mut [u8], o_p: &mut [u8], n: usize) {
    let mut half = 1usize;
    while half < n {
        let mut base = 0usize;
        while base < n {
            for i in 0..half {
                let i0 = base + i;
                let i1 = base + half + i;
                let e0 = e_p[i0];
                let o0 = o_p[i0];
                let e1 = e_p[i1];
                let o1 = o_p[i1];
                e_p[i0] = e0 ^ e1;
                o_p[i0] = o0 ^ o1;
                e_p[i1] = e0 ^ o1;
                o_p[i1] = o0 ^ e1;
            }
            base += 2 * half;
        }
        half *= 2;
    }
}

/// Bit-true sign / log-magnitude FWHT Hartmann–Rudolph component SISO.
#[derive(Clone)]
struct HrFixedSiso {
    q_msg: u32,
    q_frac: u32,
    f_lam: u32,
    lut_bits: u32,
    q_t: u32,
    delta: f64,
    m_msg: i32,
    phi_lut: Vec<u16>,
    t_lut: Vec<u16>,
    exp2_frac_lut: Vec<i32>,
    log2_mant_lut: Vec<i32>,
    ln2_over_delta_q: i64,
}

impl HrFixedSiso {
    fn new(q_msg: u32, q_frac: u32, lut_bits: u32, delta: f64) -> Self {
        let f_lam = lut_bits.max(8);
        let q_t = 8u32;
        let m_msg = (1i32 << (q_msg - 1)) - 1;
        let lut_len = 1usize << lut_bits;

        let mut phi_lut = Vec::with_capacity(m_msg as usize + 1);
        let mut t_lut = Vec::with_capacity(m_msg as usize + 1);
        let t_max = ((1u32 << q_t) - 1) as f64;
        for mag in 0..=m_msg as usize {
            // Small nonzero floor at mag=0 avoids 0/0 in B[x] = t_x * B_tilde[x];
            // derive phi_lut[0] from quantized t_lut[0] so numerator and denominator match.
            let l_val = if mag == 0 {
                (0.25 * delta).max(0.05)
            } else {
                mag as f64 * delta
            };
            let th = (0.5 * l_val).tanh().max(1e-6);
            let t_q = (th * t_max).round().clamp(1.0, t_max) as u16;
            let th_eff = if mag == 0 { t_q as f64 / t_max } else { th };
            let lam = (-th_eff.log2()) * ((1u32 << f_lam) as f64);
            phi_lut.push((lam.round() as u32).min(u16::MAX as u32) as u16);
            t_lut.push(t_q);
        }

        // Strict bound (2^q_frac - 1) keeps |s0| and |w[x]| strictly below 2^(q_frac + m + 1).
        let exp_scale = ((1i32 << q_frac) - 1) as f64;
        let mut exp2_frac_lut = Vec::with_capacity(lut_len);
        let mut log2_mant_lut = Vec::with_capacity(lut_len);
        for k in 0..lut_len {
            let frac = k as f64 / (lut_len as f64);
            let e_val = if k == 0 {
                (1i32 << q_frac) - 1
            } else {
                (exp_scale * (-frac).exp2()).round() as i32
            };
            exp2_frac_lut.push(e_val);

            let mid_mant = 1.0 + (k as f64 + 0.5) / (lut_len as f64);
            let l_val = (mid_mant.log2() * (lut_len as f64)).round() as i32;
            log2_mant_lut.push(l_val);
        }

        let ln2_over_delta_q = ((std::f64::consts::LN_2 / delta) * 256.0).round() as i64;
        Self {
            q_msg,
            q_frac,
            f_lam,
            lut_bits,
            q_t,
            delta,
            m_msg,
            phi_lut,
            t_lut,
            exp2_frac_lut,
            log2_mant_lut,
            ln2_over_delta_q,
        }
    }

    #[inline(always)]
    fn exp2_fixed(&self, lam_val: i32) -> i32 {
        let int_part = (lam_val >> self.f_lam) as u32;
        if int_part > self.q_frac + 1 {
            return 0;
        }
        let frac_mask = (1i32 << self.lut_bits) - 1;
        let frac_idx = ((lam_val >> (self.f_lam - self.lut_bits)) & frac_mask) as usize;
        let base = self.exp2_frac_lut[frac_idx];
        if int_part == 0 {
            base
        } else {
            (base + (1i32 << (int_part - 1))) >> int_part
        }
    }

    #[inline(always)]
    fn log2_fixed(&self, x: u32) -> i32 {
        debug_assert!(x > 0);
        let msb = 31 - x.leading_zeros();
        let lut_mask = (1u32 << self.lut_bits) - 1;
        let frac_idx = if msb >= self.lut_bits {
            ((x >> (msb - self.lut_bits)) & lut_mask) as usize
        } else {
            ((x << (self.lut_bits - msb)) & lut_mask) as usize
        };
        ((msb as i32) << self.lut_bits) + self.log2_mant_lut[frac_idx]
    }
}

impl ComponentSiso for HrFixedSiso {
    fn label(&self) -> &'static str {
        "hr-fixed"
    }
    fn q_msg(&self) -> u32 {
        self.q_msg
    }
    fn q_acc(&self) -> u32 {
        // Worst case N=32 (m=5) needs q_frac + 5 + 2 signed bits.
        self.q_frac + 7
    }
    fn delta(&self) -> f64 {
        self.delta
    }
    fn lut_entries(&self) -> usize {
        1usize << self.lut_bits
    }

    fn decode_cube(&self, n_cube: usize, l_in: &[i32], l_ext: &mut [i32]) {
        let m_bits = n_cube.trailing_zeros();
        let acc_limit = 1i32 << (self.q_frac + m_bits + 1);

        let mut b_sign = [0u8; 32];
        let mut mag_idx = [0usize; 32];
        let mut f = [0i32; 32];
        for x in 0..n_cube {
            b_sign[x] = u8::from(l_in[x] > 0);
            let mag = l_in[x].unsigned_abs().min(self.m_msg as u32) as usize;
            mag_idx[x] = mag;
            f[x] = self.phi_lut[mag] as i32;
        }

        fwht_i32(&mut f[..n_cube]);

        let mut e_p = [0u8; 32];
        let mut o_p = [0u8; 32];
        e_p[..n_cube].copy_from_slice(&b_sign[..n_cube]);
        xor_product_butterfly(&mut e_p, &mut o_p, n_cube);

        let f0 = f[0];
        let mut s0 = 0i32;
        let mut w = [0i32; 32];
        for a in 0..n_cube {
            let lam_e = (f0 + f[a]) >> 1;
            let lam_o = (f0 - f[a]) >> 1;
            let e_mag = self.exp2_fixed(lam_e);
            let o_mag = self.exp2_fixed(lam_o);
            let e_val = if e_p[a] != 0 { -e_mag } else { e_mag };
            let o_val = if o_p[a] != 0 { -o_mag } else { o_mag };
            s0 += o_val + e_val;
            w[a] = o_val - e_val;
        }

        fwht_i32(&mut w[..n_cube]);
        debug_assert!(s0.abs() < acc_limit);

        for x in 0..n_cube {
            debug_assert!(w[x].abs() < acc_limit);
            let a_val = (s0 + w[x]) >> 1;
            let b_val = (s0 - w[x]) >> 1;
            if a_val <= 0 || b_val == 0 {
                l_ext[x] = 0;
                continue;
            }
            let out_pos = (b_val < 0) ^ (b_sign[x] != 0);
            let u_scaled = (self.t_lut[mag_idx[x]] as u32) * (a_val as u32);
            let v_scaled = b_val.unsigned_abs() << self.q_t;
            let l_mag = if u_scaled <= v_scaled {
                self.m_msg
            } else {
                let log_ratio = self.log2_fixed(u_scaled + v_scaled)
                    - self.log2_fixed(u_scaled - v_scaled);
                let round_bias = 1i64 << (self.lut_bits + 7);
                (((log_ratio as i64 * self.ln2_over_delta_q) + round_bias) >> (self.lut_bits + 8))
                    .clamp(0, self.m_msg as i64) as i32
            };
            l_ext[x] = if out_pos { l_mag } else { -l_mag };
        }
    }
}

/// Bit-true integer Chase-II / Pyndiah SISO (`p` least-reliable positions, `alpha/8`, `beta`).
#[derive(Clone)]
struct ChaseFixedSiso {
    name: &'static str,
    q_msg: u32,
    p_lrb: usize,
    alpha_num: i32,
    beta: i32,
    delta: f64,
    m_msg: i32,
}

impl ChaseFixedSiso {
    fn new(q_msg: u32, p_lrb: usize, alpha_num: i32, beta: i32, delta: f64) -> Self {
        let name = if p_lrb == 3 { "chase-p3" } else { "chase-p4" };
        let m_msg = (1i32 << (q_msg - 1)) - 1;
        Self {
            name,
            q_msg,
            p_lrb,
            alpha_num,
            beta,
            delta,
            m_msg,
        }
    }
}

/// Return indices of up to `limit` smallest magnitudes in `abs_l[0..n_cube]`.
#[inline]
fn find_lrb_indices(abs_l: &[i32], n_cube: usize, limit: usize) -> [usize; 6] {
    let mut best_idx = [0usize; 6];
    let mut best_mag = [i32::MAX; 6];
    for (idx, &mag) in abs_l[..n_cube].iter().enumerate() {
        for slot in 0..limit {
            if mag < best_mag[slot] {
                for j in (slot + 1..limit).rev() {
                    best_mag[j] = best_mag[j - 1];
                    best_idx[j] = best_idx[j - 1];
                }
                best_mag[slot] = mag;
                best_idx[slot] = idx;
                break;
            }
        }
    }
    best_idx
}

#[inline(always)]
fn scale_div8(val: i32, alpha_num: i32, m_msg: i32) -> i32 {
    let prod = val * alpha_num;
    let rounded = if prod >= 0 {
        (prod + 4) / 8
    } else {
        (prod - 4) / 8
    };
    rounded.clamp(-m_msg, m_msg)
}

impl ComponentSiso for ChaseFixedSiso {
    fn label(&self) -> &'static str {
        self.name
    }
    fn q_msg(&self) -> u32 {
        self.q_msg
    }
    fn q_acc(&self) -> u32 {
        self.q_msg + 3
    }
    fn delta(&self) -> f64 {
        self.delta
    }
    fn lut_entries(&self) -> usize {
        0
    }

    fn decode_cube(&self, n_cube: usize, l_in: &[i32], l_ext: &mut [i32]) {
        let mut abs_l = [0i32; 32];
        for x in 0..n_cube {
            abs_l[x] = l_in[x].abs();
        }
        let y = hard_mask_from_llrs(&l_in[..n_cube]);
        let lrb = find_lrb_indices(&abs_l, n_cube, self.p_lrb);

        let patterns = 1usize << self.p_lrb;
        let mut list = [(0u32, 0i32); 16];
        let mut count = 0usize;
        let mut best_c = y;
        let mut best_m = i32::MAX;

        for mask in 0..patterns {
            let mut z = y;
            for (bit_pos, &pos) in lrb.iter().enumerate().take(self.p_lrb) {
                if ((mask >> bit_pos) & 1) != 0 {
                    z ^= 1u32 << pos;
                }
            }
            let (p0, s) = ehamming_syndrome(z, n_cube);
            let c = if p0 == 0 && s == 0 {
                z
            } else if p0 == 1 {
                z ^ (1u32 << s)
            } else {
                continue;
            };

            let mut diff = c ^ y;
            let mut m = 0i32;
            while diff != 0 {
                let idx = diff.trailing_zeros() as usize;
                m += abs_l[idx];
                diff &= diff - 1;
            }
            list[count] = (c, m);
            count += 1;
            if m < best_m {
                best_m = m;
                best_c = c;
            }
        }

        if count == 0 || best_m == i32::MAX {
            l_ext[..n_cube].fill(0);
            return;
        }

        for x in 0..n_cube {
            let best_bit = ((best_c >> x) & 1) != 0;
            let sign = if best_bit { 1 } else { -1 };
            let mut comp_m = i32::MAX;
            for &(c, m) in &list[..count] {
                if (((c >> x) & 1) != 0) != best_bit && m < comp_m {
                    comp_m = m;
                }
            }
            let raw_ext = if comp_m < i32::MAX {
                sign * (comp_m - best_m) - l_in[x]
            } else {
                sign * self.beta
            };
            l_ext[x] = scale_div8(raw_ext, self.alpha_num, self.m_msg);
        }
    }
}

/// Bit-true integer Syndrome Min-Sum SISO (weight-0/1/2/3 minimum disagreement search).
#[derive(Clone)]
struct MinSumFixedSiso {
    q_msg: u32,
    alpha_num: i32,
    delta: f64,
    m_msg: i32,
}

impl MinSumFixedSiso {
    fn new(q_msg: u32, alpha_num: i32, delta: f64) -> Self {
        let m_msg = (1i32 << (q_msg - 1)) - 1;
        Self {
            q_msg,
            alpha_num,
            delta,
            m_msg,
        }
    }
}

#[inline]
fn min_w2(abs_l: &[i32], n_cube: usize, r: usize, forbid: usize) -> i32 {
    let mut best = i32::MAX / 2;
    for j in 0..n_cube {
        let k = j ^ r;
        if j < k && j != forbid && k != forbid {
            let cost = abs_l[j] + abs_l[k];
            if cost < best {
                best = cost;
            }
        }
    }
    best
}

#[inline]
fn min_w3(abs_l: &[i32], lrb: &[usize; 6], r: usize, forbid: usize) -> i32 {
    let mut best = i32::MAX / 2;
    for (i, &a) in lrb.iter().enumerate() {
        if a == forbid {
            continue;
        }
        for &b in lrb.iter().skip(i + 1) {
            if b == forbid {
                continue;
            }
            let c = a ^ b ^ r;
            if c != a && c != b && c != forbid {
                let cost = abs_l[a] + abs_l[b] + abs_l[c];
                if cost < best {
                    best = cost;
                }
            }
        }
    }
    best
}

impl ComponentSiso for MinSumFixedSiso {
    fn label(&self) -> &'static str {
        "minsum"
    }
    fn q_msg(&self) -> u32 {
        self.q_msg
    }
    fn q_acc(&self) -> u32 {
        self.q_msg + 2
    }
    fn delta(&self) -> f64 {
        self.delta
    }
    fn lut_entries(&self) -> usize {
        0
    }

    fn decode_cube(&self, n_cube: usize, l_in: &[i32], l_ext: &mut [i32]) {
        let mut abs_l = [0i32; 32];
        for x in 0..n_cube {
            abs_l[x] = l_in[x].abs();
        }
        let y = hard_mask_from_llrs(&l_in[..n_cube]);
        let (p0, s) = ehamming_syndrome(y, n_cube);
        let lrb = find_lrb_indices(&abs_l, n_cube, 6);

        for (x, out) in l_ext.iter_mut().enumerate().take(n_cube) {
            let m_same = if p0 == 0 && s == 0 {
                0
            } else if p0 == 1 {
                if s != x {
                    abs_l[s]
                } else {
                    min_w3(&abs_l, &lrb, s, x)
                }
            } else {
                min_w2(&abs_l, n_cube, s, x)
            };

            let s1 = s ^ x;
            let m_flip = if p0 == 1 && s1 == 0 {
                0
            } else if p0 == 0 {
                if s1 != x {
                    abs_l[s1]
                } else {
                    min_w3(&abs_l, &lrb, s1, x)
                }
            } else {
                min_w2(&abs_l, n_cube, s1, x)
            };

            let sign = if ((y >> x) & 1) != 0 { 1 } else { -1 };
            let raw_ext = sign * (m_flip - m_same);
            *out = scale_div8(raw_ext, self.alpha_num, self.m_msg);
        }
    }
}

struct FixedScratch {
    l_ch: Vec<i32>,
    l_a: Vec<i32>,
    l_b: Vec<i32>,
    l_tot: Vec<i32>,
}

impl FixedScratch {
    fn new(n: usize) -> Self {
        Self {
            l_ch: vec![0; n],
            l_a: vec![0; n],
            l_b: vec![0; n],
            l_tot: vec![0; n],
        }
    }
}

#[inline(always)]
fn damp_ext(l_new: i32, l_old: i32, iter: usize, m_msg: i32) -> i32 {
    if iter == 0 {
        l_new.clamp(-m_msg, m_msg)
    } else {
        let sum = 3 * l_new + l_old;
        let rounded = if sum >= 0 {
            (sum + 2) / 4
        } else {
            (sum - 2) / 4
        };
        rounded.clamp(-m_msg, m_msg)
    }
}

fn decode_fixed_bp(
    n: usize,
    rate: GldpcRate,
    perm: &[usize],
    siso: &dyn ComponentSiso,
    max_iters: usize,
    scratch: &mut FixedScratch,
) -> (usize, bool) {
    let m_msg = siso.max_msg();
    if all_syndromes_zero_i32(n, rate, perm, &scratch.l_ch) {
        scratch.l_tot.copy_from_slice(&scratch.l_ch);
        return (0, true);
    }
    scratch.l_a.fill(0);
    scratch.l_b.fill(0);

    let nb_len = match rate {
        GldpcRate::Rate3_8 => 16,
        GldpcRate::Rate1_2 => 32,
    };
    let mut in_buf = [0i32; 32];
    let mut ext_buf = [0i32; 32];
    let mut half_iters = 0usize;

    for iter in 0..max_iters {
        // Half-iter 1: Group A (16-bit extended-Hamming cubes).
        for a in 0..(n / 16) {
            let base = a * 16;
            for (x, slot) in in_buf.iter_mut().enumerate().take(16) {
                let idx = base + x;
                *slot = (scratch.l_ch[idx] + scratch.l_b[idx]).clamp(-m_msg, m_msg);
            }
            siso.decode_cube(16, &in_buf[..16], &mut ext_buf[..16]);
            for x in 0..16 {
                let idx = base + x;
                let la = damp_ext(ext_buf[x], scratch.l_a[idx], iter, m_msg);
                scratch.l_a[idx] = la;
                scratch.l_tot[idx] = in_buf[x] + la;
            }
        }
        half_iters += 1;
        if all_syndromes_zero_i32(n, rate, perm, &scratch.l_tot) {
            return (half_iters, true);
        }

        // Half-iter 2: Group B (16-bit for Rate3_8, 32-bit for Rate1_2).
        for b in 0..(n / nb_len) {
            let base = b * nb_len;
            for x in 0..nb_len {
                let p = perm[base + x];
                in_buf[x] = (scratch.l_ch[p] + scratch.l_a[p]).clamp(-m_msg, m_msg);
            }
            siso.decode_cube(nb_len, &in_buf[..nb_len], &mut ext_buf[..nb_len]);
            for x in 0..nb_len {
                let p = perm[base + x];
                let lb = damp_ext(ext_buf[x], scratch.l_b[p], iter, m_msg);
                scratch.l_b[p] = lb;
                scratch.l_tot[p] = in_buf[x] + lb;
            }
        }
        half_iters += 1;
        if all_syndromes_zero_i32(n, rate, perm, &scratch.l_tot) {
            return (half_iters, true);
        }
    }
    (half_iters, false)
}

/// Floating-point `f64` exact Hartmann–Rudolph reference SISO in LLR domain (for `selftest`).
fn hr_exact_llr_f64(l_in: &[f64]) -> Vec<f64> {
    let n = l_in.len();
    let mut e = vec![0.0f64; n];
    let mut o = vec![1.0f64; n];
    for (x, &l) in l_in.iter().enumerate() {
        e[x] = (-0.5 * l).tanh();
    }
    let mut half = 1usize;
    while half < n {
        let mut base = 0usize;
        while base < n {
            for i in 0..half {
                let i0 = base + i;
                let i1 = base + half + i;
                let (e0, o0, e1, o1) = (e[i0], o[i0], e[i1], o[i1]);
                e[i0] = e0 * e1;
                o[i0] = o0 * o1;
                e[i1] = e0 * o1;
                o[i1] = o0 * e1;
            }
            base += 2 * half;
        }
        half *= 2;
    }
    let mut s0 = 0.0f64;
    let mut w = vec![0.0f64; n];
    for a in 0..n {
        s0 += o[a] + e[a];
        w[a] = o[a] - e[a];
    }
    let mut half = 1usize;
    while half < n {
        let mut base = 0usize;
        while base < n {
            for i in 0..half {
                let u = w[base + i];
                let v = w[base + half + i];
                w[base + i] = u + v;
                w[base + half + i] = u - v;
            }
            base += 2 * half;
        }
        half *= 2;
    }
    let mut out = vec![0.0f64; n];
    for x in 0..n {
        let t_in = (-0.5 * l_in[x]).tanh();
        let num = s0 - w[x];
        let den = t_in * (s0 + w[x]);
        let t_ext = (num / den).clamp(-0.999_999_9, 0.999_999_9);
        out[x] = -2.0 * t_ext.atanh();
    }
    out
}

fn selftest() {
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    let mut max_err_hp_16 = 0.0f64;
    let mut max_err_hp_32 = 0.0f64;
    let mut max_err_6b = 0.0f64;

    let hp_siso = HrFixedSiso::new(10, 14, 10, 0.05);
    let p6_siso = HrFixedSiso::new(6, 6, 5, 0.375);
    let chase3 = ChaseFixedSiso::new(6, 3, 4, 24, 0.375);
    let chase4 = ChaseFixedSiso::new(6, 4, 4, 24, 0.375);
    let minsum = MinSumFixedSiso::new(6, 5, 0.375);

    for trial in 0..40 {
        for &n_cube in &[16usize, 32usize] {
            let mut l_f = vec![0.0f64; n_cube];
            let mut l_hp = vec![0i32; n_cube];
            let mut l_6b = vec![0i32; n_cube];
            for x in 0..n_cube {
                // Inject one exact erasure (0) on trial % 5 to exercise mag=0 floor.
                let v = if trial % 5 == 0 && x == trial % n_cube {
                    0.0
                } else {
                    1.5 * rng.gaussian() + 0.6
                };
                l_f[x] = v;
                l_hp[x] = (v / 0.05).round().clamp(-511.0, 511.0) as i32;
                l_6b[x] = (v / 0.375).round().clamp(-31.0, 31.0) as i32;
            }
            let l_ref_for_hp: Vec<f64> = l_hp
                .iter()
                .map(|&v| if v == 0 { 0.05 } else { v as f64 * 0.05 })
                .collect();
            let exact_hp = hr_exact_llr_f64(&l_ref_for_hp);
            let mut ext_hp = vec![0i32; n_cube];
            hp_siso.decode_cube(n_cube, &l_hp, &mut ext_hp);
            for x in 0..n_cube {
                let dec = ext_hp[x] as f64 * 0.05;
                if exact_hp[x].abs() < 15.0 {
                    let err = (dec - exact_hp[x]).abs();
                    if n_cube == 16 {
                        max_err_hp_16 = max_err_hp_16.max(err);
                    } else {
                        max_err_hp_32 = max_err_hp_32.max(err);
                    }
                }
            }

            let l_ref_for_6b: Vec<f64> = l_6b.iter().map(|&v| v as f64 * 0.375).collect();
            let exact_6b = hr_exact_llr_f64(&l_ref_for_6b);
            let mut ext_6b = vec![0i32; n_cube];
            p6_siso.decode_cube(n_cube, &l_6b, &mut ext_6b);
            for x in 0..n_cube {
                let dec = ext_6b[x] as f64 * 0.375;
                if exact_6b[x].abs() < 10.0 && l_6b[x] != 0 {
                    max_err_6b = max_err_6b.max((dec - exact_6b[x]).abs());
                }
                if exact_6b[x].abs() > 1.0 && l_6b[x] != 0 {
                    assert_eq!(
                        ext_6b[x] > 0,
                        exact_6b[x] > 0.0,
                        "sign mismatch at n={n_cube} x={x}: fixed={} exact={}",
                        ext_6b[x],
                        exact_6b[x]
                    );
                }
            }

            // Check Chase and Min-Sum produce bounded, well-formed outputs without panicking.
            let mut ext_tmp = vec![0i32; n_cube];
            for siso in [&chase3 as &dyn ComponentSiso, &chase4, &minsum] {
                siso.decode_cube(n_cube, &l_6b, &mut ext_tmp);
                assert!(ext_tmp.iter().all(|&v| v.abs() <= siso.max_msg()));
            }
        }
    }

    // Verify noiseless codeword sign preservation across all three fixed SISOs.
    let code = HypercubeGldpc::new(512, GldpcRate::Rate3_8).unwrap();
    let msg: Vec<bool> = (0..code.message_len()).map(|i| (i * 7 + 3) % 5 < 2).collect();
    let cw = code.encode(&msg).unwrap();
    let perm = code.group_b_order();
    for siso in [&p6_siso as &dyn ComponentSiso, &chase4, &minsum] {
        let mut sc = FixedScratch::new(code.codeword_len());
        for (i, &b) in cw.iter().enumerate() {
            sc.l_ch[i] = if b { 6 } else { -6 };
        }
        let (hi, conv) = decode_fixed_bp(
            code.codeword_len(),
            code.rate(),
            perm,
            siso,
            50,
            &mut sc,
        );
        assert!(conv && hi == 0);
        for (i, &b) in cw.iter().enumerate() {
            assert_eq!(sc.l_tot[i] > 0, b);
        }
    }

    assert!(
        max_err_hp_16 < 0.06 && max_err_hp_32 < 0.06,
        "high-precision fixed HR diverged: 16={max_err_hp_16:.4}, 32={max_err_hp_32:.4}"
    );
    assert!(
        max_err_6b < 0.85,
        "6-bit fixed HR error unexpectedly high: {max_err_6b:.4}"
    );
    eprintln!(
        "selftest OK: max_err_hp=(N=16: {max_err_hp_16:.5} LLR, N=32: {max_err_hp_32:.5} LLR), max_err_6b={max_err_6b:.4} LLR"
    );
}

struct PointStats {
    words: u64,
    errors: u64,
    undetected: u64,
    mean_iters: f64,
    p999_iters: f64,
}

enum BenchMode<'a> {
    Float,
    Fixed(&'a dyn ComponentSiso, u32),
}

fn eval_point(
    code: &HypercubeGldpc,
    ebn0: f64,
    max_words: u64,
    max_errs: u64,
    mode: &BenchMode<'_>,
) -> PointStats {
    let n = code.codeword_len();
    let k = code.message_len();
    let rate = code.rate();
    let perm = code.group_b_order();
    let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(ebn0 / 10.0))).sqrt();
    let scale = 2.0 / (sigma * sigma);

    let threads = std::thread::available_parallelism()
        .map_or(1, |p| p.get())
        .min(8);
    let words_cnt = AtomicU64::new(0);
    let errs_cnt = AtomicU64::new(0);
    let undet_cnt = AtomicU64::new(0);
    let sum_half_iters = AtomicU64::new(0);
    // Max 50 full iters = 100 half-iters -> histogram bins 0..=100.
    let hist: Vec<AtomicU64> = (0..=100).map(|_| AtomicU64::new(0)).collect();

    std::thread::scope(|scope| {
        for t in 0..threads {
            let (words_cnt, errs_cnt, undet_cnt, sum_half_iters, hist) =
                (&words_cnt, &errs_cnt, &undet_cnt, &sum_half_iters, &hist);
            scope.spawn(move || {
                let mut rng = Rng(seed((n as u64) * 31 + k as u64, ebn0, t));
                let mut float_scratch = code.scratch();
                let mut fixed_scratch = FixedScratch::new(n);
                let mut y_f32 = vec![0.0f32; n];
                let mut msg = vec![false; k];

                while errs_cnt.load(Relaxed) < max_errs
                    && words_cnt.fetch_add(1, Relaxed) < max_words
                {
                    for m in &mut msg {
                        *m = (rng.next() & 1) == 1;
                    }
                    let cw = code.encode(&msg).unwrap();
                    let (hi, conv, wrong) = match mode {
                        BenchMode::Float => {
                            for (i, &b) in cw.iter().enumerate() {
                                let x = if b { 1.0 } else { -1.0 };
                                y_f32[i] = (scale * (x + sigma * rng.gaussian())) as f32;
                            }
                            let (hi, conv) =
                                code.decode_into_scratch(&y_f32, 50, &mut float_scratch).unwrap();
                            let wrong = (0..n).any(|i| float_scratch.bit(i) != cw[i]);
                            (hi, conv, wrong)
                        }
                        BenchMode::Fixed(siso, q_ch) => {
                            let m_ch = (1i32 << (*q_ch - 1)) - 1;
                            let inv_delta = 1.0 / siso.delta();
                            for (i, &b) in cw.iter().enumerate() {
                                let x = if b { 1.0 } else { -1.0 };
                                let llr = scale * (x + sigma * rng.gaussian());
                                fixed_scratch.l_ch[i] =
                                    (llr * inv_delta).round().clamp(-m_ch as f64, m_ch as f64)
                                        as i32;
                            }
                            let (hi, conv) = decode_fixed_bp(
                                n,
                                rate,
                                perm,
                                *siso,
                                50,
                                &mut fixed_scratch,
                            );
                            let wrong = (0..n).any(|i| (fixed_scratch.l_tot[i] > 0) != cw[i]);
                            (hi, conv, wrong)
                        }
                    };
                    sum_half_iters.fetch_add(hi as u64, Relaxed);
                    hist[hi.min(100)].fetch_add(1, Relaxed);
                    if wrong {
                        errs_cnt.fetch_add(1, Relaxed);
                        if conv {
                            undet_cnt.fetch_add(1, Relaxed);
                        }
                    }
                }
            });
        }
    });

    let words = words_cnt.load(Relaxed).min(max_words);
    let errors = errs_cnt.load(Relaxed);
    let undetected = undet_cnt.load(Relaxed);
    let mean_iters = (sum_half_iters.load(Relaxed) as f64 / words.max(1) as f64) * 0.5;
    let target = (0.999 * words as f64).ceil() as u64;
    let mut cum = 0u64;
    let mut p999_half = 100usize;
    for (bin, cnt) in hist.iter().enumerate() {
        cum += cnt.load(Relaxed);
        if cum >= target {
            p999_half = bin;
            break;
        }
    }
    PointStats {
        words,
        errors,
        undetected,
        mean_iters,
        p999_iters: p999_half as f64 * 0.5,
    }
}

fn tune() {
    let code = HypercubeGldpc::new(1024, GldpcRate::Rate1_2).unwrap();
    let ebn0 = 2.50;
    let max_words = 100_000;
    let max_errs = 60;

    let base = eval_point(&code, ebn0, max_words, max_errs, &BenchMode::Float);
    eprintln!(
        "f32 @ {ebn0:.2} dB: wer={:.3e} ({}/{}), mean_iters={:.2}, p999_iters={:.1}",
        base.errors as f64 / base.words as f64,
        base.errors,
        base.words,
        base.mean_iters,
        base.p999_iters
    );

    for q_msg in [6u32, 7u32] {
        let deltas: &[f64] = if q_msg == 6 {
            &[0.15, 0.1875, 0.25]
        } else {
            &[0.09375, 0.125, 0.1875]
        };
        for q_frac in [6u32, 8u32, 10u32] {
            for &delta in deltas {
                let siso = HrFixedSiso::new(q_msg, q_frac, 5, delta);
                let st = eval_point(
                    &code,
                    ebn0,
                    max_words,
                    max_errs,
                    &BenchMode::Fixed(&siso, 6),
                );
                eprintln!(
                    "hr-fixed(q_ch=6,q_msg={q_msg},q_frac={q_frac},q_acc={},delta={delta:.5}): wer={:.3e} ({}/{}), mean_iters={:.2}",
                    siso.q_acc(),
                    st.errors as f64 / st.words as f64,
                    st.errors,
                    st.words,
                    st.mean_iters
                );
            }
        }
    }

    for p_lrb in [4usize] {
        for alpha_num in [4] {
            for beta in [10, 14] {
                let siso = ChaseFixedSiso::new(6, p_lrb, alpha_num, beta, 0.1875);
                let st = eval_point(
                    &code,
                    ebn0,
                    max_words,
                    max_errs,
                    &BenchMode::Fixed(&siso, 6),
                );
                eprintln!(
                    "chase(p={p_lrb},alpha={alpha_num}/8,beta={beta}): wer={:.3e} ({}/{}), undet={}, mean_iters={:.2}",
                    st.errors as f64 / st.words as f64,
                    st.errors,
                    st.words,
                    st.undetected,
                    st.mean_iters
                );
            }
        }
    }

    for alpha_num in [3, 4] {
        let siso = MinSumFixedSiso::new(6, alpha_num, 0.1875);
        let st = eval_point(
            &code,
            ebn0,
            max_words,
            max_errs,
            &BenchMode::Fixed(&siso, 6),
        );
        eprintln!(
            "minsum(alpha={alpha_num}/8,delta=0.1875): wer={:.3e} ({}/{}), undet={}, mean_iters={:.2}",
            st.errors as f64 / st.words as f64,
            st.errors,
            st.words,
            st.undetected,
            st.mean_iters
        );
    }
}

fn print_row(code_label: &str, code: &HypercubeGldpc, mode: &BenchMode<'_>, ebn0: f64, st: &PointStats) {
    let (siso_name, q_ch, q_msg, q_acc, delta, lut_entries) = match mode {
        BenchMode::Float => ("f32", 0, 0, 0, 0.0, 0),
        BenchMode::Fixed(siso, q_ch) => (
            siso.label(),
            *q_ch,
            siso.q_msg(),
            siso.q_acc(),
            siso.delta(),
            siso.lut_entries(),
        ),
    };
    println!(
        "\"{code_label}\",{},{},{siso_name},{q_ch},{q_msg},{q_acc},{delta:.4},{lut_entries},{ebn0:.2},{},{},{},{:.3e},{:.3},{:.1}",
        code.codeword_len(),
        code.message_len(),
        st.words,
        st.errors,
        st.undetected,
        st.errors as f64 / st.words as f64,
        st.mean_iters,
        st.p999_iters
    );
}

fn sweep() {
    println!("code,n,k,siso,q_ch,q_msg,q_acc,delta,lut_entries,ebn0,words,errors,undetected,wer,mean_iters,p999_iters");
    let codes = [
        ("GLDPC (512, 193)", 512usize, GldpcRate::Rate3_8, &[2.50, 2.75, 3.00, 3.25, 3.50][..]),
        ("GLDPC (1024, 513)", 1024usize, GldpcRate::Rate1_2, &[2.25, 2.50, 2.75, 3.00, 3.25][..]),
    ];

    let max_words = 500_000u64;
    let max_errs = 100u64;

    let hr_6_6_01875 = HrFixedSiso::new(6, 6, 5, 0.1875);
    let hr_6_8_01875 = HrFixedSiso::new(6, 8, 5, 0.1875);
    let hr_6_10_01875 = HrFixedSiso::new(6, 10, 5, 0.1875);
    let hr_6_8_lut64 = HrFixedSiso::new(6, 8, 6, 0.1875);
    let hr_6_8_0250 = HrFixedSiso::new(6, 8, 5, 0.250);
    let hr_7_10_0125 = HrFixedSiso::new(7, 10, 6, 0.125);
    let chase_p4 = ChaseFixedSiso::new(6, 4, 4, 12, 0.375);
    let chase_p3 = ChaseFixedSiso::new(6, 3, 4, 12, 0.375);
    let minsum = MinSumFixedSiso::new(6, 4, 0.1875);

    for &(label, n, rate, dbs) in &codes {
        let code = HypercubeGldpc::new(n, rate).unwrap();

        // Float reference
        for &ebn0 in &dbs[..3] {
            let mode = BenchMode::Float;
            let st = eval_point(&code, ebn0, max_words, max_errs, &mode);
            print_row(label, &code, &mode, ebn0, &st);
        }

        // Quantized HR variants across bit widths
        let hr_configs: &[(u32, &HrFixedSiso, &[f64])] = &[
            (5, &hr_6_8_01875, &dbs[..3]),
            (5, &hr_6_8_0250, &dbs[..3]),
            (6, &hr_6_6_01875, &dbs[..3]),
            (6, &hr_6_8_01875, &dbs[..3]),
            (6, &hr_6_10_01875, &dbs[..3]),
            (6, &hr_6_8_lut64, &dbs[..3]),
            (6, &hr_7_10_0125, &dbs[..3]),
        ];
        for &(q_ch, siso, grid) in hr_configs {
            let mode = BenchMode::Fixed(siso, q_ch);
            for &ebn0 in grid {
                let st = eval_point(&code, ebn0, max_words, max_errs, &mode);
                print_row(label, &code, &mode, ebn0, &st);
            }
        }

        // Alternative SISOs (extend Eb/N0 grid so weaker decoders cross WER 1e-4 cleanly)
        let alt_configs: &[(u32, &dyn ComponentSiso, &[f64])] = &[
            (5, &chase_p4, &dbs[..4]),
            (6, &chase_p4, &dbs[..4]),
            (6, &chase_p3, dbs),
            (6, &minsum, dbs),
        ];
        for &(q_ch, siso, grid) in alt_configs {
            let mode = BenchMode::Fixed(siso, q_ch);
            for &ebn0 in grid {
                let st = eval_point(&code, ebn0, max_words, max_errs, &mode);
                print_row(label, &code, &mode, ebn0, &st);
            }
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("selftest") => selftest(),
        Some("tune") => tune(),
        Some("sweep") => sweep(),
        _ => panic!("usage: gldpc_fixed <selftest|tune|sweep>"),
    }
}
