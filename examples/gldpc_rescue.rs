//! Replay `HypercubeGldpc` floor failures (saved by `gldpc_traps`) through post-processing of the
//! unconverged block, to see which failures it rescues and whether any turn into silent errors.
//!
//! ```sh
//! cargo run --release --example gldpc_rescue -- <n> <llr_file> <method> [iters]
//! cargo run --release --example gldpc_rescue -- <n> noise:<db>:<blocks> <method> [iters]
//! ```
//!
//! Every block in `llr_file` was sent as the all-zero codeword and failed plain BP (50 iterations).
//! The method runs only on blocks plain BP does not converge on, so over the original stream the
//! WER with it is `(blocks it does not fix) / words`. The `noise:` form decodes pure noise at the
//! LLR scale of Eb/N0 `db` instead and counts how many blocks come out as codewords.
//!
//! Methods, each a sequence of re-decodes of modified channel LLRs (`iters` each, default 50),
//! stopping at the first that converges. "Flagged" bits are the bits of every component that the
//! failed decision leaves unsatisfied:
//! - `erase:<rounds>`: set the flagged LLRs to 0 and re-decode, up to `rounds` times (flags
//!   recomputed from each failed attempt, erasures accumulate).
//! - `scale:<f>:<rounds>`: multiply the flagged LLRs by `f` instead.
//! - `lib:<m>`: `HypercubeGldpc::decode_with_rescue_into_scratch` with `m` attempts (the library
//!   version of `chase`; its re-decode count is estimated from the half-iterations).
//! - `chase2:<m>`: like `chase`, but bits in two unsatisfied components come first.
//! - `chase:<m>`: one re-decode per flagged bit among the `m` with the smallest |LLR|, with that
//!   bit's LLR pinned to the opposite of the failed decision.
//!
//! Output: one CSV row
//! `method,blocks,fixed,still_failed,wrong_codeword,mean_redecodes,max_redecodes,max_us,mean_us`.
use ecc_hypercube::{GldpcRate, GldpcScratch, HypercubeGldpc};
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

/// Bits of every component left unsatisfied by the decision in `scratch`.
fn flagged(code: &HypercubeGldpc, scratch: &GldpcScratch) -> Vec<usize> {
    let count = unsatisfied_count(code, scratch);
    (0..code.codeword_len()).filter(|&i| count[i] > 0).collect()
}

/// For every bit, how many of its two components the decision in `scratch` leaves unsatisfied.
fn unsatisfied_count(code: &HypercubeGldpc, scratch: &GldpcScratch) -> Vec<u8> {
    let n = code.codeword_len();
    let order = code.group_b_order();
    let mut flag = vec![0u8; n];
    for a in 0..n / 16 {
        let (mut par, mut x) = (0, 0);
        for s in 0..16 {
            if scratch.bit(a * 16 + s) {
                par ^= 1;
                x ^= s;
            }
        }
        if par != 0 || x != 0 {
            flag[a * 16..a * 16 + 16].iter_mut().for_each(|f| *f += 1);
        }
    }
    for b in 0..n / 32 {
        let (mut par, mut x) = (0, 0);
        for s in 0..32 {
            if scratch.bit(order[b * 32 + s]) {
                par ^= 1;
                x ^= s;
            }
        }
        if par != 0 || x != 0 {
            for s in 0..32 {
                flag[order[b * 32 + s]] += 1;
            }
        }
    }
    flag
}

enum Outcome {
    Fixed,
    Failed,
    Wrong,
}

