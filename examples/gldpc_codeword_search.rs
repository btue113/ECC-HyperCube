//! Exhaustive branch-and-bound search for every `HypercubeGldpc` codeword of weight `<= W`
//! (proves `d_min > W` when none exist). Complements the subset-nullspace enumerator in
//! `gldpc_distance.rs`, whose cost grows with the number of A-cube subsets; this search grows
//! with the weight instead, so it reaches `W = 28` at `n = 2048`.
//!
//! ```sh
//! cargo run --release --example gldpc_codeword_search -- toy                 # self-test
//! cargo run --release --example gldpc_codeword_search -- 2048 1/2 28 [threads]
//! ```
//!
//! A word is a codeword iff, in every A-cube and every B-cube, the set of 1-bits has even size
//! and the XOR of their local coordinates is 0 (extended Hamming = `RM(m - 2, m)`). The search
//! starts from each bit in turn as the lowest bit of the support, repeatedly picks the open
//! component with the most chosen bits and adds subsets of its free bits until it holds a valid
//! local codeword, then closes it. The bound `need()` per open component (4 bits to reach
//! weight 4, 1 to fix odd parity, 2 to fix a nonzero XOR) summed over each side prunes.
//! Only connected supports are explored; a minimum-weight codeword is always connected.
use ecc_hypercube::{GldpcRate, HypercubeGldpc};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

struct Code {
    n: usize,
    nc: usize,
    comp_bits: Vec<Vec<usize>>,
    comp_of: Vec<[usize; 2]>,
    loc: Vec<[u32; 2]>,
    na: usize,
}

struct St {
    chosen: Vec<bool>,
    cnt: Vec<u32>,
    xr: Vec<u32>,
    closed: Vec<bool>,
    touched: Vec<usize>,
    w: usize,
    start: usize,
    nodes: u64,
    found: Vec<Vec<usize>>,
    sup: Vec<usize>,
}

impl St {
    fn new(c: &Code, start: usize) -> Self {
        Self {
            chosen: vec![false; c.n],
            cnt: vec![0; c.nc],
            xr: vec![0; c.nc],
            closed: vec![false; c.nc],
            touched: vec![],
            w: 0,
            start,
            nodes: 0,
            found: vec![],
            sup: vec![],
        }
    }
}

/// Fewest bits that must still be added to a component with `cnt` bits and coordinate XOR `xr`.
fn need(cnt: u32, xr: u32) -> usize {
    if cnt == 0 {
        0
    } else if cnt < 4 {
        (4 - cnt) as usize
    } else if cnt % 2 == 1 {
        1
    } else if xr != 0 {
        2
    } else {
        0
    }
}

/// Every added bit lands in one A-cube and one B-cube, so each side's total need is a bound.
fn lb(c: &Code, s: &St) -> usize {
    let (mut a, mut b) = (0, 0);
    for &t in &s.touched {
        if !s.closed[t] {
            let nd = need(s.cnt[t], s.xr[t]);
            if t < c.na {
                a += nd
            } else {
                b += nd
            }
        }
    }
    a.max(b)
}

fn add(c: &Code, s: &mut St, bit: usize) {
    s.chosen[bit] = true;
    s.w += 1;
    s.sup.push(bit);
    for side in 0..2 {
        let k = c.comp_of[bit][side];
        if s.cnt[k] == 0 {
            s.touched.push(k);
        }
        s.cnt[k] += 1;
        s.xr[k] ^= c.loc[bit][side];
    }
}

fn del(c: &Code, s: &mut St, bit: usize) {
    s.chosen[bit] = false;
    s.w -= 1;
    s.sup.pop();
    for side in (0..2).rev() {
        let k = c.comp_of[bit][side];
        s.cnt[k] -= 1;
        s.xr[k] ^= c.loc[bit][side];
        if s.cnt[k] == 0 {
            let p = s.touched.pop();
            debug_assert_eq!(p, Some(k));
        }
    }
}

fn search(c: &Code, s: &mut St, wmax: usize) {
    s.nodes += 1;
    if s.w + lb(c, s) > wmax {
        return;
    }
    // pick the open touched component with the largest count
    let mut pick = usize::MAX;
    let mut best = 0;
    for &t in &s.touched {
        if !s.closed[t] && s.cnt[t] > best {
            best = s.cnt[t];
            pick = t;
        }
    }
    if pick == usize::MAX {
        s.found.push(s.sup.clone());
        return;
    }
    let side = if pick < c.na { 0 } else { 1 };
    let free: Vec<usize> = c.comp_bits[pick]
        .iter()
        .copied()
        .filter(|&b| !s.chosen[b] && b >= s.start && !s.closed[c.comp_of[b][1 - side]])
        .collect();
    extend(c, s, wmax, pick, &free, 0);
}

