//! Exploratory soft-decision decoders for cyclic Euclidean Geometry codes (`EgCyclic`):
//!
//! 1. `Hard`: existing bit-sliced / peeling hard-decision `EgCyclic::decode_packed`.
//! 2. `1-step APP`: one pass of exact Sum-Product parity votes (`O(n)` scratch).
//! 3. `1-step APP + peel`: 1-step APP followed by hard `EgCyclic::decode_packed` (`O(n)` scratch).
//! 4. `SP-flood`: iterative flooding Sum-Product (exact log-tanh `phi` involution in `f64`).
//! 5. `NMS-flood`: iterative flooding Normalized Min-Sum.
//! 6. `OMS-flood`: iterative flooding Offset Min-Sum.
//!
//! Modes (`MODE` env var): `screen` (default), `curve`, `realtime`.

use ecc_hypercube::EgCyclic;
use std::time::Instant;

const MAX_WORDS: usize = 64;
const MAX_Q: usize = 64;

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

/// Gallager's `phi(x) = -ln(tanh(x/2)) = ln((e^x + 1)/(e^x - 1))`, self-inverse on (0, +inf).
#[inline(always)]
fn phi(x: f64) -> f64 {
    let x = x.clamp(1e-12, 35.0);
    (-x).exp().ln_1p() - (-(-x).exp_m1()).ln()
}

/// Exact Sum-Product check-node update for one even-parity check of length `q`.
/// LLR convention: `L > 0` favors bit `1`.
fn sp_check_node(v2c: &[f32], raw: &mut [f32]) {
    let q = v2c.len();
    let mut phi_vals = [0.0f64; MAX_Q];
    let mut signs = [0u8; MAX_Q];
    let mut total_parity = 0u8;
    let mut sum_phi = 0.0f64;

    for j in 0..q {
        let v = v2c[j] as f64;
        let s = (v > 0.0) as u8;
        signs[j] = s;
        total_parity ^= s;
        let p = phi(v.abs().clamp(1e-7, 30.0));
        phi_vals[j] = p;
        sum_phi += p;
    }

    for j in 0..q {
        let ext_phi = (sum_phi - phi_vals[j]).max(1e-12);
        let mag = phi(ext_phi).min(30.0) as f32;
        let ext_parity = total_parity ^ signs[j];
        raw[j] = if ext_parity == 1 { mag } else { -mag };
    }
}

/// Normalized Min-Sum check-node update.
#[inline(always)]
fn nms_check_node(v2c: &[f32], scale: f32, raw: &mut [f32]) {
    let q = v2c.len();
    let mut min1 = f32::INFINITY;
    let mut min2 = f32::INFINITY;
    let mut min1_idx = 0usize;
    let mut total_parity = 0u8;

    for j in 0..q {
        let v = v2c[j];
        total_parity ^= (v > 0.0) as u8;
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
        let ext_parity = total_parity ^ ((v2c[j] > 0.0) as u8);
        let mag = if j == min1_idx { m2 } else { m1 };
        raw[j] = if ext_parity == 1 { mag } else { -mag };
    }
}

/// Offset Min-Sum check-node update.
#[inline(always)]
fn oms_check_node(v2c: &[f32], offset: f32, raw: &mut [f32]) {
    let q = v2c.len();
    let mut min1 = f32::INFINITY;
    let mut min2 = f32::INFINITY;
    let mut min1_idx = 0usize;
    let mut total_parity = 0u8;

    for j in 0..q {
        let v = v2c[j];
        total_parity ^= (v > 0.0) as u8;
        let a = v.abs();
        if a < min1 {
            min2 = min1;
            min1 = a;
            min1_idx = j;
        } else if a < min2 {
            min2 = a;
        }
    }

    let m1 = (min1 - offset).max(0.0);
    let m2 = (min2 - offset).max(0.0);
    for j in 0..q {
        let ext_parity = total_parity ^ ((v2c[j] > 0.0) as u8);
        let mag = if j == min1_idx { m2 } else { m1 };
        raw[j] = if ext_parity == 1 { mag } else { -mag };
    }
}