fn rescue(
    code: &HypercubeGldpc,
    llrs: &[f32],
    method: &[&str],
    iters: usize,
    scratch: &mut GldpcScratch,
) -> (Outcome, usize) {
    let n = code.codeword_len();
    let outcome = |s: &GldpcScratch| {
        if s.any_bit_one() {
            Outcome::Wrong
        } else {
            Outcome::Fixed
        }
    };
    if method[0] == "lib" {
        let attempts: usize = method[1].parse().unwrap();
        let (h, conv) = code
            .decode_with_rescue_into_scratch(llrs, 50, attempts, iters, scratch)
            .unwrap();
        // re-decodes = attempts made; at most one plain decode of 50 iterations precedes them
        let re = h.saturating_sub(100).div_ceil(2 * iters).min(attempts);
        return (
            if conv {
                outcome(scratch)
            } else {
                Outcome::Failed
            },
            re,
        );
    }
    let (_, conv) = code.decode_into_scratch(llrs, 50, scratch).unwrap();
    if conv {
        return (outcome(scratch), 0);
    }
    let mut work = llrs.to_vec();
    let mut redecodes = 0;
    match method[0] {
        "erase" | "scale" => {
            let (f, rounds) = if method[0] == "erase" {
                (0.0f32, method[1].parse().unwrap())
            } else {
                (method[1].parse().unwrap(), method[2].parse().unwrap())
            };
            for _ in 0..rounds {
                for i in flagged(code, scratch) {
                    work[i] *= f;
                }
                redecodes += 1;
                let (_, conv) = code.decode_into_scratch(&work, iters, scratch).unwrap();
                if conv {
                    return (outcome(scratch), redecodes);
                }
            }
        }
        "chase" | "chase2" => {
            let m: usize = method[1].parse().unwrap();
            let decision: Vec<bool> = (0..n).map(|i| scratch.bit(i)).collect();
            let mut cand = flagged(code, scratch);
            cand.sort_by(|&a, &b| llrs[a].abs().total_cmp(&llrs[b].abs()));
            if method[0] == "chase2" {
                // bits in two unsatisfied components first, each class by |LLR|
                let count = unsatisfied_count(code, scratch);
                cand.sort_by_key(|&i| core::cmp::Reverse(count[i]));
            }
            cand.truncate(m);
            let pin = 4.0 * llrs.iter().map(|v| v.abs()).fold(0.0, f32::max);
            for i in cand {
                work.copy_from_slice(llrs);
                // decision 1 (true) -> pin towards 0 (negative LLR), and the other way round
                work[i] = if decision[i] { -pin } else { pin };
                redecodes += 1;
                let (_, conv) = code.decode_into_scratch(&work, iters, scratch).unwrap();
                if conv {
                    return (outcome(scratch), redecodes);
                }
            }
        }
        m => panic!("unknown method {m}"),
    }
    (Outcome::Failed, redecodes)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: gldpc_rescue <n> <llr_file|noise:db:blocks> <method> [iters]";
    let n: usize = args.first().expect(usage).parse().unwrap();
    let source = args.get(1).expect(usage);
    let method_str = args.get(2).expect(usage);
    let method: Vec<&str> = method_str.split(':').collect();
    let iters: usize = args.get(3).map_or(50, |s| s.parse().unwrap());
    let code = HypercubeGldpc::new(n, GldpcRate::Rate1_2).unwrap();
    let blocks: Vec<Vec<f32>> = if let Some(spec) = source.strip_prefix("noise:") {
        let mut p = spec.split(':');
        let db: f64 = p.next().unwrap().parse().unwrap();
        let count: usize = p.next().unwrap().parse().unwrap();
        let k = code.message_len();
        let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt();
        let scale = 2.0 / (sigma * sigma);
        let mut rng = Rng(0x5EED_0000_0000_0001 ^ n as u64);
        (0..count)
            .map(|_| {
                (0..n)
                    .map(|_| (scale * sigma * rng.gaussian()) as f32)
                    .collect()
            })
            .collect()
    } else {
        let bytes = std::fs::read(source).unwrap();
        bytes
            .chunks_exact(4 * n)
            .map(|c| {
                c.chunks_exact(4)
                    .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                    .collect()
            })
            .collect()
    };
    let noise = source.starts_with("noise:");
    // RESCUE_BLOCKS=1: one `outcome redecodes` line per block on stderr, in file order
    let per_block = std::env::var_os("RESCUE_BLOCKS").is_some();
    let mut scratch = code.scratch();
    let (mut fixed, mut failed, mut wrong) = (0, 0, 0);
    let (mut total_re, mut max_re, mut max_us, mut sum_us) = (0usize, 0usize, 0f64, 0f64);
    for llrs in &blocks {
        let t = Instant::now();
        let (o, re) = rescue(&code, llrs, &method, iters, &mut scratch);
        if per_block {
            let tag = match o {
                Outcome::Fixed => "fixed",
                Outcome::Failed => "failed",
                Outcome::Wrong => "wrong",
            };
            eprintln!("{tag} {re}");
        }
        let us = t.elapsed().as_secs_f64() * 1e6;
        max_us = max_us.max(us);
        sum_us += us;
        total_re += re;
        max_re = max_re.max(re);
        match o {
            // on pure noise any codeword is an acceptance
            Outcome::Fixed | Outcome::Wrong if noise => wrong += 1,
            Outcome::Fixed => fixed += 1,
            Outcome::Failed => failed += 1,
            Outcome::Wrong => wrong += 1,
        }
    }
    println!(
        "{method_str}@{iters},{},{fixed},{failed},{wrong},{:.2},{max_re},{max_us:.0},{:.0}",
        blocks.len(),
        total_re as f64 / blocks.len().max(1) as f64,
        sum_us / blocks.len().max(1) as f64
    );
}
