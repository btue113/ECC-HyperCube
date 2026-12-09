//! Independent check of the 5G NR LDPC baseline, outside AFF3CT, at equal detection.
//!
//! ```sh
//! python3 scripts/nr_ldpc.py 1024 529          # the code carrying 513 payload + 16 CRC bits
//! cargo run --release --example nr_ldpc_check -- 1024 513 16 nms:0.75:50 2.0,2.25,2.5 > out.csv
//! ```
//!
//! Arguments: `<n> <payload> <crc: 0|16> <decoder> <dbs> [max_words] [max_errs] [dir]`. The code is
//! `<dir>/nr_<n>_<payload + crc>.{alist,punct}` from `scripts/nr_ldpc.py` (default
//! `target/nr_ldpc`); its first `payload + crc` columns are the information bits.
//!
//! Unlike the AFF3CT runs in `docs/wer/nr_ldpc.csv` (all-zero codewords, CRC modelled by rate
//! only), every frame here is a random payload with a real CRC-16 attached (TS 38.212 `gCRC16`,
//! `D^16 + D^12 + D^5 + 1`), encoded systematically, sent as BPSK over AWGN (`Eb/N0` per payload
//! bit), decoded, and accepted the way a receiver would: by the CRC when there is one, otherwise by
//! the parity checks. A word error is a wrong payload; it is *undetected* when the frame was
//! accepted. A correct payload that the receiver rejects is counted separately (`false_reject`).
//!
//! Decoders, all row-layered (one check at a time, posteriors updated in place), stopping when
//! every parity check is satisfied:
//! - `spa:<iters>`: sum-product (exact box-plus).
//! - `nms:<alpha>:<iters>`, `oms:<beta>:<iters>`: normalized / offset min-sum, `f32`.
//! - `nmsq:<alpha>:<iters>:<step>`, `omsq:<beta>:<iters>:<step>`: the same in integers, as in
//!   hardware: 6-bit channel LLRs and check messages, 8-bit posteriors, LLR step `<step>`
//!   (saturating), normalization rounded to the nearest integer.
//!
//! Output, one CSV row per `Eb/N0`: `decoder,n,k,crc,ebn0,words,errors,undetected,false_reject,
//! wer,mean_iters`.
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

