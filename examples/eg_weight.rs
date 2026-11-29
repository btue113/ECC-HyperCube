//! Failure rate of `EgCyclic::decode_packed` by error weight (Xiao & Banihashemi 2007 style).
//!
//! ```text
//! cargo run --release --example eg_weight -- <s> <w_from> <w_to> [max_samples] [target_fails]
//! ```
//! For each weight w, decodes random weight-w error patterns until `target_fails` failures or
//! `max_samples` patterns, and prints f(w) = P(decode fails | w errors), split into detected
//! (`converged = false`) and undetected (wrong codeword accepted). The decoder works on syndromes,
//! so a pattern on the all-zero codeword stands for every codeword (checked on random codewords first).
//! WER on the BSC is then sum_w C(n, w) p^w (1 - p)^(n - w) f(w).
use ecc_hypercube::EgCyclic;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

fn random_pattern(rng: &mut Rng, n: usize, w: usize, out: &mut [u64]) {
    out.fill(0);
    let mut placed = 0;
    while placed < w {
        let i = (rng.next() % n as u64) as usize;
        let bit = 1u64 << (i & 63);
        if out[i >> 6] & bit == 0 {
            out[i >> 6] |= bit;
            placed += 1;
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let s: u32 = a[1].parse().unwrap();
    let (w0, w1): (usize, usize) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let max_samples: u64 = a.get(4).map_or(10_000_000, |v| v.parse().unwrap());
    let target_fails: u64 = a.get(5).map_or(200, |v| v.parse().unwrap());
    let code = EgCyclic::new(s).unwrap();
    let (n, words, mw) = (code.codeword_len(), code.words_len(), code.message_words_len());

    // Linearity check: decoding c + e must give c + decode(e).
    let mut rng = Rng(0xC0FFEE);
    let (mut msg, mut c, mut rx, mut e) = (vec![0u64; mw], vec![0u64; words], vec![0u64; words], vec![0u64; words]);
    for trial in 0..2000 {
        for m in msg.iter_mut() { *m = rng.next(); }
        code.encode_packed(&msg, &mut c).unwrap();
        let w = (code.guaranteed_flips() + 1 + trial % (2 * code.guaranteed_flips())).min(n / 8);
        random_pattern(&mut rng, n, w, &mut e);
        for i in 0..words { rx[i] = c[i] ^ e[i]; }
        let d1 = code.decode_packed(&mut rx).unwrap();
        let d2 = code.decode_packed(&mut e).unwrap();
        assert_eq!(d1.converged, d2.converged, "linearity: converged differs");
        if d1.converged { for i in 0..words { assert_eq!(rx[i] ^ c[i], e[i], "linearity: codeword differs"); } }
    }
    eprintln!("s={s} (n={n}): guaranteed {} flips; linearity check passed on 2000 random codewords", code.guaranteed_flips());

    for w in w0..=w1 {
        let (samples, det, und) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
        std::thread::scope(|sc| for t in 0..8u64 {
            let (code, samples, det, und) = (&code, &samples, &det, &und);
            sc.spawn(move || {
                let mut rng = Rng(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(t + 1 + 64 * w as u64) | 1);
                let mut e = vec![0u64; words];
                while samples.load(Relaxed) < max_samples && det.load(Relaxed) + und.load(Relaxed) < target_fails {
                    for _ in 0..256 {
                        random_pattern(&mut rng, n, w, &mut e);
                        let d = code.decode_packed(&mut e).unwrap();
                        if !d.converged { det.fetch_add(1, Relaxed); }
                        else if e.iter().any(|&x| x != 0) { und.fetch_add(1, Relaxed); }
                    }
                    samples.fetch_add(256, Relaxed);
                }
            });
        });
        let (ns, nd, nu) = (samples.load(Relaxed), det.load(Relaxed), und.load(Relaxed));
        println!("{s},{n},{w},{ns},{nd},{nu}");
    }
}
