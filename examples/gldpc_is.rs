//! Undetected-error rate of `HypercubeGldpc` by importance sampling toward known low-weight
//! codewords.
//!
//! ```sh
//! cargo run --release --example gldpc_distance -- search 3/8 256 34 target/cw256.txt
//! cargo run --release --example gldpc_is -- 256 3/8 target/cw256.txt 3.49,4.5 20000 > is.csv
//! ```
//!
//! An undetected error is the decoder converging to a codeword other than the one sent. Plain
//! Monte Carlo cannot see it at these rates, so for each listed codeword `c` (a support per line,
//! as written by `gldpc_distance search ... <file>`) the noise on the support of `c` is shifted
//! to the midpoint between the sent word `x` and `x ^ c`, where the pairwise ML decision is a
//! coin flip (or a fraction `shift` of the way there). Each sample is weighted by the likelihood
//! ratio of the true to the shifted noise, `exp(sum over supp(c) of (2 t e_i s_i + t^2) /
//! (2 sigma^2))` with `t` the shift, `e_i` the noise and `s_i = ±1` the sent symbol, so the weighted count of "decoder converged to `x ^ c`" is an unbiased
//! estimate of `P(decoder outputs x ^ c)`. These events are disjoint across `c`, so their sum is
//! the undetected rate restricted to the listed codewords.
//!
//! The same samples also estimate the pairwise ML event (`x ^ c` correlates better with the
//! received word than `x`), whose exact value is `Q(sqrt(w) / sigma)`; the match checks the
//! sampler.
//!
//! Output, one row per (Eb/N0, weight): `ebn0,weight,codewords,samples,p_decoder,rel_err,
//! p_pairwise_is,p_pairwise_exact,hit_frac,fail_frac,correct_frac`, then a `total` row per Eb/N0.
//! `hit_frac` is the share of shifted samples that converged to `x ^ c`, `fail_frac` the share
//! that did not converge, `correct_frac` the share decoded to `x`.
use ecc_hypercube::{GldpcRate, HypercubeGldpc};
use std::collections::BTreeMap;
use std::sync::Mutex;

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

fn seed(cw: usize, db: f64, thread: usize) -> u64 {
    let mut z = 0x15A0_0000_0000_0000 ^ ((cw as u64) << 24) ^ ((db * 1000.0) as u64) << 8
        ^ thread as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

/// Upper-tail standard normal probability, via erfc (Numerical Recipes erfcc, rel. err < 1.2e-7).
fn q_func(x: f64) -> f64 {
    let z = x / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.5 * z);
    let r = t * (-z * z - 1.265_512_23
        + t * (1.000_023_68
            + t * (0.374_091_96
                + t * (0.096_784_18
                    + t * (-0.186_288_06
                        + t * (0.278_868_07
                            + t * (-1.135_203_98
                                + t * (1.488_515_87 + t * (-0.822_152_23 + t * 0.170_872_77)))))))))
        .exp();
    0.5 * r
}

#[derive(Default, Clone, Copy)]
struct Acc {
    samples: u64,
    hits: u64,
    fails: u64,
    correct: u64,
    other_cw: u64,
    sum_w: f64,
    sum_w2: f64,
    pair_w: f64,
}

impl Acc {
    fn add(&mut self, o: &Acc) {
        self.samples += o.samples;
        self.hits += o.hits;
        self.fails += o.fails;
        self.correct += o.correct;
        self.other_cw += o.other_cw;
        self.sum_w += o.sum_w;
        self.sum_w2 += o.sum_w2;
        self.pair_w += o.pair_w;
    }

    /// Estimate and its variance.
    fn estimate(&self) -> (f64, f64) {
        let m = self.samples as f64;
        let p = self.sum_w / m;
        (p, (self.sum_w2 / m - p * p).max(0.0) / m)
    }
}

