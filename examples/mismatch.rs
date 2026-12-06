//! Sensitivity to a wrong noise estimate: word error rate when the receiver's σ̂² is off by Δ dB.
//!
//! ```sh
//! cargo run --release --example mismatch -- gldpc[-block|-track] <n>[@3/8] <dbs> <deltas> [max_words] [max_errs]
//! cargo run --release --example mismatch -- rm <r> <m> <copies> <list> <dbs> <deltas> [max_words] [max_errs]
//! ```
//!
//! A receiver forms LLRs as `2y / σ̂²`. With `σ̂² = σ² · 10^(Δ/10)` every LLR is multiplied by
//! `10^(−Δ/10)`: Δ = +3 dB halves them (the receiver thinks the channel is noisier than it is),
//! Δ = −3 dB doubles them (over-confident). Decoders whose arithmetic is unchanged by scaling (min-sum
//! list decoding, the RM ensemble) do not care; the exact tanh-domain update of `HypercubeGldpc`
//! does. `gldpc-block` and `gldpc-track` first rescale the LLRs blindly with `LlrScaleEstimator`
//! (each block on its own, or tracked over recent blocks). `<n>@3/8` selects the rate-3/8 code.
//! `dbs` and `deltas` are comma-separated; Eb/N0 is the true channel, on the payload rate k/n,
//! BPSK/AWGN. Each point runs on every core (at most 8)
//! until `max_errs` word errors (default 100) or `max_words` words (default 1,000,000).
//!
//! Output, one CSV row per point: `decoder,n,k,delta_db,ebn0,words,errors,undetected,wer`.
//! `undetected` counts wrong words the decoder reported as valid (for the RM ensemble, every error).
use ecc_hypercube::{GldpcRate, HypercubeGldpc, LlrScaleEstimator, ReedMuller, RmScratch};
use std::cell::RefCell;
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

