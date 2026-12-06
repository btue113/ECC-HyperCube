//! Loss from quantizing the channel LLRs to a few bits, as a hardware front end would.
//!
//! ```sh
//! cargo run --release --example quantize -- gldpc <n> <dbs> <bits> <clips> [max_words] [max_errs]
//! cargo run --release --example quantize -- ag3 <dbs> <bits> <clips> [max_words] [max_errs]
//! cargo run --release --example quantize -- rm <r> <m> <copies> <list> <dbs> <bits> <clips> [max_words] [max_errs]
//! ```
//!
//! Each LLR is quantized to `b` bits, sign and magnitude: levels `0, ±Δ, …, ±(2^(b−1) − 1)·Δ`,
//! clipped at `A = c · μ`, where `μ = 2/σ²` is the mean LLR and `Δ = A / (2^(b−1) − 1)`. `bits` 0
//! means no quantization (floating point). Only the decoder's *input* is quantized; its internal
//! arithmetic stays floating point, so this measures front-end loss, not a fixed-point decoder.
//! `dbs`, `bits` and `clips` are comma-separated; Eb/N0 is on the payload rate k/n, BPSK/AWGN, every
//! core (at most 8), each point until `max_errs` word errors (default 100) or `max_words` words
//! (default 1,000,000).
//!
//! Output, one CSV row per point: `decoder,n,k,bits,clip,ebn0,words,errors,undetected,wer`.
use ecc_hypercube::{Ag3LineCode, GldpcRate, HypercubeGldpc, ReedMuller, RmScratch};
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

fn seed(tag: u64, db: f64, bits: f64, clip: f64, thread: usize) -> u64 {
    let mut z = tag
        ^ (((db * 1000.0) as i64 as u64) << 32)
        ^ ((bits as u64) << 24)
        ^ (((clip * 100.0) as u64) << 8)
        ^ thread as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

/// One decode: (wrong, reported valid). `llrs` are already quantized.
trait Decoder: Sync {
    fn label(&self) -> String;
    fn n(&self) -> usize;
    fn k(&self) -> usize;
    fn encode(&self, msg: &[bool]) -> Vec<bool>;
    fn decode(&self, llrs: &[f64], msg: &[bool], cw: &[bool]) -> (bool, bool);
}

struct Gldpc(HypercubeGldpc);
struct Ag3(Ag3LineCode);
struct Rm(ReedMuller, usize, usize);

impl Decoder for Gldpc {
    fn label(&self) -> String {
        format!("GLDPC ({}, {})", self.n(), self.k())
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
        let y: Vec<f32> = llrs.iter().map(|&v| v as f32).collect();
        let d = self.0.decode_soft(&y, 50).unwrap();
        (d.codeword != cw, d.converged)
    }
}

impl Decoder for Ag3 {
    fn label(&self) -> String {
        format!("Ag3 ({}, {})", self.n(), self.k())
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
    fn decode(&self, llrs: &[f64], msg: &[bool], _cw: &[bool]) -> (bool, bool) {
        let y: Vec<f32> = llrs.iter().map(|&v| v as f32).collect();
        let d = self.0.decode_soft(&y, 50).unwrap();
        (d.message != msg, d.converged)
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
    let usage = "see examples/quantize.rs";
    let num = |i: usize| -> usize { a.get(i).expect(usage).parse().expect(usage) };
    let (dec, rest): (Box<dyn Decoder>, usize) = match a.first().map(String::as_str) {
        Some("gldpc") => (
            Box::new(Gldpc(
                HypercubeGldpc::new(num(1), GldpcRate::Rate1_2).unwrap(),
            )),
            2,
        ),
        Some("ag3") => (Box::new(Ag3(Ag3LineCode::frob9_512())), 1),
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
    let bit_widths = list(a.get(rest + 1).expect(usage));
    let clips = list(a.get(rest + 2).expect(usage));
    let max_words: u64 = a.get(rest + 3).map_or(1_000_000, |s| s.parse().unwrap());
    let max_errs: u64 = a.get(rest + 4).map_or(100, |s| s.parse().unwrap());
    let threads = std::thread::available_parallelism()
        .map_or(1, |p| p.get())
        .min(8);
    let (n, k) = (dec.n(), dec.k());
    let label = dec.label();
    println!("decoder,n,k,bits,clip,ebn0,words,errors,undetected,wer");
    let configs: Vec<(f64, f64)> = bit_widths
        .iter()
        .flat_map(|&b| {
            if b == 0.0 {
                vec![(0.0, 0.0)]
            } else {
                clips.iter().map(|&c| (b, c)).collect()
            }
        })
        .collect();
    for &(bits, clip) in &configs {
        for &db in &dbs {
            let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt();
            let scale = 2.0 / (sigma * sigma);
            let levels = if bits == 0.0 {
                0.0
            } else {
                2f64.powf(bits - 1.0) - 1.0
            };
            let step = clip * scale / levels.max(1.0);
            let quantize = move |x: f64| -> f64 {
                if levels == 0.0 {
                    x
                } else {
                    (x / step).round().clamp(-levels, levels) * step
                }
            };
            let (words, errors, undetected) =
                (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
            std::thread::scope(|s| {
                for t in 0..threads {
                    let (dec, words, errors, undetected) = (&dec, &words, &errors, &undetected);
                    s.spawn(move || {
                        let mut rng = Rng(seed(n as u64, db, bits, clip, t));
                        while errors.load(Relaxed) < max_errs
                            && words.fetch_add(1, Relaxed) < max_words
                        {
                            let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
                            let cw = dec.encode(&msg);
                            let llrs: Vec<f64> = cw
                                .iter()
                                .map(|&b| {
                                    quantize(
                                        scale
                                            * (if b { 1.0 } else { -1.0 } + sigma * rng.gaussian()),
                                    )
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
                "\"{label}\",{n},{k},{bits},{clip},{db},{words},{errors},{},{:.3e}",
                undetected.load(Relaxed),
                errors as f64 / words as f64
            );
        }
    }
}