#[inline(always)]
fn pack_hard(llrs: &[f32], out: &mut [u64]) {
    out.fill(0);
    for (c, &v) in llrs.iter().enumerate() {
        if v > 0.0 {
            out[c >> 6] |= 1u64 << (c & 63);
        }
    }
}

#[derive(Clone, Copy)]
enum Rule {
    Sp,
    Nms(f32),
    Oms(f32),
}

#[derive(Clone, Copy)]
enum DecoderKind {
    Hard,
    App1,
    App1Peel,
    Flood {
        rule: Rule,
        max_iter: usize,
        damp: f32,
    },
}

struct DecoderConfig {
    name: String,
    kind: DecoderKind,
}

struct Scratch {
    c2v: Vec<f32>,
    post: Vec<f32>,
    post_next: Vec<f32>,
}

impl Scratch {
    fn new(n: usize, q: usize) -> Self {
        Self {
            c2v: vec![0.0; n * q],
            post: vec![0.0; n],
            post_next: vec![0.0; n],
        }
    }
}

struct DecodeOut {
    converged: bool,
    iters: usize,
}

fn decode_with(
    eg: &EgCyclic,
    kind: DecoderKind,
    ch_llr: &[f32],
    scratch: &mut Scratch,
    out_words: &mut [u64; MAX_WORDS],
) -> DecodeOut {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let q = eg.votes_per_bit();
    let d = eg.base_line_offsets();

    match kind {
        DecoderKind::Hard => {
            pack_hard(ch_llr, &mut out_words[..w]);
            let dec = eg.decode_packed(&mut out_words[..w]).unwrap();
            DecodeOut {
                converged: dec.converged,
                iters: if dec.flips == 0 && dec.converged { 0 } else { 1 },
            }
        }
        DecoderKind::App1 | DecoderKind::App1Peel => {
            pack_hard(ch_llr, &mut out_words[..w]);
            if eg.is_codeword_packed(&out_words[..w]).unwrap() {
                return DecodeOut {
                    converged: true,
                    iters: 0,
                };
            }
            scratch.post[..n].copy_from_slice(ch_llr);
            let mut v2c = [0.0f32; MAX_Q];
            let mut raw = [0.0f32; MAX_Q];
            for l in 0..n {
                for j in 0..q {
                    let c = wrap_add(l, d[j] as usize, n);
                    v2c[j] = ch_llr[c];
                }
                sp_check_node(&v2c[..q], &mut raw[..q]);
                for j in 0..q {
                    let c = wrap_add(l, d[j] as usize, n);
                    scratch.post[c] += raw[j];
                }
            }
            pack_hard(&scratch.post[..n], &mut out_words[..w]);
            if matches!(kind, DecoderKind::App1Peel) {
                let dec = eg.decode_packed(&mut out_words[..w]).unwrap();
                DecodeOut {
                    converged: dec.converged,
                    iters: 1,
                }
            } else {
                let converged = eg.is_codeword_packed(&out_words[..w]).unwrap();
                DecodeOut {
                    converged,
                    iters: 1,
                }
            }
        }
        DecoderKind::Flood {
            rule,
            max_iter,
            damp,
        } => {
            pack_hard(ch_llr, &mut out_words[..w]);
            if eg.is_codeword_packed(&out_words[..w]).unwrap() {
                return DecodeOut {
                    converged: true,
                    iters: 0,
                };
            }

            scratch.c2v[..n * q].fill(0.0);
            scratch.post[..n].copy_from_slice(ch_llr);

            let mut v2c = [0.0f32; MAX_Q];
            let mut raw = [0.0f32; MAX_Q];
            let one_minus_damp = 1.0 - damp;

            for iter in 1..=max_iter {
                scratch.post_next[..n].copy_from_slice(ch_llr);
                for l in 0..n {
                    let base = l * q;
                    for j in 0..q {
                        let c = wrap_add(l, d[j] as usize, n);
                        v2c[j] = scratch.post[c] - scratch.c2v[base + j];
                    }
                    match rule {
                        Rule::Sp => sp_check_node(&v2c[..q], &mut raw[..q]),
                        Rule::Nms(scale) => nms_check_node(&v2c[..q], scale, &mut raw[..q]),
                        Rule::Oms(offset) => oms_check_node(&v2c[..q], offset, &mut raw[..q]),
                    }
                    if damp == 1.0 {
                        for j in 0..q {
                            let msg = raw[j];
                            scratch.c2v[base + j] = msg;
                            let c = wrap_add(l, d[j] as usize, n);
                            scratch.post_next[c] += msg;
                        }
                    } else {
                        for j in 0..q {
                            let old = scratch.c2v[base + j];
                            let msg = damp * raw[j] + one_minus_damp * old;
                            scratch.c2v[base + j] = msg;
                            let c = wrap_add(l, d[j] as usize, n);
                            scratch.post_next[c] += msg;
                        }
                    }
                }
                std::mem::swap(&mut scratch.post, &mut scratch.post_next);
                pack_hard(&scratch.post[..n], &mut out_words[..w]);
                if eg.is_codeword_packed(&out_words[..w]).unwrap() {
                    return DecodeOut {
                        converged: true,
                        iters: iter,
                    };
                }
            }

            DecodeOut {
                converged: false,
                iters: max_iter,
            }
        }
    }
}

