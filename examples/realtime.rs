//! Real-time behaviour of the soft decoders: tail latency, worst case and error detection,
//! one block at a time on one thread, using only the public API and std.
//!
//! ```sh
//! cargo run --release --example realtime > docs/wer/realtime.csv
//! cargo run --release --example realtime eg > docs/wer/eg_soft_realtime.csv
//! ```
//!
//! The `eg` mode measures `EgCyclic`'s soft decoder (50 iterations) the same way, in its own
//! CSV so the polar comparison chart built from `realtime.csv` stays as it is.
//!
//! For each decoder at an operating point near WER `10⁻⁴` it decodes noisy codewords and records
//! every decode time (mean, p99, p99.9, max), the word errors, and how many of those passed as
//! valid (undetected). It then decodes pure noise at the same LLR scale: a receiver listening for
//! a message that wasn't sent. Pure noise makes the iterative decoders run their full iteration
//! budget and the RM ensemble run every copy, so its times are the worst case; `noise_accepted`
//! counts noise blocks the decoder reported as valid. Word counts are set by `REALTIME_SCALE`
//! (default 1.0). Each configuration runs `REALTIME_REPEATS` times (default 3) over the same
//! blocks, keeping the smallest value of each timing statistic. The operating points sit near WER `10⁻⁴` for each code. Maximum times include
//! operating-system preemption, so they grow with the number of samples; p99.9 is the stable tail.
use ecc_hypercube::{EgCyclic, GldpcRate, HypercubeGldpc, ReedMuller, RmScratch};
use std::time::Instant;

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

