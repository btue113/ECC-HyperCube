//! Error floor of `HypercubeGldpc`: word error rate at high Eb/N0 over many words, and what the
//! failures look like.
//!
//! ```sh
//! cargo run --release --example gldpc_floor -- <n> <dbs> [max_words] [max_errs] > floor.csv
//! ```
//!
//! For each Eb/N0 (comma-separated, rate 1/2, BPSK/AWGN) it decodes random words on every core
//! (at most 8) until `max_errs` word errors or `max_words` words. A failure that ends without
//! converging is *detected*; its number of wrong bits is recorded, because small stable sets of
//! wrong bits are the trapping sets that make an LDPC-family curve flatten. A wrong word that
//! converges is *undetected*: the decoder found another codeword, and the weight of the difference
//! is a codeword weight, an upper bound on the minimum distance.
//!
//! Output, one CSV row per Eb/N0: `n,k,ebn0,words,errors,undetected,wer,residual_weights,
//! undetected_weights`, the last two as `weight:count` lists.
use ecc_hypercube::{GldpcRate, HypercubeGldpc};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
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

/// A distinct, nonzero xorshift state per (n, Eb/N0, thread), mixed by splitmix64.
fn seed(n: usize, db: f64, thread: usize) -> u64 {
    let mut z =
        0xF100_0000_0000_0000 ^ ((n as u64) << 32) ^ ((db * 1000.0) as u64) << 8 ^ thread as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

fn histogram(h: &BTreeMap<usize, u64>) -> String {
    h.iter()
        .map(|(w, c)| format!("{w}:{c}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n: usize = args
        .first()
        .expect("usage: gldpc_floor <n> <dbs> [max_words] [max_errs]")
        .parse()
        .unwrap();
    let dbs: Vec<f64> = args[1].split(',').map(|s| s.parse().unwrap()).collect();
    let max_words: u64 = args.get(2).map_or(100_000_000, |s| s.parse().unwrap());
    let max_errs: u64 = args.get(3).map_or(100, |s| s.parse().unwrap());
    let threads = std::thread::available_parallelism()
        .map_or(1, |p| p.get())
        .min(8);
    let code = HypercubeGldpc::new(n, GldpcRate::Rate1_2).unwrap();
    let k = code.message_len();
    println!("n,k,ebn0,words,errors,undetected,wer,residual_weights,undetected_weights");
    for db in dbs {
        let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt();
        let scale = 2.0 / (sigma * sigma);
        let (words, errors, undetected) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
        let residual = Mutex::new(BTreeMap::new());
        let codeword_weights = Mutex::new(BTreeMap::new());
        std::thread::scope(|s| {
            for t in 0..threads {
                let (code, words, errors, undetected) = (&code, &words, &errors, &undetected);
                let (residual, codeword_weights) = (&residual, &codeword_weights);
                s.spawn(move || {
                    let mut rng = Rng(seed(n, db, t));
                    let mut scratch = code.scratch();
                    let mut y = vec![0f32; n];
                    while errors.load(Relaxed) < max_errs && words.fetch_add(1, Relaxed) < max_words
                    {
                        let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
                        let cw = code.encode(&msg).unwrap();
                        for (yi, &b) in y.iter_mut().zip(&cw) {
                            *yi = (scale * (if b { 1.0 } else { -1.0 } + sigma * rng.gaussian()))
                                as f32;
                        }
                        let (_, converged) =
                            code.decode_into_scratch(&y, 50, &mut scratch).unwrap();
                        let wrong = (0..n).filter(|&i| scratch.bit(i) != cw[i]).count();
                        if wrong > 0 {
                            errors.fetch_add(1, Relaxed);
                            let map = if converged {
                                undetected.fetch_add(1, Relaxed);
                                codeword_weights
                            } else {
                                residual
                            };
                            *map.lock().unwrap().entry(wrong).or_insert(0u64) += 1;
                        }
                    }
                });
            }
        });
        let words = words.load(Relaxed).min(max_words);
        let errors = errors.load(Relaxed);
        println!(
            "{n},{k},{db},{words},{errors},{},{:.3e},{},{}",
            undetected.load(Relaxed),
            errors as f64 / words as f64,
            histogram(&residual.lock().unwrap()),
            histogram(&codeword_weights.lock().unwrap()),
        );
    }
}