fn seed(tag: u64, db: f64, delta: f64, thread: usize) -> u64 {
    let mut z = tag
        ^ (((db * 1000.0) as i64 as u64) << 24)
        ^ (((delta * 1000.0) as i64 as u64) << 8)
        ^ thread as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

/// One decode: (wrong, reported valid). `llrs` are already scaled by the mismatch.
trait Decoder: Sync {
    fn label(&self) -> String;
    fn n(&self) -> usize;
    fn k(&self) -> usize;
    fn encode(&self, msg: &[bool]) -> Vec<bool>;
    fn decode(&self, llrs: &[f64], msg: &[bool], cw: &[bool]) -> (bool, bool);
}

/// How the GLDPC mode treats the LLR scale it is given.
#[derive(Clone, Copy)]
enum Blind {
    /// Decode the LLRs as given.
    Off,
    /// Rescale each block on its own (`LlrScaleEstimator::per_block`).
    PerBlock,
    /// Rescale from moments tracked over recent blocks (`LlrScaleEstimator::new`), one estimator
    /// per thread, as one receiver would keep.
    Track,
}

thread_local!(static TRACK: RefCell<LlrScaleEstimator> = RefCell::new(LlrScaleEstimator::new()));

struct Gldpc(HypercubeGldpc, Blind);
struct Rm(ReedMuller, usize, usize);

impl Decoder for Gldpc {
    fn label(&self) -> String {
        let tag = match self.1 {
            Blind::Off => "",
            Blind::PerBlock => " + per-block scale",
            Blind::Track => " + tracked scale",
        };
        format!("GLDPC ({}, {}){tag}", self.n(), self.k())
    }
    fn n(&self) -> usize {
        self.0.codeword_len()
    }
    fn k(&self) -> usize {
        self.0.message_len()
    }
    fn encode(&self, msg: &[bool]) -> Vec<bool> {
        self.0.encode(msg).unwrap()
    }
    fn decode(&self, llrs: &[f64], _msg: &[bool], cw: &[bool]) -> (bool, bool) {
        let mut y: Vec<f32> = llrs.iter().map(|&v| v as f32).collect();
        match self.1 {
            Blind::Off => 0.0,
            Blind::PerBlock => LlrScaleEstimator::per_block().rescale(&mut y),
            Blind::Track => TRACK.with_borrow_mut(|e| e.rescale(&mut y)),
        };
        let d = self.0.decode_soft(&y, 50).unwrap();
        (d.codeword != cw, d.converged)
    }
}

impl Decoder for Rm {
    fn label(&self) -> String {
        format!(
            "RM ensemble {}×{} ({}, {})",
            self.2,
            self.1,
            self.n(),
            self.k()
        )
    }
    fn n(&self) -> usize {
        self.0.block_len()
    }
    fn k(&self) -> usize {
        self.0.message_len()
    }
    fn encode(&self, msg: &[bool]) -> Vec<bool> {
        self.0.encode(msg).unwrap()
    }
    fn decode(&self, llrs: &[f64], msg: &[bool], _cw: &[bool]) -> (bool, bool) {
        // one scratch per thread: the plain call shares the code's single locked scratch
        thread_local!(static SCRATCH: RefCell<RmScratch> = RefCell::new(RmScratch::new()));
        let d = SCRATCH
            .with_borrow_mut(|s| {
                self.0
                    .decode_soft_ensemble_checked_with_scratch(llrs, self.1, self.2, s)
            })
            .unwrap();
        (d.message != msg, true)
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let usage = "see examples/mismatch.rs";
    let num = |i: usize| -> usize { a.get(i).expect(usage).parse().expect(usage) };
    let (dec, rest): (Box<dyn Decoder>, usize) = match a.first().map(String::as_str) {
        Some(mode @ ("gldpc" | "gldpc-block" | "gldpc-track")) => {
            let blind = match mode {
                "gldpc" => Blind::Off,
                "gldpc-block" => Blind::PerBlock,
                _ => Blind::Track,
            };
            // <n> for rate 1/2, or <n>@3/8
            let spec = a.get(1).expect(usage);
            let (n, rate) = match spec.split_once('@') {
                Some((n, "3/8")) => (n.parse().expect(usage), GldpcRate::Rate3_8),
                Some(_) => panic!("{usage}"),
                None => (spec.parse().expect(usage), GldpcRate::Rate1_2),
            };
            let code = HypercubeGldpc::new(n, rate).unwrap();
            (Box::new(Gldpc(code, blind)), 2)
        }
        Some("rm") => (
            Box::new(Rm(
                ReedMuller::new(num(1) as u32, num(2) as u32).unwrap(),
                num(4),
                num(3),
            )),
            5,
        ),
        _ => panic!("{usage}"),
    };
    let dbs = list(a.get(rest).expect(usage));
    let deltas = list(a.get(rest + 1).expect(usage));
    let max_words: u64 = a.get(rest + 2).map_or(1_000_000, |s| s.parse().unwrap());
    let max_errs: u64 = a.get(rest + 3).map_or(100, |s| s.parse().unwrap());
    let threads = std::thread::available_parallelism()
        .map_or(1, |p| p.get())
        .min(8);
    let (n, k) = (dec.n(), dec.k());
    let label = dec.label();
    println!("decoder,n,k,delta_db,ebn0,words,errors,undetected,wer");
    for &delta in &deltas {
        for &db in &dbs {
            let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt();
            let scale = 2.0 / (sigma * sigma) * 10f64.powf(-delta / 10.0);
            let (words, errors, undetected) =
                (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
            std::thread::scope(|s| {
                for t in 0..threads {
                    let (dec, words, errors, undetected) = (&dec, &words, &errors, &undetected);
                    s.spawn(move || {
                        let mut rng = Rng(seed(n as u64, db, delta, t));
                        while errors.load(Relaxed) < max_errs
                            && words.fetch_add(1, Relaxed) < max_words
                        {
                            let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
                            let cw = dec.encode(&msg);
                            let llrs: Vec<f64> = cw
                                .iter()
                                .map(|&b| {
                                    scale * (if b { 1.0 } else { -1.0 } + sigma * rng.gaussian())
                                })
                                .collect();
                            let (wrong, valid) = dec.decode(&llrs, &msg, &cw);
                            if wrong {
                                errors.fetch_add(1, Relaxed);
                                undetected.fetch_add(u64::from(valid), Relaxed);
                            }
                        }
                    });
                }
            });
            let words = words.load(Relaxed).min(max_words);
            let errors = errors.load(Relaxed);
            println!(
                "\"{label}\",{n},{k},{delta},{db},{words},{errors},{},{:.3e}",
                undetected.load(Relaxed),
                errors as f64 / words as f64
            );
        }
    }
}