fn self_test() {
    // 1. Verify phi check-node against brute-force enumeration over 2^7 = 128 even-parity patterns.
    let v2c_f64 = [1.3f64, -0.7, 2.1, -0.25, 0.9, -1.8, 0.4, 3.2];
    let v2c_f32: Vec<f32> = v2c_f64.iter().map(|&x| x as f32).collect();
    let mut raw = vec![0.0f32; 8];
    sp_check_node(&v2c_f32, &mut raw);

    // P(c_j = b) = exp(b * L_j) / (1 + exp(L_j)); ratio only cares about proportional exp(sum b_k L_k).
    let mut max_err = 0.0f64;
    for target in 0..8 {
        let mut p1 = 0.0f64;
        let mut p0 = 0.0f64;
        for mask in 0u8..128 {
            // Map 7-bit mask to 8 bits with even parity and target bit separated.
            let mut bits = [0u8; 8];
            let mut idx = 0usize;
            let mut parity_others = 0u8;
            for j in 0..8 {
                if j != target {
                    let b = (mask >> idx) & 1;
                    bits[j] = b;
                    parity_others ^= b;
                    idx += 1;
                }
            }
            // If line is even, target bit must equal parity_others.
            let mut log_prob_others = 0.0f64;
            for j in 0..8 {
                if j != target && bits[j] == 1 {
                    log_prob_others += v2c_f32[j] as f64;
                }
            }
            let prob_others = log_prob_others.exp();
            if parity_others == 1 {
                p1 += prob_others;
            } else {
                p0 += prob_others;
            }
        }
        let exact_llr = (p1 / p0).ln();
        let err = (exact_llr - raw[target] as f64).abs();
        if err > max_err {
            max_err = err;
        }
    }
    assert!(
        max_err < 1e-5,
        "SP check-node self-test failed: max_err={max_err}"
    );
    // Also verify phi(x) in f64 directly to < 1e-10 against f64 exact check-node:
    let mut sum_phi = 0.0f64;
    let mut phis = [0.0f64; 8];
    let mut par = 0u8;
    for j in 0..8 {
        phis[j] = phi(v2c_f64[j].abs());
        sum_phi += phis[j];
        par ^= (v2c_f64[j] > 0.0) as u8;
    }
    let mut max_err_f64 = 0.0f64;
    for target in 0..8 {
        let mut p1 = 0.0f64;
        let mut p0 = 0.0f64;
        for mask in 0u8..128 {
            let mut idx = 0usize;
            let mut parity_others = 0u8;
            let mut log_p = 0.0f64;
            for j in 0..8 {
                if j != target {
                    let b = (mask >> idx) & 1;
                    parity_others ^= b;
                    if b == 1 {
                        log_p += v2c_f64[j];
                    }
                    idx += 1;
                }
            }
            if parity_others == 1 {
                p1 += log_p.exp();
            } else {
                p0 += log_p.exp();
            }
        }
        let exact = (p1 / p0).ln();
        let got_mag = phi(sum_phi - phis[target]);
        let got = if (par ^ ((v2c_f64[target] > 0.0) as u8)) == 1 {
            got_mag
        } else {
            -got_mag
        };
        max_err_f64 = max_err_f64.max((exact - got).abs());
    }
    assert!(
        max_err_f64 < 1e-10,
        "f64 phi self-test failed: max_err_f64={max_err_f64}"
    );

    // 2. Encode & decode checks across s = 4, 5, 6, plus App1 == SP-flood(1, 1.0) check.
    let mut rng = Rng(0xDEADBEEF_CAFEBABE);
    for s in 4..=6 {
        let eg = EgCyclic::new(s).unwrap();
        let n = eg.codeword_len();
        let w = eg.words_len();
        let mw = eg.message_words_len();
        let q = eg.votes_per_bit();

        let mut msg_w = [0u64; MAX_WORDS];
        for slot in &mut msg_w[..mw] {
            *slot = rng.next();
        }
        let top_k = eg.message_len() & 63;
        if top_k != 0 {
            msg_w[mw - 1] &= (1u64 << top_k) - 1;
        }
        let mut cw_w = [0u64; MAX_WORDS];
        eg.encode_packed(&msg_w[..mw], &mut cw_w[..w]).unwrap();
        assert!(eg.is_codeword_packed(&cw_w[..w]).unwrap());

        let mut clean_llr = vec![0.0f32; n];
        for c in 0..n {
            let bit = ((cw_w[c >> 6] >> (c & 63)) & 1) != 0;
            clean_llr[c] = if bit { 4.0 } else { -4.0 };
        }
        let mut noisy_llr = clean_llr.clone();
        for c in [0usize, 13, 77] {
            noisy_llr[c] = -0.5 * noisy_llr[c].signum();
        }

        let mut scratch = Scratch::new(n, q);
        let mut out = [0u64; MAX_WORDS];
        for &kind in &[
            DecoderKind::Hard,
            DecoderKind::App1,
            DecoderKind::App1Peel,
            DecoderKind::Flood {
                rule: Rule::Sp,
                max_iter: 20,
                damp: 0.75,
            },
            DecoderKind::Flood {
                rule: Rule::Nms(0.5),
                max_iter: 20,
                damp: 1.0,
            },
            DecoderKind::Flood {
                rule: Rule::Oms(0.25),
                max_iter: 20,
                damp: 1.0,
            },
        ] {
            let d0 = decode_with(&eg, kind, &clean_llr, &mut scratch, &mut out);
            assert!(d0.converged && d0.iters == 0 && out[..w] == cw_w[..w]);

            let d1 = decode_with(&eg, kind, &noisy_llr, &mut scratch, &mut out);
            assert!(d1.converged && out[..w] == cw_w[..w]);
        }

        // 3. App1 == SP-flood(max_iter=1, damp=1.0) bit-for-bit on noisy LLRs.
        let mut mild_noise = vec![0.0f32; n];
        for c in 0..n {
            let bit = ((cw_w[c >> 6] >> (c & 63)) & 1) != 0;
            let sig = if bit { 1.0 } else { -1.0 };
            mild_noise[c] = (6.0 * (sig + 0.6 * rng.gaussian())) as f32;
        }
        let mut out_app = [0u64; MAX_WORDS];
        let mut out_sp1 = [0u64; MAX_WORDS];
        let da = decode_with(&eg, DecoderKind::App1, &mild_noise, &mut scratch, &mut out_app);
        let post_app = scratch.post.clone();
        let ds = decode_with(
            &eg,
            DecoderKind::Flood {
                rule: Rule::Sp,
                max_iter: 1,
                damp: 1.0,
            },
            &mild_noise,
            &mut scratch,
            &mut out_sp1,
        );
        assert_eq!(da.converged, ds.converged);
        assert_eq!(da.iters, ds.iters);
        assert_eq!(out_app[..w], out_sp1[..w]);
        for i in 0..n {
            assert_eq!(post_app[i].to_bits(), scratch.post[i].to_bits());
        }
    }
    eprintln!(
        "SELF-TEST PASS: f32_err={:.3e}, f64_err={:.3e}, App1==SP-flood(1) bit-exact",
        max_err, max_err_f64
    );
}

