//! Half-iteration statistics of `HypercubeGldpc` at each code's WER `10⁻⁴` operating point.
//!
//! ```sh
//! cargo run --release --example gldpc_iters -- [words] > docs/wer/gldpc_iters.csv
//! ```
//!
//! Decodes `words` random codewords per standard `(n, rate)` configuration (default 100,000)
//! with `max_iters = 50` over BPSK/AWGN on up to 8 threads and aggregates the exact
//! `half_iters` distribution (`0..=100`, where `mean_iters = mean_half_iters / 2.0`).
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

fn seed(n: usize, k: usize, db: f64, thread: usize) -> u64 {
    let mut z = 0x17E2_0000_0000_0000
        ^ ((n as u64) << 36)
        ^ ((k as u64) << 20)
        ^ (((db * 1000.0) as u64) << 8)
        ^ thread as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

fn quantile(hist: &[u64; 101], total: u64, q: f64) -> usize {
    let target = ((total as f64 - 1.0) * q).round() as u64;
    let mut cum = 0u64;
    for (h, &c) in hist.iter().enumerate() {
        cum += c;
        if cum > target {
            return h;
        }
    }
    100
}

fn main() {
    let words_per_code: u64 = std::env::args()
        .nth(1)
        .map_or(100_000, |s| s.parse().unwrap());
    let threads = std::thread::available_parallelism()
        .map_or(1, |p| p.get())
        .min(8);
    let cases: &[(usize, GldpcRate, &str, f64)] = &[
        (256, GldpcRate::Rate3_8, "3/8", 3.49),
        (512, GldpcRate::Rate3_8, "3/8", 2.79),
        (512, GldpcRate::Rate1_2, "1/2", 2.95),
        (1024, GldpcRate::Rate3_8, "3/8", 2.28),
        (1024, GldpcRate::Rate1_2, "1/2", 2.45),
        (2048, GldpcRate::Rate3_8, "3/8", 1.91),
        (2048, GldpcRate::Rate1_2, "1/2", 2.08),
    ];

    println!("n,k,rate,ebn0,words,errors,undetected,zero_iter_pct,mean_half_iters,mean_iters,p50_half_iters,p90_half_iters,p99_half_iters,p999_half_iters,max_half_iters");

    for &(n, rate, rate_label, db) in cases {
        let code = HypercubeGldpc::new(n, rate).unwrap();
        let k = code.message_len();
        let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt();
        let scale = 2.0 / (sigma * sigma);

        let done = AtomicU64::new(0);
        let errors = AtomicU64::new(0);
        let undetected = AtomicU64::new(0);
        let hist: Vec<AtomicU64> = (0..=100).map(|_| AtomicU64::new(0)).collect();

        std::thread::scope(|s| {
            for t in 0..threads {
                let (code, done, errors, undetected, hist) =
                    (&code, &done, &errors, &undetected, &hist);
                s.spawn(move || {
                    let mut rng = Rng(seed(n, k, db, t));
                    let mut scratch = code.scratch();
                    let mut llrs = vec![0f32; n];
                    let mut msg = vec![false; k];
                    let mut local_hist = [0u64; 101];
                    while done.fetch_add(1, Relaxed) < words_per_code {
                        for m in &mut msg {
                            *m = rng.next() & 1 == 1;
                        }
                        let cw = code.encode(&msg).unwrap();
                        for (dst, &b) in llrs.iter_mut().zip(&cw) {
                            let s = if b { 1.0 } else { -1.0 };
                            *dst = (scale * (s + sigma * rng.gaussian())) as f32;
                        }
                        let (h, converged) = code.decode_into_scratch(&llrs, 50, &mut scratch).unwrap();
                        local_hist[h.min(100)] += 1;
                        if (0..n).any(|i| scratch.bit(i) != cw[i]) {
                            errors.fetch_add(1, Relaxed);
                            if converged {
                                undetected.fetch_add(1, Relaxed);
                            }
                        }
                    }
                    for (slot, &c) in hist.iter().zip(&local_hist) {
                        if c > 0 {
                            slot.fetch_add(c, Relaxed);
                        }
                    }
                });
            }
        });

        let mut counts = [0u64; 101];
        let mut sum_h = 0u64;
        let mut max_h = 0usize;
        for (h, atom) in hist.iter().enumerate() {
            let c = atom.load(Relaxed);
            counts[h] = c;
            sum_h += (h as u64) * c;
            if c > 0 {
                max_h = h;
            }
        }
        let e = errors.load(Relaxed);
        let u = undetected.load(Relaxed);
        let z_pct = 100.0 * counts[0] as f64 / words_per_code as f64;
        let mean_h = sum_h as f64 / words_per_code as f64;
        println!(
            "{n},{k},{rate_label},{db},{words_per_code},{e},{u},{z_pct:.2},{mean_h:.3},{:.3},{},{},{},{},{max_h}",
            mean_h / 2.0,
            quantile(&counts, words_per_code, 0.50),
            quantile(&counts, words_per_code, 0.90),
            quantile(&counts, words_per_code, 0.99),
            quantile(&counts, words_per_code, 0.999),
        );
    }
}
