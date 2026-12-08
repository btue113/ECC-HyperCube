//! Minimum-distance proof and exact subset-nullspace codeword enumerator for `HypercubeGldpc`.
//!
//! ```sh
//! cargo run --release --example gldpc_distance -- prove24
//! cargo run --release --example gldpc_distance -- selftest
//! cargo run --release --example gldpc_distance -- search 3/8 256 30
//! ```
//!
//! - `prove24`: verifies Tanner graph simplicity (Theorem 1 prerequisites) and exhaustively
//!   eliminates weight-16 (`K_{4,4}`) and weight-20 (`K_{5,5} \ M_5`) codewords across all
//!   seven standard `(n, rate)` configurations, proving `d_min >= 24` (and even).
//! - `selftest`: validates the exact `RM(2, 4)`-basis subset-nullspace enumerator against
//!   exhaustive `2^k` brute-force enumeration: `n = 32` two-sided `RM(2, 4)` and
//!   `RM(2, 4) × RM(3, 5)` codes at every weight, and random `n = 64` `RM(2, 4)` codes with four
//!   A-cubes, where the search spans many A-cube subsets.
//! - `search <3/8|1/2> <n> <max_weight> [codeword_file]`: parallel exact enumeration of all nonzero codewords
//!   of weight `<= max_weight` by reducing the Group-B parity-check matrix over every
//!   `r = floor(max_weight / 4)`-subset of Group-A `RM(2, 4)` bases (11 free dimensions per
//!   active A-cube). With `codeword_file`, every codeword found is written there, one support
//!   (bit indices) per line, for `gldpc_is`.
use ecc_hypercube::{GldpcRate, HypercubeGldpc};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::Instant;

const MAX_B_CHECKS: usize = 256;

#[inline(always)]
fn highest_bit(v: &[u64; 4]) -> Option<usize> {
    for w in (0..4).rev() {
        if v[w] != 0 {
            return Some(w * 64 + 63 - v[w].leading_zeros() as usize);
        }
    }
    None
}

#[inline(always)]
fn xor4(dst: &mut [u64; 4], src: &[u64; 4]) {
    dst[0] ^= src[0];
    dst[1] ^= src[1];
    dst[2] ^= src[2];
    dst[3] ^= src[3];
}

/// Canonical RREF basis of `RM(2, 4) = (16, 11)` as 11 `u16` codewords.
fn rm24_basis() -> [u16; 11] {
    let mut rows = [0xFFFFu16, 0xAAAA, 0xCCCC, 0xF0F0, 0xFF00];
    let mut pivs = Vec::new();
    let mut free = Vec::new();
    let mut rank = 0usize;
    for col in 0..16 {
        let bit = 1u16 << col;
        if let Some(p) = (rank..rows.len()).find(|&r| (rows[r] & bit) != 0) {
            rows.swap(rank, p);
            let pr = rows[rank];
            for (r, row) in rows.iter_mut().enumerate() {
                if r != rank && (*row & bit) != 0 {
                    *row ^= pr;
                }
            }
            pivs.push(col);
            rank += 1;
        } else {
            free.push(col);
        }
    }
    assert_eq!(free.len(), 11);
    let mut out = [0u16; 11];
    for (j, &fc) in free.iter().enumerate() {
        let mut cw = 1u16 << fc;
        for (ri, &pc) in pivs.iter().enumerate() {
            if ((rows[ri] >> fc) & 1) != 0 {
                cw |= 1u16 << pc;
            }
        }
        out[j] = cw;
    }
    out
}

struct Basis {
    slot: [i16; MAX_B_CHECKS],
    pivs: Vec<(u16, [u64; 4], u128)>,
    nulls: Vec<u128>,
    cols_a: Vec<u16>,
}

impl Basis {
    fn new() -> Self {
        Self {
            slot: [-1; MAX_B_CHECKS],
            pivs: Vec::with_capacity(MAX_B_CHECKS),
            nulls: Vec::with_capacity(32),
            cols_a: Vec::with_capacity(16),
        }
    }

