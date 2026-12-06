//! A simulated lower bound on the maximum-likelihood word error rate of RM(r, m) (the "genie" test).
//!
//! ```sh
//! cargo run --release --example ml_bound -- <r> <m> <copies> <list> <dbs> [max_words] [max_errs]
//! ```
//!
//! For every word the ensemble decodes wrongly, compare how well the decoded and the sent codeword
//! fit what was received (cost = sum of |LLR| over the bits a codeword disagrees with). If the
//! decoded word costs no more than the sent one, a maximum-likelihood decoder would have failed on
//! this word too: an ML error. Otherwise the decoder missed a better codeword: a decoder error.
//! ML errors / words is a lower bound on ML's word error rate (the decoder may miss words ML also
//! gets wrong), so the gap between the decoder's WER and this curve is at most the decoder's loss
//! against ML; the rest is the code's own distance from the finite-length limit.
//!
//! BPSK/AWGN, Eb/N0 on the payload rate k/n (`dbs` comma-separated), every core (at most 8), each
//! point until `max_errs` word errors (default 100) or `max_words` words (default 1,000,000).
//! Output, one CSV row per point: `code,n,k,ebn0,words,errors,ml_errors,wer,ml_lower_bound`.
use ecc_hypercube::{ReedMuller, RmScratch};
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

fn seed(m: u32, db: f64, thread: usize) -> u64 {
    let mut z =
        0x6E1E_0000_0000_0000 ^ ((m as u64) << 40) ^ (((db * 1000.0) as u64) << 8) ^ thread as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

/// Sum of |LLR| over the bits where `codeword` disagrees with the LLR's sign (positive = bit 1).
fn cost(codeword: &[bool], llrs: &[f64]) -> f64 {
    codeword
        .iter()
        .zip(llrs)
        .filter(|&(&c, &l)| c != (l > 0.0))
        .map(|(_, l)| l.abs())
        .sum()
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: ml_bound <r> <m> <copies> <list> <dbs> [max_words] [max_errs]";
    let num = |i: usize| -> usize { a.get(i).expect(usage).parse().expect(usage) };
    let (r, m, copies, list) = (num(0) as u32, num(1) as u32, num(2), num(3));
    let dbs: Vec<f64> = a
        .get(4)
        .expect(usage)
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    let max_words: u64 = a.get(5).map_or(1_000_000, |s| s.parse().unwrap());
    let max_errs: u64 = a.get(6).map_or(100, |s| s.parse().unwrap());
    let threads = std::thread::available_parallelism()
        .map_or(1, |p| p.get())
        .min(8);
    let rm = ReedMuller::new(r, m).unwrap();
    let (n, k) = (rm.block_len(), rm.message_len());
    println!("code,n,k,ebn0,words,errors,ml_errors,wer,ml_lower_bound");
    for db in dbs {
        let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt();
        let scale = 2.0 / (sigma * sigma);
        let (words, errors, ml_errors) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
        std::thread::scope(|s| {
            for t in 0..threads {
                let (rm, words, errors, ml_errors) = (&rm, &words, &errors, &ml_errors);
                s.spawn(move || {
                    let mut rng = Rng(seed(m, db, t));
                    // one scratch per thread: the plain call shares the code's single locked scratch
                    let mut scratch = RmScratch::new();
                    while errors.load(Relaxed) < max_errs && words.fetch_add(1, Relaxed) < max_words
                    {
                        let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
                        let cw = rm.encode(&msg).unwrap();
                        let llrs: Vec<f64> = cw
                            .iter()
                            .map(|&b| scale * (if b { 1.0 } else { -1.0 } + sigma * rng.gaussian()))
                            .collect();
                        let d = rm
                            .decode_soft_ensemble_checked_with_scratch(
                                &llrs,
                                list,
                                copies,
                                &mut scratch,
                            )
                            .unwrap();
                        if d.message != msg {
                            errors.fetch_add(1, Relaxed);
                            let decoded = rm.encode(&d.message).unwrap();
                            if cost(&decoded, &llrs) <= cost(&cw, &llrs) {
                                ml_errors.fetch_add(1, Relaxed);
                            }
                        }
                    }
                });
            }
        });
        let words = words.load(Relaxed).min(max_words);
        let (errors, ml) = (errors.load(Relaxed), ml_errors.load(Relaxed));
        println!(
            "\"RM({r},{m}) ensemble {copies}×{list}\",{n},{k},{db},{words},{errors},{ml},{:.3e},{:.3e}",
            errors as f64 / words as f64,
            ml as f64 / words as f64
        );
    }
}
