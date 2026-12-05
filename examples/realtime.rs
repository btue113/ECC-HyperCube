//! Real-time behaviour of the soft decoders: tail latency, worst case and error detection,
//! one block at a time on one thread, using only the public API and std.
//!
//! ```sh
//! cargo run --release --example realtime > docs/wer/realtime.csv
//! ```
//!
//! For each decoder at an operating point near WER `10⁻⁴` it decodes noisy codewords and records
//! every decode time (mean, p99, p99.9, max), the word errors, and how many of those passed as
//! valid (undetected). It then decodes pure noise at the same LLR scale: a receiver listening for
//! a message that wasn't sent. Pure noise makes the iterative decoders run their full iteration
//! budget and the RM ensemble run every copy, so its times are the worst case; `noise_accepted`
//! counts noise blocks the decoder reported as valid. Word counts are set by `REALTIME_SCALE`
//! (default 1.0).
use ecc_hypercube::{Ag3LineCode, GldpcRate, HypercubeGldpc, ReedMuller, RmScratch};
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
    us.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |q: f64| us[((us.len() as f64 - 1.0) * q).round() as usize];
    Stats {
        mean: us.iter().sum::<f64>() / us.len() as f64,
        p99: at(0.99),
        p999: at(0.999),
        max: at(1.0),
    }
}

#[allow(clippy::too_many_arguments)]
fn run(
    label: &str,
    n: usize,
    k: usize,
    db: f64,
    words: usize,
    noise_words: usize,
    mut trial: Trial,
    seed: u64,
) {
    let mut rng = Rng(seed | 1);
    // a short warm-up so first-call allocation and cold caches don't set the maximum
    for _ in 0..50 {
        trial(&mut rng, false);
    }
    let (mut us, mut errors, mut undetected) = (Vec::with_capacity(words), 0u64, 0u64);
    for _ in 0..words {
        let (wrong, valid, t) = trial(&mut rng, false);
        us.push(t);
        if wrong {
            errors += 1;
            undetected += u64::from(valid);
        }
    }
    let (mut noise_us, mut accepted) = (Vec::with_capacity(noise_words), 0u64);
    for _ in 0..noise_words {
        let (_, valid, t) = trial(&mut rng, true);
        noise_us.push(t);
        accepted += u64::from(valid);
    }
    let (op, worst) = (stats(us), stats(noise_us));
    println!(
        "\"{label}\",{n},{k},{db},{words},{:.2},{:.2},{:.2},{:.2},{errors},{undetected},{noise_words},{:.2},{:.2},{:.2},{:.2},{accepted}",
        op.mean, op.p99, op.p999, op.max, worst.mean, worst.p99, worst.p999, worst.max
    );
}

fn main() {
    let scale: f64 = std::env::var("REALTIME_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    let w = |x: f64| ((x * scale) as usize).max(100);
    println!(
        "decoder,n,k,ebn0,words,mean_us,p99_us,p999_us,max_us,errors,undetected,\
         noise_words,noise_mean_us,noise_p99_us,noise_p999_us,noise_max_us,noise_accepted"
    );

    // RM ensemble, the README's fast settings: 8 copies × list 4 (16 copies at n = 512). It always
    // returns a codeword, so every error is undetected and every noise block is "valid".
    for &(r, m, copies, db, words, noise) in &[
        (3u32, 7u32, 8usize, 3.5, 200_000.0, 5_000.0),
        (4, 8, 8, 3.5, 100_000.0, 3_000.0),
        (4, 9, 16, 2.5, 20_000.0, 300.0),
    ] {
        let rm = ReedMuller::new(r, m).unwrap();
        let (n, k) = (rm.block_len(), rm.message_len());
        let s = sigma(db, n, k);
        let mut scratch = RmScratch::new();
        let trial: Trial = Box::new(move |rng, noise_only| {
            let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
            let y = channel(&rm.encode(&msg).unwrap(), s, noise_only, rng);
            let t = Instant::now();
            let d = rm
                .decode_soft_ensemble_checked_with_scratch(&y, 4, copies, &mut scratch)
                .unwrap();
            let us = t.elapsed().as_secs_f64() * 1e6;
            (d.message != msg, true, us)
        });
        run(
            &format!("RM ensemble {copies}×4"),
            n,
            k,
            db,
            w(words),
            w(noise),
            trial,
            0x52_4d00 + m as u64,
        );
    }

    // Hypercube GLDPC, rate 1/2, 50 iterations.
    for &(n, db, words, noise) in &[
        (512usize, 3.0, 200_000.0, 5_000.0),
        (1024, 2.5, 200_000.0, 3_000.0),
        (2048, 2.25, 100_000.0, 2_000.0),
    ] {
        let code = HypercubeGldpc::new(n, GldpcRate::Rate1_2).unwrap();
        let k = code.message_len();
        let s = sigma(db, n, k);
        let mut scratch = code.scratch();
        let trial: Trial = Box::new(move |rng, noise_only| {
            let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
            let y: Vec<f32> = channel(&code.encode(&msg).unwrap(), s, noise_only, rng)
                .iter()
                .map(|&v| v as f32)
                .collect();
            let t = Instant::now();
            let d = code.decode_soft_with_scratch(&y, 50, &mut scratch).unwrap();
            let us = t.elapsed().as_secs_f64() * 1e6;
            (d.message != msg, d.converged, us)
        });
        run(
            &format!("GLDPC ({n}, {k})"),
            n,
            k,
            db,
            w(words),
            w(noise),
            trial,
            0x474c_0000 + n as u64,
        );
    }

    // Ag3LineCode (512, 223), 50 iterations.
    {
        let code = Ag3LineCode::frob9_512();
        let (n, k) = (code.codeword_len(), code.message_len());
        let db = 2.5;
        let s = sigma(db, n, k);
        let mut scratch = code.scratch();
        let trial: Trial = Box::new(move |rng, noise_only| {
            let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
            let y: Vec<f32> = channel(&code.encode(&msg).unwrap(), s, noise_only, rng)
                .iter()
                .map(|&v| v as f32)
                .collect();
            let t = Instant::now();
            let d = code.decode_soft_with_scratch(&y, 50, &mut scratch).unwrap();
            let us = t.elapsed().as_secs_f64() * 1e6;
            (d.message != msg, d.converged, us)
        });
        run(
            "Ag3 (512, 223)",
            n,
            k,
            db,
            w(100_000.0),
            w(5_000.0),
            trial,
            0x4167_3300,
        );
    }
}