    fn push_cube(&mut self, a: usize, cube_syn: &[[[u64; 4]; 11]], depth: usize) -> (usize, usize) {
        let saved_p = self.pivs.len();
        let saved_n = self.nulls.len();
        self.cols_a.push(a as u16);
        let base_col = depth * 11;
        for (j, syn) in cube_syn[a].iter().enumerate() {
            let mut s = *syn;
            let mut m = 1u128 << (base_col + j);
            let mut in_null = true;
            while let Some(b) = highest_bit(&s) {
                let idx = self.slot[b];
                if idx >= 0 {
                    let (_, ps, pm) = self.pivs[idx as usize];
                    xor4(&mut s, &ps);
                    m ^= pm;
                } else {
                    self.slot[b] = self.pivs.len() as i16;
                    self.pivs.push((b as u16, s, m));
                    in_null = false;
                    break;
                }
            }
            if in_null {
                self.nulls.push(m);
            }
        }
        (saved_p, saved_n)
    }

    fn pop_cube(&mut self, saved_p: usize, saved_n: usize) {
        for &(b, _, _) in &self.pivs[saved_p..] {
            self.slot[b as usize] = -1;
        }
        self.pivs.truncate(saved_p);
        self.nulls.truncate(saved_n);
        self.cols_a.pop();
    }
}