fn seed(tag: u64, db: f64, thread: usize) -> u64 {
    let mut z = 0x5A6E_0000_0000_0000 ^ tag.rotate_left(17) ^ ((db * 1000.0) as u64) << 8
        ^ thread as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

/// TS 38.212 gCRC16: D^16 + D^12 + D^5 + 1, zero initial state, bits in order.
fn crc16(bits: &[bool]) -> [bool; 16] {
    let mut r: u16 = 0;
    for &b in bits {
        let fb = ((r >> 15) & 1 != 0) ^ b;
        r <<= 1;
        if fb {
            r ^= 0x1021;
        }
    }
    std::array::from_fn(|i| (r >> (15 - i)) & 1 != 0)
}

struct Code {
    nn: usize,
    k: usize,
    checks: Vec<Vec<usize>>,
    punct: Vec<bool>,
    /// For each parity column (in `parity_cols` order), the info bits it is the XOR of.
    parity_cols: Vec<usize>,
    parity_rows: Vec<Vec<u64>>,
}

impl Code {
    fn load(dir: &str, n: usize, k: usize) -> Code {
        let stem = format!("{dir}/nr_{n}_{k}");
        let alist = std::fs::read_to_string(format!("{stem}.alist"))
            .unwrap_or_else(|_| panic!("missing {stem}.alist: run scripts/nr_ldpc.py {n} {k}"));
        let mut lines = alist.lines();
        let nums = |l: Option<&str>| -> Vec<usize> {
            l.unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect()
        };
        let head = nums(lines.next());
        let (nn, m) = (head[0], head[1]);
        lines.next(); // max degrees
        lines.next(); // column degrees
        lines.next(); // row degrees
        for _ in 0..nn {
            lines.next(); // column lists
        }
        let checks: Vec<Vec<usize>> = (0..m)
            .map(|_| nums(lines.next()).into_iter().filter(|&x| x > 0).map(|x| x - 1).collect())
            .collect();
        let mut punct = vec![false; nn];
        for x in std::fs::read_to_string(format!("{stem}.punct")).unwrap().split_whitespace() {
            punct[x.parse::<usize>().unwrap()] = true;
        }
        // Gauss-Jordan over the parity columns k..nn: each pivot row then holds one parity bit
        // plus the info bits that determine it.
        let words = nn.div_ceil(64);
        let mut rows: Vec<Vec<u64>> = checks
            .iter()
            .map(|c| {
                let mut r = vec![0u64; words];
                for &b in c {
                    r[b / 64] ^= 1 << (b % 64);
                }
                r
            })
            .collect();
        let mut pivots = Vec::new();
        let mut next = 0;
        for col in k..nn {
            let Some(p) = (next..rows.len()).find(|&r| rows[r][col / 64] >> (col % 64) & 1 != 0)
            else {
                continue;
            };
            rows.swap(next, p);
            let pivot = rows[next].clone();
            for (r, row) in rows.iter_mut().enumerate() {
                if r != next && row[col / 64] >> (col % 64) & 1 != 0 {
                    for (a, b) in row.iter_mut().zip(&pivot) {
                        *a ^= b;
                    }
                }
            }
            pivots.push(col);
            next += 1;
        }
        assert_eq!(pivots.len(), nn - k, "parity columns are not independent");
        let kw = k.div_ceil(64);
        let parity_rows = rows[..pivots.len()]
            .iter()
            .map(|r| {
                let mut info = vec![0u64; kw];
                for b in 0..k {
                    if r[b / 64] >> (b % 64) & 1 != 0 {
                        info[b / 64] |= 1 << (b % 64);
                    }
                }
                info
            })
            .collect();
        Code { nn, k, checks, punct, parity_cols: pivots, parity_rows }
    }

    fn encode(&self, info: &[bool], out: &mut [bool]) {
        let mut w = vec![0u64; self.k.div_ceil(64)];
        for (i, &b) in info.iter().enumerate() {
            out[i] = b;
            if b {
                w[i / 64] |= 1 << (i % 64);
            }
        }
        for (&col, row) in self.parity_cols.iter().zip(&self.parity_rows) {
            let ones: u32 = row.iter().zip(&w).map(|(a, b)| (a & b).count_ones()).sum();
            out[col] = ones & 1 == 1;
        }
    }

    fn syndrome_ok(&self, hard: &[bool]) -> bool {
        self.checks.iter().all(|c| !c.iter().fold(false, |a, &v| a ^ hard[v]))
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Spa,
    Nms(f32),
    Oms(f32),
    Nmsq(f32, f32),
    Omsq(f32, f32),
}

fn parse_decoder(s: &str) -> (Kind, usize) {
    let p: Vec<&str> = s.split(':').collect();
    let f = |i: usize| -> f32 { p[i].parse().unwrap() };
    let it = |i: usize| -> usize { p[i].parse().unwrap() };
    match p[0] {
        "spa" => (Kind::Spa, it(1)),
        "nms" => (Kind::Nms(f(1)), it(2)),
        "oms" => (Kind::Oms(f(1)), it(2)),
        "nmsq" => (Kind::Nmsq(f(1), f(3)), it(2)),
        "omsq" => (Kind::Omsq(f(1), f(3)), it(2)),
        _ => panic!("unknown decoder {s}"),
    }
}

/// `ln((1 + e^-|a|... ))`-free box-plus helper: phi(x) = -ln(tanh(x / 2)), its own inverse.
fn phi(x: f32) -> f32 {
    let x = x.clamp(1e-6, 30.0);
    -((x * 0.5).tanh()).ln()
}

/// Decode in place: `llr` (log P(0)/P(1)) in, hard decisions out. Returns iterations used.
fn decode(code: &Code, kind: Kind, iters: usize, llr: &[f32], hard: &mut [bool]) -> usize {
    match kind {
        Kind::Nmsq(_, step) | Kind::Omsq(_, step) => return decode_q(code, kind, iters, llr, step, hard),
        _ => {}
    }
    let mut post: Vec<f32> = llr.to_vec();
    let mut msgs: Vec<Vec<f32>> = code.checks.iter().map(|c| vec![0.0; c.len()]).collect();
    let mut q = Vec::new();
    for it in 1..=iters {
        for (c, r) in code.checks.iter().zip(msgs.iter_mut()) {
            q.clear();
            q.extend(c.iter().zip(r.iter()).map(|(&v, &m)| post[v] - m));
            let sign = q.iter().fold(false, |s, &x| s ^ (x < 0.0));
            match kind {
                Kind::Spa => {
                    let total: f32 = q.iter().map(|x| phi(x.abs())).sum();
                    for (j, (&v, m)) in c.iter().zip(r.iter_mut()).enumerate() {
                        let mag = phi((total - phi(q[j].abs())).max(1e-6));
                        *m = if sign ^ (q[j] < 0.0) { -mag } else { mag };
                        post[v] = q[j] + *m;
                    }
                }
                _ => {
                    let (mut m1, mut m2, mut i1) = (f32::MAX, f32::MAX, 0);
                    for (j, x) in q.iter().enumerate() {
                        let a = x.abs();
                        if a < m1 {
                            (m2, m1, i1) = (m1, a, j);
                        } else if a < m2 {
                            m2 = a;
                        }
                    }
                    let shape = |x: f32| match kind {
                        Kind::Nms(a) => a * x,
                        Kind::Oms(b) => (x - b).max(0.0),
                        _ => unreachable!(),
                    };
                    let (o1, o2) = (shape(m1), shape(m2));
                    for (j, (&v, m)) in c.iter().zip(r.iter_mut()).enumerate() {
                        let mag = if j == i1 { o2 } else { o1 };
                        *m = if sign ^ (q[j] < 0.0) { -mag } else { mag };
                        post[v] = q[j] + *m;
                    }
                }
            }
        }
        for (h, &p) in hard.iter_mut().zip(&post) {
            *h = p < 0.0;
        }
        if code.syndrome_ok(hard) {
            return it;
        }
    }
    iters
}

/// Integer layered min-sum: 6-bit channel and check messages, 8-bit posteriors, saturating.
fn decode_q(code: &Code, kind: Kind, iters: usize, llr: &[f32], step: f32, hard: &mut [bool]) -> usize {
    const MSG: i32 = 31; // 6-bit signed
    const POST: i32 = 127; // 8-bit signed
    let mut post: Vec<i32> =
        llr.iter().map(|&x| ((x / step).round() as i32).clamp(-MSG, MSG)).collect();
    let mut msgs: Vec<Vec<i32>> = code.checks.iter().map(|c| vec![0; c.len()]).collect();
    // alpha as a fraction of 16, offset in steps
    let (num, off) = match kind {
        Kind::Nmsq(a, _) => ((a * 16.0).round() as i32, 0),
        Kind::Omsq(b, _) => (16, (b / step).round() as i32),
        _ => unreachable!(),
    };
    let mut q = Vec::new();
    for it in 1..=iters {
        for (c, r) in code.checks.iter().zip(msgs.iter_mut()) {
            q.clear();
            q.extend(c.iter().zip(r.iter()).map(|(&v, &m)| (post[v] - m).clamp(-POST, POST)));
            let sign = q.iter().fold(false, |s, &x| s ^ (x < 0));
            let (mut m1, mut m2, mut i1) = (i32::MAX, i32::MAX, 0);
            for (j, x) in q.iter().enumerate() {
                let a = x.abs();
                if a < m1 {
                    (m2, m1, i1) = (m1, a, j);
                } else if a < m2 {
                    m2 = a;
                }
            }
            let shape = |x: i32| (((x * num + 8) >> 4) - off).clamp(0, MSG);
            let (o1, o2) = (shape(m1), shape(m2));
            for (j, (&v, m)) in c.iter().zip(r.iter_mut()).enumerate() {
                let mag = if j == i1 { o2 } else { o1 };
                *m = if sign ^ (q[j] < 0) { -mag } else { mag };
                post[v] = (q[j] + *m).clamp(-POST, POST);
            }
        }
        for (h, &p) in hard.iter_mut().zip(&post) {
            *h = p < 0;
        }
        if code.syndrome_ok(hard) {
            return it;
        }
    }
    iters
}

fn main() {
    let usage = "usage: nr_ldpc_check <n> <payload> <crc 0|16> <decoder> <dbs> [max_words] [max_errs] [dir]";
    let args: Vec<String> = std::env::args().skip(1).collect();
    assert!(args.len() >= 5, "{usage}");
    let n: usize = args[0].parse().unwrap();
    let payload: usize = args[1].parse().unwrap();
    let crc: usize = args[2].parse().unwrap();
    assert!(crc == 0 || crc == 16, "{usage}");
    let dec_name = args[3].clone();
    let (kind, iters) = parse_decoder(&dec_name);
    let dbs: Vec<f64> = args[4].split(',').map(|s| s.parse().unwrap()).collect();
    let max_words: u64 = args.get(5).map_or(10_000_000, |s| s.parse().unwrap());
    let max_errs: u64 = args.get(6).map_or(100, |s| s.parse().unwrap());
    let dir = args.get(7).map_or("target/nr_ldpc", |s| s.as_str());
    let k = payload + crc;
    let code = Code::load(dir, n, k);
    assert_eq!(code.nn - code.punct.iter().filter(|&&p| p).count(), n);

    // Self-check: random codewords satisfy every parity check, and the CRC catches one flip.
    {
        let mut rng = Rng(12345);
        let mut cw = vec![false; code.nn];
        for _ in 0..20 {
            let info: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
            code.encode(&info, &mut cw);
            assert!(code.syndrome_ok(&cw), "encoder produced a non-codeword");
        }
        let bits: Vec<bool> = (0..40).map(|_| rng.next() & 1 == 1).collect();
        let mut flipped = bits.clone();
        flipped[7] ^= true;
        assert_ne!(crc16(&bits), crc16(&flipped));
    }

    let threads = std::thread::available_parallelism().map_or(1, |p| p.get()).min(8);
    let tag = (n as u64) << 32 ^ (k as u64) << 16 ^ dec_name.bytes().fold(0u64, |h, b| h.wrapping_mul(31) ^ b as u64);
    println!("decoder,n,k,crc,ebn0,words,errors,undetected,false_reject,wer,mean_iters");
    for db in dbs {
        let rate = payload as f64 / n as f64;
        let sigma = (1.0 / (2.0 * rate * 10f64.powf(db / 10.0))).sqrt();
        let (words, errors, undetected, false_rej) =
            (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
        let iter_sum = Mutex::new(0u64);
        std::thread::scope(|s| {
            for t in 0..threads {
                let (code, words, errors, undetected, false_rej, iter_sum) =
                    (&code, &words, &errors, &undetected, &false_rej, &iter_sum);
                s.spawn(move || {
                    let mut rng = Rng(seed(tag, db, t));
                    let (mut info, mut cw) = (vec![false; k], vec![false; code.nn]);
                    let (mut llr, mut hard) = (vec![0f32; code.nn], vec![false; code.nn]);
                    let mut local_iters = 0u64;
                    while errors.load(Relaxed) < max_errs && words.fetch_add(1, Relaxed) < max_words {
                        for b in info.iter_mut().take(payload) {
                            *b = rng.next() & 1 == 1;
                        }
                        if crc > 0 {
                            let c = crc16(&info[..payload]);
                            info[payload..].copy_from_slice(&c);
                        }
                        code.encode(&info, &mut cw);
                        for v in 0..code.nn {
                            llr[v] = if code.punct[v] {
                                0.0
                            } else {
                                let y = if cw[v] { -1.0 } else { 1.0 } + sigma * rng.gaussian();
                                (2.0 * y / (sigma * sigma)) as f32
                            };
                        }
                        local_iters += decode(code, kind, iters, &llr, &mut hard) as u64;
                        let wrong = (0..payload).any(|i| hard[i] != cw[i]);
                        let accepted = if crc > 0 {
                            crc16(&hard[..payload])[..] == hard[payload..k]
                        } else {
                            code.syndrome_ok(&hard)
                        };
                        if wrong {
                            errors.fetch_add(1, Relaxed);
                            if accepted {
                                undetected.fetch_add(1, Relaxed);
                            }
                        } else if !accepted {
                            false_rej.fetch_add(1, Relaxed);
                        }
                    }
                    *iter_sum.lock().unwrap() += local_iters;
                });
            }
        });
        let words = words.load(Relaxed).min(max_words);
        let errors = errors.load(Relaxed);
        println!(
            "{dec_name},{n},{payload},{crc},{db},{words},{errors},{},{},{:.3e},{:.2}",
            undetected.load(Relaxed),
            false_rej.load(Relaxed),
            errors as f64 / words as f64,
            *iter_sum.lock().unwrap() as f64 / words as f64,
        );
    }
}