fn main() {
    let usage =
        "usage: gldpc_is <n> <3/8|1/2> <codeword_file> <dbs> <samples_per_codeword> [shift]";
    let args: Vec<String> = std::env::args().skip(1).collect();
    assert!(args.len() >= 5, "{usage}");
    let n: usize = args[0].parse().unwrap();
    let rate = match args[1].as_str() {
        "3/8" => GldpcRate::Rate3_8,
        "1/2" => GldpcRate::Rate1_2,
        other => panic!("unknown rate {other}; {usage}"),
    };
    let dbs: Vec<f64> = args[3].split(',').map(|s| s.parse().unwrap()).collect();
    let samples: u64 = args[4].parse().unwrap();
    // Fraction of the way to the midpoint that the support noise is shifted (1 = midpoint).
    let theta: f64 = args.get(5).map_or(1.0, |s| s.parse().unwrap());
    let code = HypercubeGldpc::new(n, rate).unwrap();
    let k = code.message_len();
    let codewords: Vec<Vec<usize>> = std::fs::read_to_string(&args[2])
        .expect("cannot read codeword file")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    for c in &codewords {
        let mut bits = vec![false; n];
        for &i in c {
            bits[i] = true;
        }
        assert!(code.is_valid_codeword(&bits), "listed word is not a codeword");
    }
    let threads = std::thread::available_parallelism()
        .map_or(1, |p| p.get())
        .min(8);
    println!(
        "ebn0,weight,codewords,samples,p_decoder,rel_err,p_pairwise_is,p_pairwise_exact,\
         hit_frac,fail_frac,correct_frac"
    );
    for &db in &dbs {
        let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt();
        let scale = 2.0 / (sigma * sigma);
        // Per weight: accumulated counts, summed estimate and summed variance over codewords.
        let mut by_w: BTreeMap<usize, (usize, Acc, f64, f64, f64)> = BTreeMap::new();
        for (ci, c) in codewords.iter().enumerate() {
            let per = samples.div_ceil(threads as u64);
            let total = Mutex::new(Acc::default());
            std::thread::scope(|s| {
                for t in 0..threads {
                    let (code, total) = (&code, &total);
                    s.spawn(move || {
                        let mut rng = Rng(seed(ci, db, t));
                        let mut scratch = code.scratch();
                        let mut on_c = vec![false; n];
                        for &i in c {
                            on_c[i] = true;
                        }
                        let mut y = vec![0f32; n];
                        let mut acc = Acc::default();
                        for _ in 0..per {
                            let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
                            let x = code.encode(&msg).unwrap();
                            let mut log_w = 0.0;
                            let mut corr = 0.0; // > 0: x ^ c fits better than x
                            for i in 0..n {
                                let s_i = if x[i] { 1.0 } else { -1.0 };
                                let mut e = sigma * rng.gaussian();
                                if on_c[i] {
                                    e -= theta * s_i; // shifted toward the midpoint
                                    log_w += (2.0 * theta * e * s_i + theta * theta)
                                        / (2.0 * sigma * sigma);
                                    corr -= s_i * (s_i + e);
                                }
                                y[i] = (scale * (s_i + e)) as f32;
                            }
                            let w = log_w.exp();
                            acc.samples += 1;
                            if corr > 0.0 {
                                acc.pair_w += w;
                            }
                            let (_, converged) =
                                code.decode_into_scratch(&y, 50, &mut scratch).unwrap();
                            let is_x = (0..n).all(|i| scratch.bit(i) == x[i]);
                            if is_x {
                                acc.correct += 1;
                            } else if !converged {
                                acc.fails += 1;
                            } else if (0..n).all(|i| scratch.bit(i) == (x[i] ^ on_c[i])) {
                                acc.hits += 1;
                                acc.sum_w += w;
                                acc.sum_w2 += w * w;
                            } else {
                                acc.other_cw += 1;
                            }
                        }
                        total.lock().unwrap().add(&acc);
                    });
                }
            });
            let acc = total.into_inner().unwrap();
            let (p, var) = acc.estimate();
            let e = by_w.entry(c.len()).or_insert((0, Acc::default(), 0.0, 0.0, 0.0));
            e.0 += 1;
            e.1.add(&acc);
            e.2 += p;
            e.3 += var;
            e.4 += acc.pair_w / acc.samples as f64;
        }
        let (mut tp, mut tv, mut tpair, mut texact) = (0.0, 0.0, 0.0, 0.0);
        let mut tsamples = 0u64;
        for (&w, (count, acc, p, var, pair)) in &by_w {
            if acc.other_cw > 0 {
                eprintln!(
                    "note: db={db} w={w}: {} samples converged to another unlisted codeword",
                    acc.other_cw
                );
            }
            let m = acc.samples as f64;
            let exact = *count as f64 * q_func((w as f64).sqrt() / sigma);
            println!(
                "{db},{w},{count},{},{p:.3e},{:.3},{pair:.3e},{exact:.3e},{:.4},{:.4},{:.4}",
                acc.samples,
                if *p > 0.0 { var.sqrt() / p } else { f64::NAN },
                acc.hits as f64 / m,
                acc.fails as f64 / m,
                acc.correct as f64 / m,
            );
            tsamples += acc.samples;
            tp += p;
            tv += var;
            tpair += pair;
            texact += exact;
        }
        println!(
            "{db},total,{},{tsamples},{tp:.3e},{:.3},{tpair:.3e},{texact:.3e},,,",
            codewords.len(),
            if tp > 0.0 { tv.sqrt() / tp } else { f64::NAN },
        );
    }
}