fn verify_sparse(n: usize, deg_b: usize, perm: &[usize], sparse: &[(u16, u16)]) -> bool {
    if sparse.is_empty() {
        return false;
    }
    let mut bits = vec![false; n];
    let masks16 = [0xFFFFu16, 0xAAAA, 0xCCCC, 0xF0F0, 0xFF00];
    for &(a, cw) in sparse {
        for m in masks16 {
            if (cw & m).count_ones() & 1 != 0 {
                return false;
            }
        }
        let base = a as usize * 16;
        for x in 0..16 {
            if ((cw >> x) & 1) != 0 {
                bits[base + x] = true;
            }
        }
    }
    let masks32: &[u32] = if deg_b == 16 {
        &[0xFFFF, 0xAAAA, 0xCCCC, 0xF0F0, 0xFF00]
    } else {
        &[0xFFFF_FFFF, 0xAAAA_AAAA, 0xCCCC_CCCC, 0xF0F0_F0F0, 0xFF00_FF00, 0xFFFF_0000]
    };
    for b in 0..(n / deg_b) {
        let base = b * deg_b;
        let mut word = 0u32;
        for y in 0..deg_b {
            if bits[perm[base + y]] {
                word |= 1u32 << y;
            }
        }
        for &m in masks32 {
            if (word & m).count_ones() & 1 != 0 {
                return false;
            }
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn dfs(
    depth: usize,
    start_a: usize,
    r: usize,
    na: usize,
    max_w: usize,
    g16: &[u16; 11],
    cube_syn: &[[[u64; 4]; 11]],
    basis: &mut Basis,
    subsets: &mut u64,
    out: &mut BTreeSet<Vec<(u16, u16)>>,
    n: usize,
    deg_b: usize,
    perm: &[usize],
) {
    if depth == r {
        *subsets += 1;
        let d = basis.nulls.len();
        if d == 0 {
            return;
        }
        assert!(d <= 24, "nullspace dimension too large to iterate: {d}");
        let mut null_cws: Vec<[u16; 16]> = Vec::with_capacity(d);
        for &nm in &basis.nulls {
            let mut vec_cw = [0u16; 16];
            let mut tmp = nm;
            while tmp != 0 {
                let k = tmp.trailing_zeros() as usize;
                let pos = k / 11;
                let j = k % 11;
                vec_cw[pos] ^= g16[j];
                tmp &= tmp - 1;
            }
            null_cws.push(vec_cw);
        }
        for mask in 1usize..(1usize << d) {
            let mut cur = [0u16; 16];
            for (i, nc) in null_cws.iter().enumerate() {
                if ((mask >> i) & 1) != 0 {
                    for p in 0..r {
                        cur[p] ^= nc[p];
                    }
                }
            }
            let w: usize = cur[..r].iter().map(|m| m.count_ones() as usize).sum();
            if w > 0 && w <= max_w {
                let mut sparse = Vec::with_capacity(r);
                for (p, &cw) in cur[..r].iter().enumerate() {
                    if cw != 0 {
                        sparse.push((basis.cols_a[p], cw));
                    }
                }
                debug_assert!(verify_sparse(n, deg_b, perm, &sparse));
                out.insert(sparse);
            }
        }
        return;
    }

    let rem = r - depth;
    let end_a = na + 1 - rem;
    for a in start_a..end_a {
        let (sp, sn) = basis.push_cube(a, cube_syn, depth);
        dfs(
            depth + 1,
            a + 1,
            r,
            na,
            max_w,
            g16,
            cube_syn,
            basis,
            subsets,
            out,
            n,
            deg_b,
            perm,
        );
        basis.pop_cube(sp, sn);
    }
}

type SparseCw = Vec<(u16, u16)>;
type EnumResult = (BTreeMap<usize, usize>, u64, BTreeSet<SparseCw>);

fn enumerate_subset_nullspace(
    n: usize,
    deg_b: usize,
    perm: &[usize],
    max_w: usize,
) -> EnumResult {
    let na = n / 16;
    let nb = n / deg_b;
    let checks_per_b = if deg_b == 16 { 5 } else { 6 };
    let total_b_checks = nb * checks_per_b;
    assert!(
        total_b_checks <= MAX_B_CHECKS,
        "Group-B check count {total_b_checks} exceeds {MAX_B_CHECKS}"
    );
    let r = (max_w / 4).min(na);
    if r == 0 {
        return (BTreeMap::new(), 0, BTreeSet::new());
    }
    assert!(r <= 11, "subset size r={r} exceeds 128-bit column mask limit (11)");

    let g16 = rm24_basis();
    let masks16 = [0xFFFFu32, 0xAAAA, 0xCCCC, 0xF0F0, 0xFF00];
    let masks32 = [0xFFFF_FFFFu32, 0xAAAA_AAAA, 0xCCCC_CCCC, 0xF0F0_F0F0, 0xFF00_FF00, 0xFFFF_0000];
    let b_masks: &[u32] = if deg_b == 16 { &masks16 } else { &masks32 };

    let mut bit_b_syn = vec![[0u64; 4]; n];
    for b in 0..nb {
        for (mi, &m) in b_masks.iter().enumerate() {
            let row = b * checks_per_b + mi;
            let w = row / 64;
            let bit = 1u64 << (row % 64);
            for y in 0..deg_b {
                if ((m >> y) & 1) != 0 {
                    bit_b_syn[perm[b * deg_b + y]][w] |= bit;
                }
            }
        }
    }

    let mut cube_syn = vec![[[0u64; 4]; 11]; na];
    for a in 0..na {
        for j in 0..11 {
            let g = g16[j];
            let mut acc = [0u64; 4];
            for x in 0..16 {
                if ((g >> x) & 1) != 0 {
                    xor4(&mut acc, &bit_b_syn[a * 16 + x]);
                }
            }
            cube_syn[a][j] = acc;
        }
    }

    // Build parallel tasks over first 1 or 2 chosen A-cubes.
    let mut tasks: Vec<Vec<usize>> = Vec::new();
    if r >= 2 && na >= 4 {
        for a0 in 0..=(na - r) {
            for a1 in (a0 + 1)..=(na - (r - 1)) {
                tasks.push(vec![a0, a1]);
            }
        }
    } else {
        for a0 in 0..=(na - r) {
            tasks.push(vec![a0]);
        }
    }

    let next_task = AtomicU64::new(0);
    let subsets = AtomicU64::new(0);
    let results: Mutex<BTreeSet<Vec<(u16, u16)>>> = Mutex::new(BTreeSet::new());
    let threads = std::thread::available_parallelism()
        .map_or(1, |p| p.get())
        .min(8);

    std::thread::scope(|s| {
        for _ in 0..threads {
            let (tasks, next_task, subsets, results, cube_syn) =
                (&tasks, &next_task, &subsets, &results, &cube_syn);
            s.spawn(move || {
                let mut basis = Basis::new();
                let mut local_out = BTreeSet::new();
                let mut local_sub = 0u64;
                loop {
                    let idx = next_task.fetch_add(1, Relaxed) as usize;
                    if idx >= tasks.len() {
                        break;
                    }
                    let prefix = &tasks[idx];
                    let mut undo = Vec::with_capacity(prefix.len());
                    for (depth, &a) in prefix.iter().enumerate() {
                        undo.push(basis.push_cube(a, cube_syn, depth));
                    }
                    let next_start = *prefix.last().unwrap() + 1;
                    dfs(
                        prefix.len(),
                        next_start,
                        r,
                        na,
                        max_w,
                        &g16,
                        cube_syn,
                        &mut basis,
                        &mut local_sub,
                        &mut local_out,
                        n,
                        deg_b,
                        perm,
                    );
                    for &(sp, sn) in undo.iter().rev() {
                        basis.pop_cube(sp, sn);
                    }
                }
                subsets.fetch_add(local_sub, Relaxed);
                let mut guard = results.lock().unwrap();
                guard.extend(local_out);
            });
        }
    });

    let uniq = results.into_inner().unwrap();
    let mut hist: BTreeMap<usize, usize> = BTreeMap::new();
    for cw in &uniq {
        let w: usize = cw.iter().map(|&(_, m)| m.count_ones() as usize).sum();
        *hist.entry(w).or_insert(0) += 1;
    }
    (hist, subsets.load(Relaxed), uniq)
}

fn run_prove24() {
    println!("rate,n,k,distinct_b_quads,max_b_mult,k44_cands,w16,k55_cands,w20,proved_lb");
    let cases = [
        ("3/8", 256, GldpcRate::Rate3_8),
        ("3/8", 512, GldpcRate::Rate3_8),
        ("3/8", 1024, GldpcRate::Rate3_8),
        ("3/8", 2048, GldpcRate::Rate3_8),
        ("1/2", 512, GldpcRate::Rate1_2),
        ("1/2", 1024, GldpcRate::Rate1_2),
        ("1/2", 2048, GldpcRate::Rate1_2),
    ];
    for (rlabel, n, rate) in cases {
        let code = HypercubeGldpc::new(n, rate).unwrap();
        let k = code.message_len();
        let na = n / 16;
        let deg_b = match rate {
            GldpcRate::Rate3_8 => 16usize,
            GldpcRate::Rate1_2 => 32usize,
        };
        let nb = n / deg_b;
        let perm = code.group_b_order();

        let mut a_x = vec![u8::MAX; na * nb];
        let mut quad_to_bs: BTreeMap<[u16; 4], Vec<u16>> = BTreeMap::new();
        for b in 0..nb {
            let mut y_to_a = [0u16; 32];
            for y in 0..deg_b {
                let bit = perm[b * deg_b + y];
                let a = bit / 16;
                let x = (bit % 16) as u8;
                y_to_a[y] = a as u16;
                assert_eq!(a_x[a * nb + b], u8::MAX, "graph not simple");
                a_x[a * nb + b] = x;
            }
            for u in 0..deg_b {
                for v in (u + 1)..deg_b {
                    for w in (v + 1)..deg_b {
                        let z = u ^ v ^ w;
                        if z > w {
                            let mut q = [y_to_a[u], y_to_a[v], y_to_a[w], y_to_a[z]];
                            q.sort_unstable();
                            quad_to_bs.entry(q).or_default().push(b as u16);
                        }
                    }
                }
            }
        }
        let max_b_mult = quad_to_bs.values().map(|v| v.len()).max().unwrap_or(0);
        let mut k44_cands = 0usize;
        let mut w16 = 0usize;
        for (q, bs) in &quad_to_bs {
            if bs.len() < 4 {
                continue;
            }
            k44_cands += 1;
            let mut pair_map: BTreeMap<[u8; 4], Vec<(usize, usize)>> = BTreeMap::new();
            for (i, &bi_u16) in bs.iter().enumerate() {
                let bi = bi_u16 as usize;
                for (j, &bj_u16) in bs.iter().enumerate().skip(i + 1) {
                    let bj = bj_u16 as usize;
                    let key = [
                        a_x[q[0] as usize * nb + bi] ^ a_x[q[0] as usize * nb + bj],
                        a_x[q[1] as usize * nb + bi] ^ a_x[q[1] as usize * nb + bj],
                        a_x[q[2] as usize * nb + bi] ^ a_x[q[2] as usize * nb + bj],
                        a_x[q[3] as usize * nb + bi] ^ a_x[q[3] as usize * nb + bj],
                    ];
                    if let Some(prev) = pair_map.get(&key) {
                        for &(pi, pj) in prev {
                            if pi != i && pi != j && pj != i && pj != j {
                                w16 += 1;
                            }
                        }
                    }
                    pair_map.entry(key).or_default().push((i, j));
                }
            }
        }
        let mut triple_to_ext: BTreeMap<[u16; 3], Vec<u16>> = BTreeMap::new();
        for &q in quad_to_bs.keys() {
            triple_to_ext.entry([q[0], q[1], q[2]]).or_default().push(q[3]);
        }
        let mut k55_cands = 0usize;
        let mut w20 = 0usize;
        for ([a0, a1, a2], mut exts) in triple_to_ext {
            if exts.len() < 2 {
                continue;
            }
            exts.sort_unstable();
            for (i, &a3) in exts.iter().enumerate() {
                for &a4 in exts.iter().skip(i + 1) {
                    let Some(bs0) = quad_to_bs.get(&[a1, a2, a3, a4]) else { continue };
                    let Some(bs1) = quad_to_bs.get(&[a0, a2, a3, a4]) else { continue };
                    let Some(bs2) = quad_to_bs.get(&[a0, a1, a3, a4]) else { continue };
                    let Some(bs3) = quad_to_bs.get(&[a0, a1, a2, a4]) else { continue };
                    let Some(bs4) = quad_to_bs.get(&[a0, a1, a2, a3]) else { continue };
                    k55_cands += 1;
                    for &b0 in bs0 {
                        for &b1 in bs1 {
                            if b1 == b0 { continue; }
                            for &b2 in bs2 {
                                if b2 == b0 || b2 == b1 { continue; }
                                for &b3 in bs3 {
                                    if b3 == b0 || b3 == b1 || b3 == b2 { continue; }
                                    let ax4 = a4 as usize * nb;
                                    if (a_x[ax4 + b0 as usize] ^ a_x[ax4 + b1 as usize] ^ a_x[ax4 + b2 as usize] ^ a_x[ax4 + b3 as usize]) != 0 {
                                        continue;
                                    }
                                    for &b4 in bs4 {
                                        if b4 == b0 || b4 == b1 || b4 == b2 || b4 == b3 { continue; }
                                        let ok = |a: u16, bs: [u16; 4]| -> bool {
                                            let base = a as usize * nb;
                                            (a_x[base + bs[0] as usize] ^ a_x[base + bs[1] as usize] ^ a_x[base + bs[2] as usize] ^ a_x[base + bs[3] as usize]) == 0
                                        };
                                        if ok(a0, [b1, b2, b3, b4]) && ok(a1, [b0, b2, b3, b4]) && ok(a2, [b0, b1, b3, b4]) && ok(a3, [b0, b1, b2, b4]) {
                                            w20 += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(w16, 0);
        assert_eq!(w20, 0);
        println!(
            "{rlabel},{n},{k},{},{max_b_mult},{k44_cands},{},{k55_cands},{},>=24",
            quad_to_bs.len(),
            w16 / 3,
            w20
        );
    }
}

/// Brute-force reference spectrum for small codes (`n <= 64`, `k <= 30`), Gray-code order.
fn brute_force_spectrum(n: usize, deg_b: usize, perm: &[usize]) -> (usize, BTreeMap<usize, usize>) {
    assert!(n <= 64);
    let mut rows: Vec<u64> = Vec::new();
    let masks16 = [0xFFFFu64, 0xAAAA, 0xCCCC, 0xF0F0, 0xFF00];
    for a in 0..(n / 16) {
        for &m in &masks16 {
            rows.push(m << (a * 16));
        }
    }
    let masks32 = [0xFFFF_FFFFu64, 0xAAAA_AAAA, 0xCCCC_CCCC, 0xF0F0_F0F0, 0xFF00_FF00, 0xFFFF_0000];
    let b_masks: &[u64] = if deg_b == 16 { &masks16 } else { &masks32 };
    for b in 0..(n / deg_b) {
        for &m in b_masks {
            let mut r = 0u64;
            for i in 0..deg_b {
                if (m >> i) & 1 != 0 {
                    r |= 1u64 << perm[b * deg_b + i];
                }
            }
            rows.push(r);
        }
    }
    let mut pivs = Vec::new();
    let mut free = Vec::new();
    let mut rank = 0usize;
    for col in 0..n {
        let bit = 1u64 << col;
        if let Some(p) = (rank..rows.len()).find(|&r| (rows[r] & bit) != 0) {
            rows.swap(rank, p);
            let pr = rows[rank];
            for (r, row) in rows.iter_mut().enumerate() {
                if r != rank && (*row & bit) != 0 {
                    *row ^= pr;
                }
            }
            pivs.push(col);
            rank += 1;
        } else {
            free.push(col);
        }
    }
    let k = free.len();
    assert!(k <= 30, "brute force too large: k = {k}");
    let mut gen = Vec::with_capacity(k);
    for &fc in &free {
        let mut cw = 1u64 << fc;
        for (ri, &pc) in pivs.iter().enumerate() {
            if ((rows[ri] >> fc) & 1) != 0 {
                cw |= 1u64 << pc;
            }
        }
        gen.push(cw);
    }
    let mut counts = vec![0usize; n + 1];
    let mut cw = 0u64;
    for g in 1usize..(1usize << k) {
        cw ^= gen[g.trailing_zeros() as usize];
        counts[cw.count_ones() as usize] += 1;
    }
    let hist = (1..=n).filter(|&w| counts[w] > 0).map(|w| (w, counts[w])).collect();
    (k, hist)
}

fn random_perm(n: usize, seed: u64) -> Vec<usize> {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut perm: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        perm.swap(i, (x % (i as u64 + 1)) as usize);
    }
    perm
}

/// The enumerator's spectrum up to `max_w` must equal brute force's on the same toy code.
fn selftest_case(n: usize, deg_b: usize, perm: &[usize], max_w: usize) {
    let (k, bf) = brute_force_spectrum(n, deg_b, perm);
    let (sn, subsets, _) = enumerate_subset_nullspace(n, deg_b, perm, max_w);
    let want: BTreeMap<usize, usize> = bf.into_iter().filter(|&(w, _)| w <= max_w).collect();
    assert_eq!(sn, want, "selftest mismatch: n={n}, B size {deg_b}, max_w={max_w}");
    println!("selftest n={n} B size {deg_b} k={k} w<={max_w}: match over {subsets} subsets: {sn:?}");
}

fn run_selftest() {
    // n = 32: every weight, one subset (both A-cubes).
    selftest_case(32, 16, &(0..32).map(|i| (i * 7 + 3) % 32).collect::<Vec<_>>(), 32);
    selftest_case(32, 32, &(0..32).map(|i| (i * 11 + 5) % 32).collect::<Vec<_>>(), 32);
    // n = 64, four A-cubes: r = floor(max_w / 4) < 4 picks several subsets, so codewords
    // spanning different A-cube sets must all be found, each once.
    for seed in 1..=6 {
        let perm = random_perm(64, seed);
        for max_w in [8, 12, 14] {
            selftest_case(64, 16, &perm, max_w);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("prove24") {
        "prove24" => run_prove24(),
        "selftest" => run_selftest(),
        "search" => {
            let rate = match args.get(1).expect("usage: search <3/8|1/2> <n> <max_w> [codeword_file]").as_str() {
                "3/8" => GldpcRate::Rate3_8,
                "1/2" => GldpcRate::Rate1_2,
                other => panic!("unknown rate {other}"),
            };
            let n: usize = args.get(2).expect("missing n").parse().unwrap();
            let max_w: usize = args.get(3).expect("missing max_w").parse().unwrap();
            let code = HypercubeGldpc::new(n, rate).unwrap();
            let deg_b = match rate {
                GldpcRate::Rate3_8 => 16,
                GldpcRate::Rate1_2 => 32,
            };
            let t0 = Instant::now();
            let (hist, subsets, found) =
                enumerate_subset_nullspace(n, deg_b, code.group_b_order(), max_w);
            println!(
                "({n}, {}) w <= {max_w}: elapsed={:.3}s, subsets={subsets}, spectrum={hist:?}",
                code.message_len(),
                t0.elapsed().as_secs_f64()
            );
            // Certify every codeword found with the crate's own check (debug_assert alone is
            // compiled out in release), and print a minimum-weight one.
            let to_bits = |cw: &Vec<(u16, u16)>| -> Vec<bool> {
                let mut bits = vec![false; n];
                for &(a, m) in cw {
                    for x in 0..16 {
                        if (m >> x) & 1 != 0 {
                            bits[a as usize * 16 + x] = true;
                        }
                    }
                }
                bits
            };
            for cw in &found {
                assert!(code.is_valid_codeword(&to_bits(cw)), "enumerated word is not a codeword");
            }
            // Optional 5th argument: write every codeword found, one support per line.
            if let Some(path) = args.get(4) {
                let mut out = String::new();
                for cw in &found {
                    let support: Vec<String> = to_bits(cw)
                        .iter()
                        .enumerate()
                        .filter(|&(_, &b)| b)
                        .map(|(i, _)| i.to_string())
                        .collect();
                    out.push_str(&support.join(" "));
                    out.push('\n');
                }
                std::fs::write(path, out).expect("cannot write codeword file");
            }
            let weight = |cw: &Vec<(u16, u16)>| cw.iter().map(|&(_, m)| m.count_ones()).sum::<u32>();
            if let Some(cw) = found.iter().min_by_key(|cw| weight(cw)) {
                let support: Vec<usize> =
                    to_bits(cw).iter().enumerate().filter(|&(_, &b)| b).map(|(i, _)| i).collect();
                println!(
                    "  all {} codewords verified by is_valid_codeword; a weight-{} one: {support:?}",
                    found.len(),
                    support.len()
                );
            } else {
                println!("  no nonzero codeword of weight <= {max_w}: d_min > {max_w}");
            }
        }
        other => panic!("unknown command {other}; use prove24, selftest, or search"),
    }
}