fn sigma(db: f64, n: usize, k: usize) -> f64 {
    (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt()
}

/// LLRs for `codeword` (positive favors bit 1); with `noise_only` the signal is left out.
fn channel(codeword: &[bool], sigma: f64, noise_only: bool, rng: &mut Rng) -> Vec<f64> {
    let scale = 2.0 / (sigma * sigma);
    codeword
        .iter()
        .map(|&b| {
            let s = if noise_only {
                0.0
            } else if b {
                1.0
            } else {
                -1.0
            };
            scale * (s + sigma * rng.gaussian())
        })
        .collect()
}

/// Outcome of one decode: (wrong, reported valid, microseconds).
type Trial<'a> = Box<dyn FnMut(&mut Rng, bool) -> (bool, bool, f64) + 'a>;

struct Stats {
    mean: f64,
    p99: f64,
    p999: f64,
    max: f64,
}

fn stats(mut us: Vec<f64>) -> Stats {
    if us.is_empty() {
        return Stats {
            mean: 0.0,
            p99: 0.0,
            p999: 0.0,
            max: 0.0,
        };
    }
    us.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |q: f64| us[((us.len() as f64 - 1.0) * q).round() as usize];
    Stats {
        mean: us.iter().sum::<f64>() / us.len() as f64,
        p99: at(0.99),
        p999: at(0.999),
        max: at(1.0),
    }
}

impl Stats {
    /// Field-wise minimum: preemption only ever adds time, so over repeats of the same blocks the
    /// smallest value of each statistic is the one least disturbed by the operating system.
    fn min(self, o: Stats) -> Stats {
        Stats {
            mean: self.mean.min(o.mean),
            p99: self.p99.min(o.p99),
            p999: self.p999.min(o.p999),
            max: self.max.min(o.max),
        }
    }
}

/// Decodes `words` noisy blocks and `noise_words` pure-noise blocks, `repeats` times over the same
/// blocks (same seed), and keeps the field-wise minimum of the timing statistics.
#[allow(clippy::too_many_arguments)]
fn run(
    label: &str,
    n: usize,
    k: usize,
    db: f64,
    words: usize,
    noise_words: usize,
    repeats: usize,
    mut trial: Trial,
    seed: u64,
) {
    let mut best: Option<(Stats, Stats)> = None;
    let (mut errors, mut undetected, mut accepted) = (0u64, 0u64, 0u64);
    for rep in 0..repeats {
        let mut rng = Rng(seed | 1);
        // a short warm-up so first-call allocation and cold caches don't set the maximum
        for _ in 0..50 {
            trial(&mut rng, false);
        }
        let mut us = Vec::with_capacity(words);
        for _ in 0..words {
            let (wrong, valid, t) = trial(&mut rng, false);
            us.push(t);
            if rep == 0 && wrong {
                errors += 1;
                undetected += u64::from(valid);
            }
        }
        let mut noise_us = Vec::with_capacity(noise_words);
        for _ in 0..noise_words {
            let (_, valid, t) = trial(&mut rng, true);
            noise_us.push(t);
            if rep == 0 {
                accepted += u64::from(valid);
            }
        }
        let (op, worst) = (stats(us), stats(noise_us));
        best = Some(match best {
            None => (op, worst),
            Some((a, b)) => (a.min(op), b.min(worst)),
        });
    }
    let (op, worst) = best.unwrap();
    println!(
        "\"{label}\",{n},{k},{db},{words},{:.2},{:.2},{:.2},{:.2},{errors},{undetected},{noise_words},{:.2},{:.2},{:.2},{:.2},{accepted}",
        op.mean, op.p99, op.p999, op.max, worst.mean, worst.p99, worst.p999, worst.max
    );
}

fn seed(kind: &str, x: u64) -> u64 {
    match kind {
        "rm" => 0x52_4d00 + x,
        "gldpc" => 0x474c_0000 + x,
        "eg" => 0x4547_0000 + x,
        _ => 0x4167_3300 + x,
    }
}

/// RM(r, m) ensemble, `copies` × list `list`: it always returns a codeword, so every error is
/// undetected and every noise block is "valid".
fn rm_trial(r: u32, m: u32, copies: usize, list: usize, db: f64) -> (usize, usize, Trial<'static>) {
    let rm = ReedMuller::new(r, m).unwrap();
    let (n, k) = (rm.block_len(), rm.message_len());
    let s = sigma(db, n, k);
    let mut scratch = RmScratch::new();
    let trial: Trial = Box::new(move |rng, noise_only| {
        let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
        let cw = if noise_only {
            vec![false; n]
        } else {
            rm.encode(&msg).unwrap()
        };
        let y = channel(&cw, s, noise_only, rng);
        let t = Instant::now();
        let d = rm
            .decode_soft_ensemble_checked_with_scratch(&y, list, copies, &mut scratch)
            .unwrap();
        let us = t.elapsed().as_secs_f64() * 1e6;
        (d.message != msg, true, us)
    });
    (n, k, trial)
}

/// `EgCyclic::new(s)` soft decoder, 50 iterations; `converged` is its validity flag.
fn eg_trial(s: u32, db: f64) -> (usize, usize, Trial<'static>) {
    let code = EgCyclic::new(s).unwrap();
    let (n, k) = (code.codeword_len(), code.message_len());
    let sd = sigma(db, n, k);
    let mut scratch = code.soft_scratch();
    let mut out = vec![0u64; code.words_len()];
    let trial: Trial = Box::new(move |rng, noise_only| {
        let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
        let cw = if noise_only {
            vec![false; n]
        } else {
            code.encode(&msg).unwrap()
        };
        let y: Vec<f32> = channel(&cw, sd, noise_only, rng)
            .iter()
            .map(|&v| v as f32)
            .collect();
        let t = Instant::now();
        let d = code.decode_soft_into(&y, 50, &mut scratch, &mut out).unwrap();
        let us = t.elapsed().as_secs_f64() * 1e6;
        let wrong = (0..n).any(|i| ((out[i >> 6] >> (i & 63)) & 1 == 1) != cw[i]);
        (wrong, d.converged, us)
    });
    (n, k, trial)
}

/// Hypercube GLDPC, rate 1/2, 50 iterations.
fn gldpc_trial(n: usize, rate: GldpcRate, db: f64) -> (usize, usize, Trial<'static>) {
    let code = HypercubeGldpc::new(n, rate).unwrap();
    let k = code.message_len();
    let s = sigma(db, n, k);
    let mut scratch = code.scratch();
    let trial: Trial = Box::new(move |rng, noise_only| {
        let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
        let cw = if noise_only {
            vec![false; n]
        } else {
            code.encode(&msg).unwrap()
        };
        let y: Vec<f32> = channel(&cw, s, noise_only, rng)
            .iter()
            .map(|&v| v as f32)
            .collect();
        let t = Instant::now();
        let d = code.decode_soft_with_scratch(&y, 50, &mut scratch).unwrap();
        let us = t.elapsed().as_secs_f64() * 1e6;
        (d.message != msg, d.converged, us)
    });
    (n, k, trial)
}

fn main() {
    let scale: f64 = std::env::var("REALTIME_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    // at least 1,000 samples, so p99.9 is not just the maximum
    let w = |x: f64| ((x * scale) as usize).max(1_000);
    let repeats: usize = std::env::var("REALTIME_REPEATS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3);
    // One point, no header and no pure-noise blocks, for scripts/latency_tails.py:
    //     realtime point rm <r> <m> <copies> <list> <ebn0> <words>
    //     realtime point gldpc <n> <ebn0> <words>        (rate 1/2; gldpc38 for rate 3/8)
    //     realtime point eg <s> <ebn0> <words>
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("point") {
        let num =
            |i: usize| -> f64 { args[i].parse().expect("a number; see examples/realtime.rs") };
        let (n, k, db, words, trial, sd) = match args[1].as_str() {
            "rm" => {
                let (r, m, copies, list) = (
                    num(2) as u32,
                    num(3) as u32,
                    num(4) as usize,
                    num(5) as usize,
                );
                let (n, k, t) = rm_trial(r, m, copies, list, num(6));
                (n, k, num(6), num(7), t, seed("rm", m as u64))
            }
            "gldpc" | "gldpc38" => {
                let rate = if args[1] == "gldpc" {
                    GldpcRate::Rate1_2
                } else {
                    GldpcRate::Rate3_8
                };
                let (n, k, t) = gldpc_trial(num(2) as usize, rate, num(3));
                (n, k, num(3), num(4), t, seed("gldpc", n as u64))
            }
            "eg" => {
                let (n, k, t) = eg_trial(num(2) as u32, num(3));
                (n, k, num(3), num(4), t, seed("eg", n as u64))
            }
            other => panic!("unknown decoder {other}; see examples/realtime.rs"),
        };
        run(&args[1], n, k, db, words as usize, 0, repeats, trial, sd);
        return;
    }
    println!(
        "decoder,n,k,ebn0,words,mean_us,p99_us,p999_us,max_us,errors,undetected,\
         noise_words,noise_mean_us,noise_p99_us,noise_p999_us,noise_max_us,noise_accepted"
    );

    // EgCyclic soft decoder, 50 iterations, each code near its own WER 10⁻⁴.
    if args.first().map(String::as_str) == Some("eg") {
        for &(s, db, words, noise) in &[
            (4u32, 3.6, 200_000.0, 5_000.0),
            (5, 3.5, 100_000.0, 3_000.0),
            (6, 3.9, 20_000.0, 1_000.0),
        ] {
            let (n, k, trial) = eg_trial(s, db);
            let label = format!("EgCyclic soft ({n}, {k})");
            run(&label, n, k, db, w(words), w(noise), repeats, trial, seed("eg", n as u64));
        }
        return;
    }

    // RM ensemble, the README's fast settings: 8 copies × list 4 (16 copies at n = 512). It always
    // returns a codeword, so every error is undetected and every noise block is "valid".
    for &(r, m, copies, db, words, noise) in &[
        (3u32, 7u32, 8usize, 3.5, 200_000.0, 5_000.0),
        (4, 8, 8, 3.4, 100_000.0, 3_000.0),
        (4, 9, 16, 2.4, 20_000.0, 1_000.0),
    ] {
        let (n, k, trial) = rm_trial(r, m, copies, 4, db);
        let label = format!("RM ensemble {copies}×4");
        run(
            &label,
            n,
            k,
            db,
            w(words),
            w(noise),
            repeats,
            trial,
            seed("rm", m as u64),
        );
    }

    // Hypercube GLDPC, rate 1/2, 50 iterations.
    for &(n, db, words, noise) in &[
        (512usize, 2.95, 200_000.0, 5_000.0),
        (1024, 2.45, 200_000.0, 3_000.0),
        (2048, 2.1, 100_000.0, 2_000.0),
    ] {
        let (n, k, trial) = gldpc_trial(n, GldpcRate::Rate1_2, db);
        let label = format!("GLDPC ({n}, {k})");
        run(
            &label,
            n,
            k,
            db,
            w(words),
            w(noise),
            repeats,
            trial,
            seed("gldpc", n as u64),
        );
    }
}