/// Add bits of `free[from..]` to component `pick` until it holds a valid local codeword, then
/// close it and recurse.
fn extend(c: &Code, s: &mut St, wmax: usize, pick: usize, free: &[usize], from: usize) {
    let (cnt, xr) = (s.cnt[pick], s.xr[pick]);
    if s.w + lb(c, s) > wmax {
        return;
    }
    if cnt >= 4 && cnt % 2 == 0 && xr == 0 {
        s.closed[pick] = true;
        search(c, s, wmax);
        s.closed[pick] = false;
    }
    if s.w >= wmax || free.len() - from < need(cnt, xr) {
        return;
    }
    for i in from..free.len() {
        let b = free[i];
        add(c, s, b);
        extend(c, s, wmax, pick, free, i + 1);
        del(c, s, b);
    }
}

/// Self-test: random 64-bit toy codes with the same cube model, against brute force.
fn toy(seed: u64, bl: usize, wmax: usize) {
    let n = 64usize;
    let (na, nb) = (n / 16, n / bl);
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut rnd = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut perm: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = (rnd() % (i as u64 + 1)) as usize;
        perm.swap(i, j);
    }
    let mut comp_bits = vec![vec![]; na + nb];
    let mut comp_of = vec![[0usize; 2]; n];
    let mut loc = vec![[0u32; 2]; n];
    for i in 0..n {
        comp_bits[i / 16].push(i);
        comp_of[i][0] = i / 16;
        loc[i][0] = (i % 16) as u32;
    }
    for (j, &bit) in perm.iter().enumerate() {
        comp_bits[na + j / bl].push(bit);
        comp_of[bit][1] = na + j / bl;
        loc[bit][1] = (j % bl) as u32;
    }
    // parity-check rows: per cube, overall parity + one row per coordinate bit
    let mut rows: Vec<u64> = vec![];
    for k in 0..na + nb {
        let side = if k < na { 0 } else { 1 };
        let m = if side == 0 { 4 } else { bl.trailing_zeros() as usize };
        rows.push(comp_bits[k].iter().fold(0u64, |a, &b| a | 1 << b));
        for j in 0..m {
            rows.push(
                comp_bits[k]
                    .iter()
                    .filter(|&&b| (loc[b][side] >> j) & 1 == 1)
                    .fold(0u64, |a, &b| a | 1 << b),
            );
        }
    }
    // null space by elimination
    let mut piv: Vec<(usize, u64)> = vec![];
    for mut r in rows {
        for &(pc, pr) in &piv {
            if (r >> pc) & 1 == 1 {
                r ^= pr;
            }
        }
        if r != 0 {
            let pc = r.trailing_zeros() as usize;
            for q in piv.iter_mut() {
                if (q.1 >> pc) & 1 == 1 {
                    q.1 ^= r;
                }
            }
            piv.push((pc, r));
        }
    }
    let pivcols: Vec<usize> = piv.iter().map(|p| p.0).collect();
    let freec: Vec<usize> = (0..n).filter(|c| !pivcols.contains(c)).collect();
    let basis: Vec<u64> = freec
        .iter()
        .map(|&f| {
            let mut v = 1u64 << f;
            for &(pc, pr) in &piv {
                if (pr >> f) & 1 == 1 {
                    v |= 1 << pc;
                }
            }
            v
        })
        .collect();
    let k = basis.len();
    let mut hist = vec![0u64; n + 1];
    let mut w = 0u64;
    for g in 1u64..(1u64 << k) {
        w ^= basis[g.trailing_zeros() as usize];
        hist[w.count_ones() as usize] += 1;
    }
    let dmin = (1..=n).find(|&i| hist[i] > 0).unwrap();
    let c = Code { n, nc: na + nb, comp_bits, comp_of, loc, na };
    let mut dh = vec![0u64; n + 1];
    for start in 0..n {
        let mut s = St::new(&c, start);
        add(&c, &mut s, start);
        search(&c, &mut s, wmax);
        for f in &s.found {
            dh[f.len()] += 1;
        }
    }
    // below 2·d_min every codeword is connected, so the counts must match exactly
    let lim = wmax.min(2 * dmin - 1);
    let ok = (1..=lim).all(|i| hist[i] == dh[i]);
    println!(
        "toy seed={seed} B-size={bl} k={k} dmin={dmin} brute {:?} search {:?} -> {}",
        &hist[dmin..=lim],
        &dh[dmin..=lim],
        if ok { "MATCH" } else { "MISMATCH" }
    );
    assert!(ok);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("toy") {
        for seed in 1..=12 {
            toy(seed, 16, 14);
            toy(seed, 32, 14);
        }
        return;
    }
    let usage = "usage: gldpc_codeword_search <n> <3/8|1/2> <W> [threads] | toy";
    let n: usize = a.get(1).expect(usage).parse().unwrap();
    let rate = match a.get(2).expect(usage).as_str() {
        "3/8" => GldpcRate::Rate3_8,
        "1/2" => GldpcRate::Rate1_2,
        other => panic!("unknown rate {other}"),
    };
    let wmax: usize = a.get(3).expect(usage).parse().unwrap();
    let threads: usize = a.get(4).map_or_else(
        || std::thread::available_parallelism().map_or(1, |p| p.get()),
        |x| x.parse().unwrap(),
    );
    let code = HypercubeGldpc::new(n, rate).unwrap();
    let perm = code.group_b_order().to_vec();
    let bl = if rate == GldpcRate::Rate3_8 { 16 } else { 32 };
    let (na, nb) = (n / 16, n / bl);
    let mut comp_bits = vec![vec![]; na + nb];
    let mut comp_of = vec![[0usize; 2]; n];
    let mut loc = vec![[0u32; 2]; n];
    for i in 0..n {
        comp_bits[i / 16].push(i);
        comp_of[i][0] = i / 16;
        loc[i][0] = (i % 16) as u32;
    }
    let mut seen = vec![false; n];
    for (j, &bit) in perm.iter().enumerate() {
        assert!(!seen[bit]);
        seen[bit] = true;
        comp_bits[na + j / bl].push(bit);
        comp_of[bit][1] = na + j / bl;
        loc[bit][1] = (j % bl) as u32;
    }
    // structural check: every (A-cube, B-cube) pair shares at most one bit
    let mut maxshare = 0;
    for b in 0..nb {
        let mut cntv = vec![0; na];
        for &bit in &comp_bits[na + b] {
            cntv[bit / 16] += 1;
        }
        maxshare = maxshare.max(*cntv.iter().max().unwrap());
    }
    println!(
        "({n},{}) A-cubes={na} B-cubes={nb} (size {bl}); max bits shared by an A-cube and a B-cube = {maxshare}",
        code.message_len()
    );
    let c = Arc::new(Code { n, nc: na + nb, comp_bits, comp_of, loc, na });
    // sanity: the search's codeword test agrees with the crate on random codewords
    {
        let k = code.message_len();
        let mut x = 88_172_645_463_325_252u64;
        for _ in 0..200 {
            let msg: Vec<bool> = (0..k)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    x & 1 == 1
                })
                .collect();
            let cw = code.encode(&msg).unwrap();
            let mut cnt = vec![0u32; c.nc];
            let mut xr = vec![0u32; c.nc];
            for i in 0..n {
                if cw[i] {
                    for sd in 0..2 {
                        cnt[c.comp_of[i][sd]] += 1;
                        xr[c.comp_of[i][sd]] ^= c.loc[i][sd];
                    }
                }
            }
            assert!(
                cnt.iter().zip(&xr).all(|(&q, &z)| q % 2 == 0 && z == 0),
                "model mismatch"
            );
        }
    }
    let next = Arc::new(AtomicUsize::new(0));
    let nodes = Arc::new(AtomicU64::new(0));
    let found = Arc::new(Mutex::new(Vec::<Vec<usize>>::new()));
    let t0 = std::time::Instant::now();
    let hs: Vec<_> = (0..threads)
        .map(|_| {
            let (c, next, nodes, found) = (c.clone(), next.clone(), nodes.clone(), found.clone());
            std::thread::spawn(move || loop {
                let start = next.fetch_add(1, Relaxed);
                if start >= c.n {
                    break;
                }
                let mut s = St::new(&c, start);
                add(&c, &mut s, start);
                search(&c, &mut s, wmax);
                nodes.fetch_add(s.nodes, Relaxed);
                if !s.found.is_empty() {
                    found.lock().unwrap().extend(s.found);
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    let f = found.lock().unwrap();
    let mut hist = std::collections::BTreeMap::new();
    for v in f.iter() {
        // verify each with the crate
        let mut bits = vec![false; n];
        for &b in v {
            bits[b] = true;
        }
        assert!(code.is_valid_codeword(&bits));
        *hist.entry(v.len()).or_insert(0u64) += 1;
    }
    println!(
        "  searched all codewords of weight <= {wmax}: found {} ({:?}); nodes={} time={:.1}s",
        f.len(),
        hist,
        nodes.load(Relaxed),
        t0.elapsed().as_secs_f64()
    );
    if let Some(v) = f.iter().min_by_key(|v| v.len()) {
        let mut v = v.clone();
        v.sort();
        println!("  example min-weight support: {:?}", v);
    }
}