fn gen_block(
    eg: &EgCyclic,
    sigma: f64,
    llr_scale_mult: f64,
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

    let scale = (2.0 / (sigma * sigma)) * llr_scale_mult;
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

fn run_eval_point(
    eg: &EgCyclic,
    db: f64,
    llr_scale_mult: f64,
    max_blocks: usize,
    stop_errs: usize,
    decoders: &[DecoderConfig],
) {
    let n = eg.codeword_len();
    let k = eg.message_len();
    let q = eg.votes_per_bit();
    let w = eg.words_len();
    let sigma = sigma_for_ebn0(db, n, k);

    struct Tally {
        blocks: usize,
        errors: usize,
        undetected: usize,
        iters_sum: usize,
        us_sum: f64,
        done: bool,
    }
    let mut tallies: Vec<Tally> = decoders
        .iter()
        .map(|_| Tally {
            blocks: 0,
            errors: 0,
            undetected: 0,
            iters_sum: 0,
            us_sum: 0.0,
            done: false,
        })
        .collect();

    let mut scratches: Vec<Scratch> = decoders.iter().map(|_| Scratch::new(n, q)).collect();
    let mut rng = Rng(seed_for(0x50F7_E600, n, db));
    let mut cw_w = [0u64; MAX_WORDS];
    let mut ch_llr = vec![0.0f32; n];
    let mut out_w = [0u64; MAX_WORDS];

    for _blk in 0..max_blocks {
        gen_block(eg, sigma, llr_scale_mult, false, &mut rng, &mut cw_w, &mut ch_llr);
        let mut all_done = true;
        for (i, cfg) in decoders.iter().enumerate() {
            let t = &mut tallies[i];
            if t.done {
                continue;
            }
            all_done = false;
            let t0 = Instant::now();
            let res = decode_with(eg, cfg.kind, &ch_llr, &mut scratches[i], &mut out_w);
            t.us_sum += t0.elapsed().as_secs_f64() * 1e6;
            t.blocks += 1;
            t.iters_sum += res.iters;
            let wrong = !res.converged || out_w[..w] != cw_w[..w];
            if wrong {
                t.errors += 1;
                if res.converged {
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

    for (cfg, t) in decoders.iter().zip(&tallies) {
        let wer = t.errors as f64 / t.blocks as f64;
        let avg_it = t.iters_sum as f64 / t.blocks as f64;
        let mean_us = t.us_sum / t.blocks as f64;
        println!(
            "({n},{k}),{:.3},{:.2},{},{},{},{},{:.4e},{:.2},{:.2}",
            db,
            llr_scale_mult,
            cfg.name,
            t.blocks,
            t.errors,
            t.undetected,
            wer,
            avg_it,
            mean_us
        );
    }
}

struct TimingStats {
    mean: f64,
    p99: f64,
    p999: f64,
    max: f64,
}

fn summarize(mut us: Vec<f64>) -> TimingStats {
    us.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |q: f64| us[((us.len() as f64 - 1.0) * q).round() as usize];
    TimingStats {
        mean: us.iter().sum::<f64>() / us.len() as f64,
        p99: at(0.99),
        p999: at(0.999),
        max: at(1.0),
    }
}

fn run_realtime_case(
    eg: &EgCyclic,
    db: f64,
    cfg: &DecoderConfig,
    sig_blocks: usize,
    noise_blocks: usize,
    repeats: usize,
) {
    let n = eg.codeword_len();
    let k = eg.message_len();
    let q = eg.votes_per_bit();
    let w = eg.words_len();
    let sigma = sigma_for_ebn0(db, n, k);

    let mut scratch = Scratch::new(n, q);
    let mut cw_w = [0u64; MAX_WORDS];
    let mut ch_llr = vec![0.0f32; n];
    let mut out_w = [0u64; MAX_WORDS];

    let mut best_sig: Option<TimingStats> = None;
    let mut best_noise: Option<TimingStats> = None;
    let mut sig_errs = 0usize;
    let mut sig_undetected = 0usize;
    let mut noise_accepted = 0usize;

    for rep in 0..repeats {
        let mut rng = Rng(seed_for(0x9E37_79B9, n, db));
        // Warm up
        for _ in 0..20 {
            gen_block(eg, sigma, 1.0, false, &mut rng, &mut cw_w, &mut ch_llr);
            let _ = decode_with(eg, cfg.kind, &ch_llr, &mut scratch, &mut out_w);
        }

        let mut sig_us = Vec::with_capacity(sig_blocks);
        for _ in 0..sig_blocks {
            gen_block(eg, sigma, 1.0, false, &mut rng, &mut cw_w, &mut ch_llr);
            let t0 = Instant::now();
            let res = decode_with(eg, cfg.kind, &ch_llr, &mut scratch, &mut out_w);
            sig_us.push(t0.elapsed().as_secs_f64() * 1e6);
            if rep == 0 {
                let wrong = !res.converged || out_w[..w] != cw_w[..w];
                if wrong {
                    sig_errs += 1;
                    if res.converged {
                        sig_undetected += 1;
                    }
                }
            }
        }
        let s_st = summarize(sig_us);
        best_sig = Some(match best_sig {
            None => s_st,
            Some(prev) => TimingStats {
                mean: prev.mean.min(s_st.mean),
                p99: prev.p99.min(s_st.p99),
                p999: prev.p999.min(s_st.p999),
                max: prev.max.min(s_st.max),
            },
        });

        let mut noise_us = Vec::with_capacity(noise_blocks);
        for _ in 0..noise_blocks {
            gen_block(eg, sigma, 1.0, true, &mut rng, &mut cw_w, &mut ch_llr);
            let t0 = Instant::now();
            let res = decode_with(eg, cfg.kind, &ch_llr, &mut scratch, &mut out_w);
            noise_us.push(t0.elapsed().as_secs_f64() * 1e6);
            if rep == 0 && res.converged {
                noise_accepted += 1;
            }
        }
        let n_st = summarize(noise_us);
        best_noise = Some(match best_noise {
            None => n_st,
            Some(prev) => TimingStats {
                mean: prev.mean.min(n_st.mean),
                p99: prev.p99.min(n_st.p99),
                p999: prev.p999.min(n_st.p999),
                max: prev.max.min(n_st.max),
            },
        });
    }

    let ss = best_sig.unwrap();
    let ns = best_noise.unwrap();
    let scratch_bytes = scratch.c2v.len() * 4 + scratch.post.len() * 4 + scratch.post_next.len() * 4;
    println!(
        "({n},{k}),{:.3},{},{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{}",
        db,
        cfg.name,
        sig_blocks,
        sig_errs,
        sig_undetected,
        noise_blocks,
        noise_accepted,
        ss.mean,
        ss.p99,
        ss.p999,
        ss.max,
        ns.mean,
        ns.p99,
        ns.p999,
        ns.max,
        scratch_bytes
    );
}

fn build_screen_decoders() -> Vec<DecoderConfig> {
    let mut v = vec![
        DecoderConfig {
            name: "Hard".into(),
            kind: DecoderKind::Hard,
        },
        DecoderConfig {
            name: "App1".into(),
            kind: DecoderKind::App1,
        },
        DecoderConfig {
            name: "App1+peel".into(),
            kind: DecoderKind::App1Peel,
        },
    ];
    for &damp in &[1.0f32, 0.75, 0.5] {
        v.push(DecoderConfig {
            name: format!("SP(20,d={damp})"),
            kind: DecoderKind::Flood {
                rule: Rule::Sp,
                max_iter: 20,
                damp,
            },
        });
    }
    for &alpha in &[0.375f32, 0.5, 0.625, 0.75] {
        for &damp in &[1.0f32, 0.5] {
            v.push(DecoderConfig {
                name: format!("NMS(20,a={alpha},d={damp})"),
                kind: DecoderKind::Flood {
                    rule: Rule::Nms(alpha),
                    max_iter: 20,
                    damp,
                },
            });
        }
    }
    for &beta in &[0.25f32, 0.5] {
        for &damp in &[1.0f32, 0.5] {
            v.push(DecoderConfig {
                name: format!("OMS(20,b={beta},d={damp})"),
                kind: DecoderKind::Flood {
                    rule: Rule::Oms(beta),
                    max_iter: 20,
                    damp,
                },
            });
        }
    }
    v
}

fn env_f32(key: &str, default: f32) -> f32 {
    std::env::var(key)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn env_f64_opt(key: &str) -> Option<f64> {
    std::env::var(key).ok().and_then(|s| s.parse().ok())
}

fn build_curve_decoders() -> Vec<DecoderConfig> {
    let sp_damp = env_f32("SP_DAMP", 0.75);
    let nms_alpha = env_f32("NMS_ALPHA", 0.375);
    let nms_damp = env_f32("NMS_DAMP", 0.5);
    let oms_beta = env_f32("OMS_BETA", 0.5);
    let oms_damp = env_f32("OMS_DAMP", 0.5);
    vec![
        DecoderConfig {
            name: "Hard".into(),
            kind: DecoderKind::Hard,
        },
        DecoderConfig {
            name: "App1".into(),
            kind: DecoderKind::App1,
        },
        DecoderConfig {
            name: "App1+peel".into(),
            kind: DecoderKind::App1Peel,
        },
        DecoderConfig {
            name: format!("SP(20,d={sp_damp})"),
            kind: DecoderKind::Flood {
                rule: Rule::Sp,
                max_iter: 20,
                damp: sp_damp,
            },
        },
        DecoderConfig {
            name: format!("SP(50,d={sp_damp})"),
            kind: DecoderKind::Flood {
                rule: Rule::Sp,
                max_iter: 50,
                damp: sp_damp,
            },
        },
        DecoderConfig {
            name: format!("NMS(20,a={nms_alpha},d={nms_damp})"),
            kind: DecoderKind::Flood {
                rule: Rule::Nms(nms_alpha),
                max_iter: 20,
                damp: nms_damp,
            },
        },
        DecoderConfig {
            name: format!("NMS(50,a={nms_alpha},d={nms_damp})"),
            kind: DecoderKind::Flood {
                rule: Rule::Nms(nms_alpha),
                max_iter: 50,
                damp: nms_damp,
            },
        },
        DecoderConfig {
            name: format!("OMS(20,b={oms_beta},d={oms_damp})"),
            kind: DecoderKind::Flood {
                rule: Rule::Oms(oms_beta),
                max_iter: 20,
                damp: oms_damp,
            },
        },
    ]
}

fn main() {
    self_test();
    let mode = std::env::var("MODE").unwrap_or_else(|_| "screen".to_string());

    match mode.as_str() {
        "screen" => {
            println!("code,ebn0,scale,decoder,blocks,errors,undetected,wer,avg_iter,mean_us");
            let decs = build_screen_decoders();
            let eg4 = EgCyclic::new(4).unwrap();
            for &db in &[3.0, 3.5, 4.0] {
                run_eval_point(&eg4, db, 1.0, 20_000, 100, &decs);
            }
            let eg5 = EgCyclic::new(5).unwrap();
            for &db in &[2.5, 3.0, 3.5] {
                run_eval_point(&eg5, db, 1.0, 5_000, 100, &decs);
            }
        }
        "curve" => {
            println!("code,ebn0,scale,decoder,blocks,errors,undetected,wer,avg_iter,mean_us");
            let decs = build_curve_decoders();
            let sp_damp = env_f32("SP_DAMP", 0.75);
            let nms_alpha = env_f32("NMS_ALPHA", 0.375);
            let nms_damp = env_f32("NMS_DAMP", 0.5);

            let eg4 = EgCyclic::new(4).unwrap();
            for &(db, max_b) in &[
                (2.5, 80_000usize),
                (3.0, 80_000),
                (3.25, 80_000),
                (3.5, 80_000),
                (4.0, 50_000),
                (4.5, 20_000),
            ] {
                run_eval_point(&eg4, db, 1.0, max_b, 100, &decs);
            }

            let eg5 = EgCyclic::new(5).unwrap();
            for &(db, max_b) in &[
                (2.0, 15_000usize),
                (2.5, 15_000),
                (3.0, 15_000),
                (3.25, 15_000),
                (3.5, 15_000),
                (4.0, 5_000),
            ] {
                run_eval_point(&eg5, db, 1.0, max_b, 100, &decs);
            }

            let eg6 = EgCyclic::new(6).unwrap();
            let decs6 = vec![
                DecoderConfig {
                    name: "Hard".into(),
                    kind: DecoderKind::Hard,
                },
                DecoderConfig {
                    name: "App1+peel".into(),
                    kind: DecoderKind::App1Peel,
                },
                DecoderConfig {
                    name: format!("SP(20,d={sp_damp})"),
                    kind: DecoderKind::Flood {
                        rule: Rule::Sp,
                        max_iter: 20,
                        damp: sp_damp,
                    },
                },
                DecoderConfig {
                    name: format!("NMS(20,a={nms_alpha},d={nms_damp})"),
                    kind: DecoderKind::Flood {
                        rule: Rule::Nms(nms_alpha),
                        max_iter: 20,
                        damp: nms_damp,
                    },
                },
            ];
            for &db in &[2.75, 3.0, 3.25, 3.5] {
                run_eval_point(&eg6, db, 1.0, 300, 100, &decs6);
            }
        }
        "realtime" => {
            let sp_damp = env_f32("SP_DAMP", 0.75);
            let nms_alpha = env_f32("NMS_ALPHA", 0.375);
            let nms_damp = env_f32("NMS_DAMP", 0.5);
            let db4 = env_f64_opt("DB4").unwrap_or(3.6);
            let db5 = env_f64_opt("DB5").unwrap_or(3.5);
            let db6 = env_f64_opt("DB6").unwrap_or(3.25);

            println!("code,ebn0,decoder,sig_blocks,sig_errs,sig_undetected,noise_blocks,noise_accepted,sig_mean_us,sig_p99_us,sig_p999_us,sig_max_us,noise_mean_us,noise_p99_us,noise_p999_us,noise_max_us,scratch_bytes");
            let cases: Vec<(u32, f64, usize, usize)> =
                vec![(4, db4, 2_000, 1_000), (5, db5, 1_000, 500), (6, db6, 200, 100)];
            for (s, db, sb, nb) in cases {
                let eg = EgCyclic::new(s).unwrap();
                let cfgs = [
                    DecoderConfig {
                        name: "Hard".into(),
                        kind: DecoderKind::Hard,
                    },
                    DecoderConfig {
                        name: "App1+peel".into(),
                        kind: DecoderKind::App1Peel,
                    },
                    DecoderConfig {
                        name: format!("SP(20,d={sp_damp})"),
                        kind: DecoderKind::Flood {
                            rule: Rule::Sp,
                            max_iter: 20,
                            damp: sp_damp,
                        },
                    },
                    DecoderConfig {
                        name: format!("NMS(20,a={nms_alpha},d={nms_damp})"),
                        kind: DecoderKind::Flood {
                            rule: Rule::Nms(nms_alpha),
                            max_iter: 20,
                            damp: nms_damp,
                        },
                    },
                ];
                for cfg in &cfgs {
                    run_realtime_case(&eg, db, cfg, sb, nb, 3);
                }
            }

            println!("\n# LLR scale mismatch (+/-6 dB) at s=4,5:");
            println!("code,ebn0,scale,decoder,blocks,errors,undetected,wer,avg_iter,mean_us");
            let eg4 = EgCyclic::new(4).unwrap();
            let eg5 = EgCyclic::new(5).unwrap();
            let mm_decs = [
                DecoderConfig {
                    name: format!("SP(20,d={sp_damp})"),
                    kind: DecoderKind::Flood {
                        rule: Rule::Sp,
                        max_iter: 20,
                        damp: sp_damp,
                    },
                },
                DecoderConfig {
                    name: format!("NMS(20,a={nms_alpha},d={nms_damp})"),
                    kind: DecoderKind::Flood {
                        rule: Rule::Nms(nms_alpha),
                        max_iter: 20,
                        damp: nms_damp,
                    },
                },
            ];
            for &(delta_db, mult) in &[(-6.0f64, 10f64.powf(0.6)), (0.0, 1.0), (6.0, 10f64.powf(-0.6))] {
                let _ = delta_db;
                run_eval_point(&eg4, 3.5, mult, 5_000, 100, &mm_decs);
                run_eval_point(&eg5, 3.0, mult, 2_000, 100, &mm_decs);
            }
        }
        other => panic!("unknown MODE={other}"),
    }
}
