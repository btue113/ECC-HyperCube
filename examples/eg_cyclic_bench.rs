//! Single-block Cyclic EG(2, 2^s) (`ecc_hypercube::EgCyclic`) vs. an in-file equal-rate scalar BCH
//! decoder written in the style of Linux's `lib/bch.c` (byte-table LFSR remainder +
//! Berlekamp-Massey + incremental Chien search; not the Linux kernel C source).
//!
//! Run:
//!   cargo run --release --example eg_cyclic_bench

use ecc_hypercube::EgCyclic;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const MAX_WORDS: usize = 64;

#[inline(always)]
fn xorshift(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

fn poly_deg(p: &[u64]) -> Option<usize> {
    for (wi, &w) in p.iter().enumerate().rev() {
        if w != 0 {
            return Some(wi * 64 + 63 - w.leading_zeros() as usize);
        }
    }
    None
}

fn poly_xor_shift(dst: &mut [u64], src: &[u64], shift: usize) {
    let ws = shift >> 6;
    let bs = shift & 63;
    let Some(sd) = poly_deg(src) else { return };
    let top_w = sd >> 6;
    if bs == 0 {
        for i in 0..=top_w {
            dst[i + ws] ^= src[i];
        }
    } else {
        for i in 0..=top_w {
            dst[i + ws] ^= src[i] << bs;
            if i + ws + 1 < dst.len() {
                dst[i + ws + 1] ^= src[i] >> (64 - bs);
            }
        }
    }
}

fn primitive_poly(m: u32) -> usize {
    match m {
        4 => 0b10011,
        6 => 0b1000011,
        8 => 0b100011101,
        10 => 0b10000001001,
        12 => 0x1053,
        _ => panic!("unsupported m={m}"),
    }
}

/// In-file single-block binary primitive BCH decoder (byte-table LFSR remainder +
/// Berlekamp-Massey + incremental Chien search), written in the style of Linux's `lib/bch.c`
/// (not the kernel C implementation itself).
struct ScalarBch {
    n: usize,
    k: usize,
    t: usize,
    parity_len: usize,
    rem_words: usize,
    exp: Vec<u16>,
    log: Vec<u16>,
    gen_poly: Vec<u64>,
    lfsr_tab: Vec<[u64; 16]>,
}

impl ScalarBch {
    fn new(m: u32, t: usize) -> Self {
        let n = (1usize << m) - 1;
        let poly = primitive_poly(m);
        let mut exp = vec![0u16; 2 * n + 2];
        let mut log = vec![0u16; n + 1];
        let mut x = 1usize;
        for i in 0..n {
            exp[i] = x as u16;
            exp[i + n] = x as u16;
            log[x] = i as u16;
            x <<= 1;
            if x & (1 << m) != 0 {
                x ^= poly;
            }
        }
        let mut g_gf = vec![0u16; n + 1];
        g_gf[0] = 1;
        let mut parity_len = 0usize;
        let mut seen = vec![false; n];
        for i in (1..=2 * t - 1).step_by(2) {
            let mut c = i % n;
            while !seen[c] {
                seen[c] = true;
                for d in (1..=parity_len + 1).rev() {
                    let prod = if g_gf[d] == 0 {
                        0
                    } else {
                        exp[log[g_gf[d] as usize] as usize + c]
                    };
                    g_gf[d] = g_gf[d - 1] ^ prod;
                }
                g_gf[0] = if g_gf[0] == 0 {
                    0
                } else {
                    exp[log[g_gf[0] as usize] as usize + c]
                };
                parity_len += 1;
                c = (c * 2) % n;
            }
        }
        let words = n.div_ceil(64);
        let mut gen_poly = vec![0u64; words + 1];
        for (d, &coeff) in g_gf[..=parity_len].iter().enumerate() {
            assert!(coeff <= 1);
            if coeff == 1 {
                gen_poly[d >> 6] |= 1u64 << (d & 63);
            }
        }
        let rem_words = (parity_len / 64 + 1).min(16);
        let mut lfsr_tab = vec![[0u64; 16]; 256];
        for (byte, entry) in lfsr_tab.iter_mut().enumerate().skip(1) {
            let mut r = [0u64; 17];
            for bit in 0..8 {
                if (byte >> bit) & 1 != 0 {
                    let pos = parity_len + bit;
                    r[pos >> 6] |= 1u64 << (pos & 63);
                }
            }
            for bit in (0..8).rev() {
                let pos = parity_len + bit;
                if (r[pos >> 6] >> (pos & 63)) & 1 != 0 {
                    let sh = bit;
                    for wi in 0..=(parity_len >> 6) {
                        r[wi] ^= gen_poly[wi] << sh;
                        if sh > 0 {
                            r[wi + 1] ^= gen_poly[wi] >> (64 - sh);
                        }
                    }
                }
            }
            let top_w = parity_len >> 6;
            let top_b = parity_len & 63;
            if top_b < 64 {
                r[top_w] &= if top_b == 0 { 0 } else { (1u64 << top_b) - 1 };
            }
            r[(top_w + 1)..17].fill(0);
            entry.copy_from_slice(&r[..16]);
        }

        Self {
            n,
            k: n - parity_len,
            t,
            parity_len,
            rem_words,
            exp,
            log,
            gen_poly,
            lfsr_tab,
        }
    }

    #[inline(always)]
    fn gf_mul(&self, a: u16, b: u16) -> u16 {
        if a == 0 || b == 0 {
            0
        } else {
            self.exp[self.log[a as usize] as usize + self.log[b as usize] as usize]
        }
    }

    #[inline(always)]
    fn gf_inv(&self, a: u16) -> u16 {
        self.exp[self.n - self.log[a as usize] as usize]
    }

    #[inline(always)]
    fn remainder(&self, word: &[u64; MAX_WORDS], rem: &mut [u64; 16]) -> bool {
        let rw = self.rem_words;
        rem[..rw].fill(0);
        if self.parity_len == 0 {
            return true;
        }
        let start = self.n - self.parity_len;
        let sw = start >> 6;
        let sb = start & 63;
        for i in 0..rw {
            let lo = if sw + i < MAX_WORDS {
                word[sw + i] >> sb
            } else {
                0
            };
            let hi = if sb > 0 && sw + i + 1 < MAX_WORDS {
                word[sw + i + 1] << (64 - sb)
            } else {
                0
            };
            rem[i] = lo | hi;
        }
        let top_w = self.parity_len >> 6;
        let top_b = self.parity_len & 63;
        if top_w < rw {
            rem[top_w] &= if top_b == 0 { 0 } else { (1u64 << top_b) - 1 };
        }
        let mut pos = start;

        let feedback_shift = self.parity_len - 8;
        let fw = feedback_shift >> 6;
        let fb = feedback_shift & 63;
        while pos >= 8 {
            pos -= 8;
            let in_byte = ((word[pos >> 6] >> (pos & 63))
                | if (pos & 63) > 56 {
                    word[(pos >> 6) + 1] << (64 - (pos & 63))
                } else {
                    0
                }) as u8;
            let top_byte = ((rem[fw] >> fb)
                | if fb > 56 && fw + 1 < rw {
                    rem[fw + 1] << (64 - fb)
                } else {
                    0
                }) as usize
                & 0xFF;
            for i in (1..rw).rev() {
                rem[i] = (rem[i] << 8) | (rem[i - 1] >> 56);
            }
            rem[0] = (rem[0] << 8) | (in_byte as u64);
            if top_w < rw {
                rem[top_w] &= if top_b == 0 { 0 } else { (1u64 << top_b) - 1 };
                rem[(top_w + 1)..rw].fill(0);
            }
            let tab = &self.lfsr_tab[top_byte];
            for (dst, &src) in rem[..rw].iter_mut().zip(&tab[..rw]) {
                *dst ^= src;
            }
        }
        while pos > 0 {
            pos -= 1;
            let in_bit = (word[pos >> 6] >> (pos & 63)) & 1;
            let fb_pos = self.parity_len - 1;
            let top_bit_val = (rem[fb_pos >> 6] >> (fb_pos & 63)) & 1;
            for i in (1..rw).rev() {
                rem[i] = (rem[i] << 1) | (rem[i - 1] >> 63);
            }
            rem[0] = (rem[0] << 1) | in_bit;
            if top_bit_val != 0 {
                for (dst, &g) in rem[..rw].iter_mut().zip(&self.gen_poly[..rw]) {
                    *dst ^= g;
                }
            }
            if top_w < rw {
                rem[top_w] &= if top_b == 0 { 0 } else { (1u64 << top_b) - 1 };
            }
        }
        rem[..rw].iter().fold(0u64, |acc, &x| acc | x) == 0
    }

    fn decode_words(
        &self,
        word: &mut [u64; MAX_WORDS],
        syn: &mut [u16],
        c_poly: &mut [u16],
        b_poly: &mut [u16],
        t_poly: &mut [u16],
    ) -> bool {
        let n = self.n;
        let two_t = 2 * self.t;
        let mut rem = [0u64; 16];
        if self.remainder(word, &mut rem) {
            return true;
        }
        syn[..=two_t].fill(0);
        for (wi, &rw_val) in rem.iter().enumerate().take(self.rem_words) {
            let mut w = rw_val;
            while w != 0 {
                let bi = w.trailing_zeros() as usize;
                w &= w - 1;
                let pos = wi * 64 + bi;
                for j in (1..=two_t).step_by(2) {
                    syn[j] ^= self.exp[(pos * j) % n];
                }
            }
        }
        for j in 1..=self.t {
            let sj = syn[j];
            syn[2 * j] = if sj == 0 {
                0
            } else {
                self.exp[2 * self.log[sj as usize] as usize]
            };
        }

        c_poly[..=two_t].fill(0);
        b_poly[..=two_t].fill(0);
        c_poly[0] = 1;
        b_poly[0] = 1;
        let mut l_deg = 0usize;
        let mut m_shift = 1usize;
        let mut b_val = 1u16;

        for r_step in (1..=two_t).step_by(2) {
            let mut disc = syn[r_step];
            for i in 1..=l_deg {
                disc ^= self.gf_mul(c_poly[i], syn[r_step - i]);
            }
            if disc != 0 {
                t_poly[..=l_deg].copy_from_slice(&c_poly[..=l_deg]);
                let scale = self.gf_mul(disc, self.gf_inv(b_val));
                for i in 0..=l_deg {
                    if b_poly[i] != 0 {
                        c_poly[i + m_shift] ^= self.gf_mul(scale, b_poly[i]);
                    }
                }
                if 2 * l_deg < r_step {
                    let old_l = l_deg;
                    l_deg = r_step - l_deg;
                    b_poly[..=old_l].copy_from_slice(&t_poly[..=old_l]);
                    b_poly[old_l + 1..=l_deg].fill(0);
                    b_val = disc;
                    m_shift = 2;
                } else {
                    m_shift += 2;
                }
            } else {
                m_shift += 2;
            }
        }
        if l_deg > self.t {
            return false;
        }

        let mut cur = [0u16; 128];
        let mut step_log = [0usize; 128];
        let mut n_act = 0usize;
        for (i, &ci) in c_poly.iter().enumerate().take(l_deg + 1).skip(1) {
            if ci != 0 {
                cur[n_act] = self.log[ci as usize];
                step_log[n_act] = n - (i % n);
                n_act += 1;
            }
        }
        let mut roots_found = 0usize;
        let mut err_pos = [0u16; 128];
        for pos in 0..n {
            let mut sum = 1u16;
            for a in 0..n_act {
                sum ^= self.exp[cur[a] as usize];
                let nxt = cur[a] as usize + step_log[a];
                cur[a] = (if nxt >= n { nxt - n } else { nxt }) as u16;
            }
            if sum == 0 {
                err_pos[roots_found] = pos as u16;
                roots_found += 1;
                if roots_found == l_deg {
                    break;
                }
            }
        }
        if roots_found != l_deg {
            return false;
        }
        for &p in &err_pos[..roots_found] {
            let idx = p as usize;
            word[idx >> 6] ^= 1u64 << (idx & 63);
        }
        true
    }
}

fn bch_wer_exact(n: usize, t: usize, p: f64) -> f64 {
    if p <= 0.0 {
        return 0.0;
    }
    let lp = p.ln();
    let lq = (1.0 - p).ln();
    let mut lc = 0.0f64;
    let mut ok = 0.0;
    for i in 0..=t {
        if i > 0 {
            lc += ((n - i + 1) as f64).ln() - (i as f64).ln();
        }
        ok += (lc + i as f64 * lp + (n - i) as f64 * lq).exp();
    }
    (1.0 - ok).max(0.0)
}

fn noise_words(n: usize, words: usize, thresh: u64, rng: &mut u64, out: &mut [u64; MAX_WORDS]) {
    out[..words].fill(0);
    if thresh == 0 {
        return;
    }
    for c in 0..n {
        if xorshift(rng) < thresh {
            out[c >> 6] |= 1u64 << (c & 63);
        }
    }
}

fn make_bch_pool(
    bch: &ScalarBch,
    count: usize,
    thresh: u64,
    rng: &mut u64,
) -> Vec<[u64; MAX_WORDS]> {
    let n = bch.n;
    let words = n.div_ceil(64);
    let mut out = vec![[0u64; MAX_WORDS]; count];
    for slot in out.iter_mut() {
        for pos in 0..bch.k {
            if xorshift(rng) & 1 != 0 {
                poly_xor_shift(slot, &bch.gen_poly, pos);
            }
        }
        let mut e = [0u64; MAX_WORDS];
        noise_words(n, words, thresh, rng, &mut e);
        for i in 0..words {
            slot[i] ^= e[i];
        }
    }
    out
}

fn sanity_check_bch(bch: &ScalarBch, rng: &mut u64) {
    let words = bch.n.div_ceil(64);
    let mut syn = vec![0u16; 2 * bch.t + 2];
    let mut cp = vec![0u16; 2 * bch.t + 4];
    let mut bp = vec![0u16; 2 * bch.t + 4];
    let mut tp = vec![0u16; 2 * bch.t + 4];
    for trial in 0..64 {
        let mut cw = [0u64; MAX_WORDS];
        for pos in 0..bch.k {
            if xorshift(rng) & 1 != 0 {
                poly_xor_shift(&mut cw, &bch.gen_poly, pos);
            }
        }
        let mut rx = cw;
        let flips = if trial == 0 { 0 } else { (trial % bch.t) + 1 };
        let mut picked = Vec::with_capacity(flips);
        while picked.len() < flips {
            let p = (xorshift(rng) as usize) % bch.n;
            if !picked.contains(&p) {
                picked.push(p);
                rx[p >> 6] ^= 1u64 << (p & 63);
            }
        }
        let ok = bch.decode_words(&mut rx, &mut syn, &mut cp, &mut bp, &mut tp);
        assert!(
            ok && rx[..words] == cw[..words],
            "ScalarBch failed on {flips} <= t={} flips!",
            bch.t
        );
    }
}

fn run_point(
    eg: &EgCyclic,
    bch_hi: &ScalarBch,
    bch_lo: &ScalarBch,
    p: f64,
    frames: usize,
    rng: &mut u64,
) {
    let thresh = if p <= 0.0 {
        0
    } else {
        (p * (u64::MAX as f64)) as u64
    };
    let w = eg.words_len();
    let mw = eg.message_words_len();

    let mut errs = 0usize;
    let mut misdecodes = 0usize;
    let mut used_peel_cnt = 0usize;
    let mut rx = [0u64; MAX_WORDS];

    if p > 0.0 {
        for _ in 0..frames {
            noise_words(eg.codeword_len(), w, thresh, rng, &mut rx);
            let out = eg.decode_packed(&mut rx[..w]).unwrap();
            if out.used_peel {
                used_peel_cnt += 1;
            }
            if rx[..w].iter().any(|&x| x != 0) {
                errs += 1;
                if out.converged {
                    misdecodes += 1;
                }
            }
        }
    }

    let pool_len = 2048usize;
    let mut pool = vec![[0u64; MAX_WORDS]; pool_len];
    let mut msg_w = [0u64; MAX_WORDS];
    for slot in pool.iter_mut() {
        for m in msg_w[..mw].iter_mut() {
            *m = xorshift(rng);
        }
        eg.encode_packed(&msg_w[..mw], &mut slot[..w]).unwrap();
        let mut e = [0u64; MAX_WORDS];
        noise_words(eg.codeword_len(), w, thresh, rng, &mut e);
        for i in 0..w {
            slot[i] ^= e[i];
        }
    }

    let t0 = Instant::now();
    let mut eg_runs = 0usize;
    let mut work = [0u64; MAX_WORDS];
    while t0.elapsed() < Duration::from_millis(250) {
        for src in &pool {
            work[..w].copy_from_slice(&src[..w]);
            black_box(eg.decode_packed(black_box(&mut work[..w])).unwrap());
            eg_runs += 1;
        }
    }
    let eg_mbps = eg.message_len() as f64 * eg_runs as f64 / (t0.elapsed().as_secs_f64() * 1e6);

    let bch_pool = make_bch_pool(bch_lo, pool_len, thresh, rng);
    let mut syn_b = vec![0u16; 2 * bch_lo.t + 2];
    let mut cp = vec![0u16; 2 * bch_lo.t + 4];
    let mut bp = vec![0u16; 2 * bch_lo.t + 4];
    let mut tp = vec![0u16; 2 * bch_lo.t + 4];
    let t1 = Instant::now();
    let mut bch_runs = 0usize;
    while t1.elapsed() < Duration::from_millis(250) {
        for src in &bch_pool {
            work[..w].copy_from_slice(&src[..w]);
            black_box(bch_lo.decode_words(
                black_box(&mut work),
                &mut syn_b,
                &mut cp,
                &mut bp,
                &mut tp,
            ));
            bch_runs += 1;
        }
    }
    let bch_mbps = bch_lo.k as f64 * bch_runs as f64 / (t1.elapsed().as_secs_f64() * 1e6);

    println!(
        "p={:5.2}% | EG {:7.4}% ({:4}/{}, mis={:3}) | BCH({},{},t={}) {:7.4}% / ({},{},t={}) {:7.4}% | 1-blk EG {:6.0} Mbps vs BCH {:5.0} Mbps | peel {:4.1}%",
        100.0 * p,
        if p == 0.0 { 0.0 } else { 100.0 * errs as f64 / frames as f64 },
        errs,
        frames,
        misdecodes,
        bch_hi.n,
        bch_hi.k,
        bch_hi.t,
        100.0 * bch_wer_exact(bch_hi.n, bch_hi.t, p),
        bch_lo.n,
        bch_lo.k,
        bch_lo.t,
        100.0 * bch_wer_exact(bch_lo.n, bch_lo.t, p),
        eg_mbps,
        bch_mbps,
        if p == 0.0 { 0.0 } else { 100.0 * used_peel_cnt as f64 / frames as f64 },
    );
}

/// Multi-threaded high-statistics WER measurement for one `(s, p)` point (used by `scripts/eg_curves.py`).
/// Stops once `target_errors` bad blocks or `max_frames` total blocks are reached.
fn run_wer_point(s: u32, p: f64, target_errors: usize, max_frames: usize) {
    let eg = EgCyclic::new(s).unwrap();
    let w = eg.words_len();
    let n = eg.codeword_len();
    let thresh = if p <= 0.0 {
        0
    } else {
        (p * (u64::MAX as f64)) as u64
    };
    let n_threads = std::thread::available_parallelism()
        .map(|v| v.get().min(8))
        .unwrap_or(1);
    let total_frames = AtomicUsize::new(0);
    let total_errors = AtomicUsize::new(0);
    let total_mis = AtomicUsize::new(0);
    let chunk = 4096usize;

    std::thread::scope(|scope| {
        for tid in 0..n_threads {
            let eg_ref = &eg;
            let tf = &total_frames;
            let te = &total_errors;
            let tm = &total_mis;
            scope.spawn(move || {
                let mut rng = 0x5EED_E600_0000_0001u64
                    ^ ((s as u64) << 40)
                    ^ ((p.to_bits()) >> 12)
                    ^ ((tid as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                let mut rx = [0u64; MAX_WORDS];
                loop {
                    if te.load(Ordering::Relaxed) >= target_errors {
                        break;
                    }
                    let prev = tf.fetch_add(chunk, Ordering::Relaxed);
                    if prev >= max_frames {
                        tf.fetch_sub(chunk, Ordering::Relaxed);
                        break;
                    }
                    let count = chunk.min(max_frames - prev);
                    if count < chunk {
                        tf.fetch_sub(chunk - count, Ordering::Relaxed);
                    }
                    let mut errs = 0usize;
                    let mut mis = 0usize;
                    for _ in 0..count {
                        noise_words(n, w, thresh, &mut rng, &mut rx);
                        let out = eg_ref.decode_packed(&mut rx[..w]).unwrap();
                        if rx[..w].iter().any(|&x| x != 0) {
                            errs += 1;
                            if out.converged {
                                mis += 1;
                            }
                        }
                    }
                    if errs > 0 {
                        te.fetch_add(errs, Ordering::Relaxed);
                    }
                    if mis > 0 {
                        tm.fetch_add(mis, Ordering::Relaxed);
                    }
                }
            });
        }
    });

    let errs = total_errors.load(Ordering::Relaxed);
    let frames = total_frames.load(Ordering::Relaxed);
    let mis = total_mis.load(Ordering::Relaxed);
    println!(
        "s={} n={} k={} p={:.6} errors {} / {} words mis={} wer={:.4e}",
        s,
        n,
        eg.message_len(),
        p,
        errs,
        frames,
        mis,
        errs as f64 / frames.max(1) as f64
    );
}

/// Equal-rate BCH bracket for `eg`: the highest-rate `t` with `k >= k_EG`, and `t + 1`.
fn bch_bracket(eg: &EgCyclic) -> (ScalarBch, ScalarBch) {
    let m = 2 * eg.s();
    let t_hi = (1..400)
        .take_while(|&t| ScalarBch::new(m, t).k >= eg.message_len())
        .last()
        .unwrap_or(1);
    (ScalarBch::new(m, t_hi), ScalarBch::new(m, t_hi + 1))
}

/// Median over `reps` runs of the mean decode time per block (µs) of `decode` over `pool`.
fn median_us(
    pool: &[[u64; MAX_WORDS]],
    reps: usize,
    mut decode: impl FnMut(&mut [u64; MAX_WORDS]),
) -> f64 {
    let mut work = [0u64; MAX_WORDS];
    let mut copy_runs = 0usize;
    let tc = Instant::now();
    while tc.elapsed() < Duration::from_millis(50) {
        for src in pool {
            work = *black_box(src);
            black_box(&mut work);
            copy_runs += 1;
        }
    }
    let copy_us = tc.elapsed().as_secs_f64() * 1e6 / copy_runs as f64;
    let mut times: Vec<f64> = (0..reps)
        .map(|_| {
            let t0 = Instant::now();
            let mut runs = 0usize;
            while t0.elapsed() < Duration::from_millis(150) {
                for src in pool {
                    work = *black_box(src);
                    decode(black_box(&mut work));
                    runs += 1;
                }
            }
            t0.elapsed().as_secs_f64() * 1e6 / runs as f64
        })
        .collect();
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (times[reps / 2] - copy_us).max(0.0)
}

/// Single-thread decode latency for one `(s, p)` point (used by `scripts/eg_curves.py`):
/// mean µs per block for `EgCyclic` and both bracketing BCH codes, each on its own noisy pool.
fn run_latency_point(s: u32, p: f64) {
    let eg = EgCyclic::new(s).unwrap();
    let (bch_hi, bch_lo) = bch_bracket(&eg);
    let (w, mw, n) = (eg.words_len(), eg.message_words_len(), eg.codeword_len());
    let thresh = if p <= 0.0 {
        0
    } else {
        (p * (u64::MAX as f64)) as u64
    };
    let mut rng = 0x1A7E_0000_0000_0001u64 ^ ((s as u64) << 40) ^ (p.to_bits() >> 12);
    let pool_len = 4096usize;

    let mut eg_pool = vec![[0u64; MAX_WORDS]; pool_len];
    let mut msg_w = [0u64; MAX_WORDS];
    for slot in eg_pool.iter_mut() {
        for m in msg_w[..mw].iter_mut() {
            *m = xorshift(&mut rng);
        }
        eg.encode_packed(&msg_w[..mw], &mut slot[..w]).unwrap();
        let mut e = [0u64; MAX_WORDS];
        noise_words(n, w, thresh, &mut rng, &mut e);
        for i in 0..w {
            slot[i] ^= e[i];
        }
    }
    let eg_us = median_us(&eg_pool, 7, |x| {
        black_box(eg.decode_packed(&mut x[..w]).unwrap());
    });

    let mut bch_us = [0.0f64; 2];
    for (slot, bch) in bch_us.iter_mut().zip([&bch_hi, &bch_lo]) {
        let pool = make_bch_pool(bch, pool_len, thresh, &mut rng);
        let mut syn = vec![0u16; 2 * bch.t + 2];
        let mut cp = vec![0u16; 2 * bch.t + 4];
        let mut bp = vec![0u16; 2 * bch.t + 4];
        let mut tp = vec![0u16; 2 * bch.t + 4];
        *slot = median_us(&pool, 7, |x| {
            black_box(bch.decode_words(x, &mut syn, &mut cp, &mut bp, &mut tp));
        });
    }
    println!(
        "latency s={} n={} p={:.6} eg_us={:.4} bch_hi_us={:.4} bch_lo_us={:.4} t_hi={} t_lo={}",
        s, n, p, eg_us, bch_us[0], bch_us[1], bch_hi.t, bch_lo.t
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 && args[1] == "point" {
        if args.len() != 6 {
            eprintln!("usage: eg_cyclic_bench point <s> <p> <target_errors> <max_frames>");
            std::process::exit(2);
        }
        let s: u32 = args[2].parse().expect("s");
        let p: f64 = args[3].parse().expect("p");
        let target_errors: usize = args[4].parse().expect("target_errors");
        let max_frames: usize = args[5].parse().expect("max_frames");
        run_wer_point(s, p, target_errors, max_frames);
        return;
    }
    if args.len() >= 2 && args[1] == "latency" {
        if args.len() != 4 {
            eprintln!("usage: eg_cyclic_bench latency <s> <p>");
            std::process::exit(2);
        }
        let s: u32 = args[2].parse().expect("s");
        let p: f64 = args[3].parse().expect("p");
        run_latency_point(s, p);
        return;
    }

    let mut rng = 0xCAFE_BABE_1234_5678u64;
    let configs: &[(u32, &[f64], usize)] = &[
        (4, &[0.0, 0.005, 0.010, 0.015, 0.020, 0.025], 65536),
        (5, &[0.0, 0.002, 0.0075, 0.010, 0.015, 0.020], 65536),
        (6, &[0.0, 0.005, 0.0075, 0.010, 0.0125], 16384),
    ];

    for &(s, ps, frames) in configs {
        let eg = EgCyclic::new(s).unwrap();
        let (bch_hi, bch_lo) = bch_bracket(&eg);
        sanity_check_bch(&bch_lo, &mut rng);
        println!(
            "\n=== EG(2, 2^{}) : n = {}, k = {} ({:.1}%), q = {} shifts ({} B), t_1step = {}, flip_cap = {} ===",
            s,
            eg.codeword_len(),
            eg.message_len(),
            100.0 * eg.rate(),
            eg.votes_per_bit(),
            eg.votes_per_bit() * 4,
            eg.guaranteed_flips(),
            eg.max_accepted_flips()
        );
        for &p in ps {
            run_point(&eg, &bch_hi, &bch_lo, p, frames, &mut rng);
        }
    }
}
