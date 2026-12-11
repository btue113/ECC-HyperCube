//! High-count WER, tail latency, pure-noise, and scale-mismatch verification
//! using only the public `EgCyclic` soft-decoding API.

use ecc_hypercube::EgCyclic;
use std::time::Instant;

const MAX_WORDS: usize = 64;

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

fn sigma_for_ebn0(db: f64, n: usize, k: usize) -> f64 {
    (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt()
}

fn seed_for(tag: u64, n: usize, db: f64) -> u64 {
    let mut z = tag ^ ((n as u64) << 32) ^ (((db * 1000.0).round() as i64 as u64) << 8);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

fn gen_block(
    eg: &EgCyclic,
    sigma: f64,
    mult: f64,
    noise_only: bool,
    rng: &mut Rng,
    cw_w: &mut [u64; MAX_WORDS],
    llrs: &mut [f32],
) {
    let n = eg.codeword_len();
    let w = eg.words_len();
    let mw = eg.message_words_len();
    if !noise_only {
        let mut msg_w = [0u64; MAX_WORDS];
        for slot in &mut msg_w[..mw] {
            *slot = rng.next();
        }
        let top_k = eg.message_len() & 63;
        if top_k != 0 {
            msg_w[mw - 1] &= (1u64 << top_k) - 1;
        }
        eg.encode_packed(&msg_w[..mw], &mut cw_w[..w]).unwrap();
    } else {
        cw_w[..w].fill(0);
    }
    let scale = (2.0 / (sigma * sigma)) * mult;
    for (c, dst) in llrs[..n].iter_mut().enumerate() {
        let sig = if noise_only {
            0.0
        } else if ((cw_w[c >> 6] >> (c & 63)) & 1) != 0 {
            1.0
        } else {
            -1.0
        };
        *dst = (scale * (sig + sigma * rng.gaussian())) as f32;
    }
}

fn eval_curve(eg: &EgCyclic, dbs: &[f64], max_blocks: usize, stop_errs: usize) {
    let n = eg.codeword_len();
    let k = eg.message_len();
    let w = eg.words_len();
    let mut cw_w = [0u64; MAX_WORDS];
    let mut out_w = [0u64; MAX_WORDS];
    let mut llrs = vec![0.0f32; n];
    let mut sc20 = eg.soft_scratch();
    let mut sc50 = eg.soft_scratch();

    for &db in dbs {
        let sigma = sigma_for_ebn0(db, n, k);
        let mut rng = Rng(seed_for(0x50F7_E600, n, db));

        let (mut b20, mut e20, mut u20, mut it20, mut us20, mut done20) =
            (0usize, 0usize, 0usize, 0usize, 0.0f64, false);
        let (mut b50, mut e50, mut u50, mut it50, mut us50, mut done50) =
            (0usize, 0usize, 0usize, 0usize, 0.0f64, false);

        for _ in 0..max_blocks {
            if done20 && done50 {
                break;
            }
            gen_block(eg, sigma, 1.0, false, &mut rng, &mut cw_w, &mut llrs);

            if !done20 {
                let t0 = Instant::now();
                let d = eg.decode_soft_into(&llrs, 20, &mut sc20, &mut out_w[..w]).unwrap();
                us20 += t0.elapsed().as_secs_f64() * 1e6;
                b20 += 1;
                it20 += d.iters;
                if !d.converged || out_w[..w] != cw_w[..w] {
                    e20 += 1;
                    if d.converged {
                        u20 += 1;
                    }
                    if e20 >= stop_errs && b20 >= 200 {
                        done20 = true;
                    }
                }
            }

            if !done50 {
                let t0 = Instant::now();
                let d = eg.decode_soft_into(&llrs, 50, &mut sc50, &mut out_w[..w]).unwrap();
                us50 += t0.elapsed().as_secs_f64() * 1e6;
                b50 += 1;
                it50 += d.iters;
                if !d.converged || out_w[..w] != cw_w[..w] {
                    e50 += 1;
                    if d.converged {
                        u50 += 1;
                    }
                    if e50 >= stop_errs && b50 >= 200 {
                        done50 = true;
                    }
                }
            }
        }

        println!(
            "({n},{k}),{db:.2},20,{b20},{e20},{u20},{:.4e},{:.2},{:.2}",
            e20 as f64 / b20 as f64,
            it20 as f64 / b20 as f64,
            us20 / b20 as f64
        );
        println!(
            "({n},{k}),{db:.2},50,{b50},{e50},{u50},{:.4e},{:.2},{:.2}",
            e50 as f64 / b50 as f64,
            it50 as f64 / b50 as f64,
            us50 / b50 as f64
        );
    }
}

struct Stats {
    mean: f64,
    p99: f64,
    p999: f64,
    max: f64,
}

fn summarize(mut v: Vec<f64>) -> Stats {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |q: f64| v[((v.len() as f64 - 1.0) * q).round() as usize];
    Stats {
        mean: v.iter().sum::<f64>() / v.len() as f64,
        p99: at(0.99),
        p999: at(0.999),
        max: at(1.0),
    }
}

fn eval_realtime(eg: &EgCyclic, db: f64, max_iters: usize, sig_blocks: usize, noise_blocks: usize) {
    let n = eg.codeword_len();
    let k = eg.message_len();
    let w = eg.words_len();
    let sigma = sigma_for_ebn0(db, n, k);
    let mut sc = eg.soft_scratch();
    let mut cw_w = [0u64; MAX_WORDS];
    let mut out_w = [0u64; MAX_WORDS];
    let mut llrs = vec![0.0f32; n];

    let mut best_s: Option<Stats> = None;
    let mut best_n: Option<Stats> = None;
    let (mut errs, mut und, mut noise_acc) = (0usize, 0usize, 0usize);

    for rep in 0..3 {
        let mut rng = Rng(seed_for(0x9E37_79B9, n, db));
        for _ in 0..20 {
            gen_block(eg, sigma, 1.0, false, &mut rng, &mut cw_w, &mut llrs);
            let _ = eg.decode_soft_into(&llrs, max_iters, &mut sc, &mut out_w[..w]).unwrap();
        }
        let mut sv = Vec::with_capacity(sig_blocks);
        for _ in 0..sig_blocks {
            gen_block(eg, sigma, 1.0, false, &mut rng, &mut cw_w, &mut llrs);
            let t0 = Instant::now();
            let d = eg.decode_soft_into(&llrs, max_iters, &mut sc, &mut out_w[..w]).unwrap();
            sv.push(t0.elapsed().as_secs_f64() * 1e6);
            if rep == 0 && (!d.converged || out_w[..w] != cw_w[..w]) {
                errs += 1;
                if d.converged {
                    und += 1;
                }
            }
        }
        let st = summarize(sv);
        best_s = Some(match best_s {
            None => st,
            Some(p) => Stats {
                mean: p.mean.min(st.mean),
                p99: p.p99.min(st.p99),
                p999: p.p999.min(st.p999),
                max: p.max.min(st.max),
            },
        });

        let mut nv = Vec::with_capacity(noise_blocks);
        for _ in 0..noise_blocks {
            gen_block(eg, sigma, 1.0, true, &mut rng, &mut cw_w, &mut llrs);
            let t0 = Instant::now();
            let d = eg.decode_soft_into(&llrs, max_iters, &mut sc, &mut out_w[..w]).unwrap();
            nv.push(t0.elapsed().as_secs_f64() * 1e6);
            if rep == 0 && d.converged {
                noise_acc += 1;
            }
        }
        let nt = summarize(nv);
        best_n = Some(match best_n {
            None => nt,
            Some(p) => Stats {
                mean: p.mean.min(nt.mean),
                p99: p.p99.min(nt.p99),
                p999: p.p999.min(nt.p999),
                max: p.max.min(nt.max),
            },
        });
    }
    let ss = best_s.unwrap();
    let ns = best_n.unwrap();
    println!(
        "({n},{k}),{db:.2},{max_iters},{sig_blocks},{errs},{und},{noise_blocks},{noise_acc},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}",
        ss.mean, ss.p99, ss.p999, ss.max, ns.mean, ns.p99, ns.p999, ns.max
    );
}

fn eval_mismatch(eg: &EgCyclic, db: f64, blocks: usize) {
    let n = eg.codeword_len();
    let k = eg.message_len();
    let w = eg.words_len();
    let sigma = sigma_for_ebn0(db, n, k);
    let mut sc = eg.soft_scratch();
    let mut cw_w = [0u64; MAX_WORDS];
    let mut out_w = [0u64; MAX_WORDS];
    let mut llrs = vec![0.0f32; n];

    for &(delta, mult) in &[(-6.0f64, 10f64.powf(0.6)), (0.0, 1.0), (6.0, 10f64.powf(-0.6))] {
        let mut rng = Rng(seed_for(0x5CA1_E000, n, db));
        let (mut errs, mut und) = (0usize, 0usize);
        for _ in 0..blocks {
            gen_block(eg, sigma, mult, false, &mut rng, &mut cw_w, &mut llrs);
            let d = eg.decode_soft_into(&llrs, 20, &mut sc, &mut out_w[..w]).unwrap();
            if !d.converged || out_w[..w] != cw_w[..w] {
                errs += 1;
                if d.converged {
                    und += 1;
                }
            }
        }
        println!(
            "({n},{k}),{db:.2},{delta:+.1},{blocks},{errs},{und},{:.4e}",
            errs as f64 / blocks as f64
        );
    }
}

fn main() {
    let eg4 = EgCyclic::new(4).unwrap();
    let eg5 = EgCyclic::new(5).unwrap();
    let eg6 = EgCyclic::new(6).unwrap();

    println!("# High-count WER curves (public API: decode_soft_into):");
    println!("code,ebn0,max_iters,blocks,errors,undetected,wer,avg_iter,mean_us");
    eval_curve(&eg4, &[3.0, 3.25, 3.5, 3.75, 4.0], 100_000, 100);
    eval_curve(&eg5, &[2.75, 3.0, 3.25, 3.5, 3.75], 50_000, 100);
    eval_curve(&eg6, &[3.5, 3.75, 4.0], 500, 100);

    println!("\n# Realtime timing & pure noise (best of 3 repeats):");
    println!("code,ebn0,max_iters,sig_blocks,errs,und,noise_blocks,noise_acc,sig_mean_us,sig_p99_us,sig_p999_us,sig_max_us,noise_mean_us,noise_p99_us,noise_p999_us,noise_max_us");
    eval_realtime(&eg4, 3.65, 20, 2_000, 1_000);
    eval_realtime(&eg4, 3.65, 50, 2_000, 1_000);
    eval_realtime(&eg5, 3.50, 20, 1_000, 500);
    eval_realtime(&eg5, 3.50, 50, 1_000, 500);
    eval_realtime(&eg6, 3.85, 20, 200, 100);
    eval_realtime(&eg6, 3.85, 50, 200, 100);

    println!("\n# +/-6 dB LLR scale mismatch:");
    println!("code,ebn0,delta_db,blocks,errors,undetected,wer");
    eval_mismatch(&eg4, 3.50, 5_000);
    eval_mismatch(&eg5, 3.00, 2_000);
}
