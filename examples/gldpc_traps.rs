//! Where `HypercubeGldpc` floor failures sit: the exact wrong-bit positions of every failure.
//!
//! ```sh
//! cargo run --release --example gldpc_traps -- <n> <db> <max_words> <max_fails> [max_weight] [llr_file] > traps.txt
//! cargo run --release --example gldpc_traps -- <n> wiring       # the Group-B order, one line
//! ```
//!
//! Sends the all-zero codeword (exact for this decoder: its updates are odd functions of the
//! LLRs) over BPSK/AWGN at rate 1/2 and decodes with 50 iterations on every core (at most 8).
//! Each failure with at most `max_weight` wrong bits (default: any) prints one line:
//! `converged wrong_bits b0 b1 ...`, the positions sorted. A final `# words fails` line closes
//! the file. `scripts/gldpc_traps.py` groups the lines into structures. With `llr_file`, the
//! received LLRs of each printed failure are appended to it (`n` little-endian `f32`, same order),
//! so post-processing can be replayed on exactly these blocks: it only runs on blocks BP fails,
//! so the WER with it is `(failures not rescued) / words` over the same stream.
use ecc_hypercube::{GldpcRate, HypercubeGldpc};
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

fn seed(n: usize, db: f64, thread: usize) -> u64 {
    let mut z =
        0x7A90_0000_0000_0000 ^ ((n as u64) << 32) ^ ((db * 1000.0) as u64) << 8 ^ thread as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: gldpc_traps <n> <db> <max_words> <max_fails> [max_weight]";
    let n: usize = args.first().expect(usage).parse().unwrap();
    if args.get(1).map(String::as_str) == Some("wiring") {
        // the Group-B order, for the analysis script
        let code = HypercubeGldpc::new(n, GldpcRate::Rate1_2).unwrap();
        let order: Vec<String> = code.group_b_order().iter().map(|b| b.to_string()).collect();
        println!("{}", order.join(" "));
        return;
    }
    let db: f64 = args.get(1).expect(usage).parse().unwrap();
    let max_words: u64 = args.get(2).expect(usage).parse().unwrap();
    let max_fails: u64 = args.get(3).expect(usage).parse().unwrap();
    let max_weight: usize = args.get(4).map_or(n, |s| s.parse().unwrap());
    let llr_file = args
        .get(5)
        .map(|p| Mutex::new(std::io::BufWriter::new(std::fs::File::create(p).unwrap())));
    let threads = std::thread::available_parallelism()
        .map_or(1, |p| p.get())
        .min(8);
    let code = HypercubeGldpc::new(n, GldpcRate::Rate1_2).unwrap();
    let k = code.message_len();
    let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt();
    let scale = 2.0 / (sigma * sigma);
    let (words, fails) = (AtomicU64::new(0), AtomicU64::new(0));
    let out = Mutex::new(std::io::stdout());
    std::thread::scope(|s| {
        for t in 0..threads {
            let (code, words, fails, out, llr_file) = (&code, &words, &fails, &out, &llr_file);
            s.spawn(move || {
                use std::io::Write;
                let mut rng = Rng(seed(n, db, t));
                let mut scratch = code.scratch();
                let mut y = vec![0f32; n];
                while fails.load(Relaxed) < max_fails && words.fetch_add(1, Relaxed) < max_words {
                    for yi in y.iter_mut() {
                        *yi = (scale * (-1.0 + sigma * rng.gaussian())) as f32;
                    }
                    let (_, converged) = code.decode_into_scratch(&y, 50, &mut scratch).unwrap();
                    if !scratch.any_bit_one() {
                        continue;
                    }
                    let wrong: Vec<usize> = (0..n).filter(|&i| scratch.bit(i)).collect();
                    if wrong.len() > max_weight {
                        continue;
                    }
                    fails.fetch_add(1, Relaxed);
                    let list: Vec<String> = wrong.iter().map(|b| b.to_string()).collect();
                    let mut o = out.lock().unwrap();
                    writeln!(o, "{} {} {}", converged as u8, wrong.len(), list.join(" ")).unwrap();
                    if let Some(f) = llr_file {
                        let mut f = f.lock().unwrap();
                        for v in &y {
                            f.write_all(&v.to_le_bytes()).unwrap();
                        }
                        f.flush().unwrap();
                    }
                    o.flush().unwrap();
                }
            });
        }
    });
    println!(
        "# {} {}",
        words.load(Relaxed).min(max_words),
        fails.load(Relaxed)
    );
}
