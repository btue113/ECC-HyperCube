//! Soft-decision successive-cancellation list (SCL) decoding on the hypercube.
//!
//! The decoder walks the same tree as the butterfly `superset_xor`: a node of dimension
//! `d` covers `2^d` consecutive vertices, its left half is decided first, then its right
//! half, and the two are combined.
//!
//! Layout and fast nodes (all 100% safe Rust):
//! - **Flat lane-major contiguous LLRs and partial sums** so `min_sum`, `g`, `fwht`, and
//!   `SPC` scans vectorize along vertices (`0..len`) for every `L`, touch only the `active`
//!   live paths, and keep working sets compact in L1 cache. On a fork, only still-live
//!   ancestor LLR rows (`offset & (1 << (d - 1)) == 0`) are copied.
//! - **Sign-mask partial sums** (`0` for bit 0, `0x8000_0000` for bit 1) so `g(a, b, u)`
//!   is branchless XOR-and-add (`b + (a ^ u)`) and `combine` is a plain XOR.
//! - **Exact fast nodes** for `Frozen`, `Repetition`, `FirstOrder` (FWHT with `h_thresh`
//!   cutoff pruning and bit-doubling masks), `Spc` (single parity check, `RM(d - 1, d)`),
//!   and `Free` (rate-1) (Dumer & Shabunov 2006), maintained with an in-place top-`L`
//!   max-heap and single-parent `FlipSet` best-first fallback so exact top-`L` and exact
//!   `pruned_min` hold across all `L = 1..=256`.

use alloc::{boxed::Box, vec, vec::Vec};
use core::cmp::{Ordering, Reverse};
use alloc::collections::BinaryHeap;
use core::fmt::Debug;

const SIGN_BIT: u32 = 0x8000_0000;
const NO_FLIP: u16 = u16::MAX;
const RANGE_TAG: u32 = 0x0080_0000;

/// The subtrees the decoder finishes in one step instead of recursing down to single
/// vertices. Covers `RM(-1, d)` (Frozen), `RM(0, d)` (Repetition), `RM(1, d)` (FirstOrder,
/// Green 1966 / Dumer 2004), `RM(d - 1, d)` (Spc, single parity check), and `RM(d, d)`
/// (Free, rate-1) with exact top-L and exact `pruned_min`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Subtree {
    /// Every vertex is frozen: the only codeword is all zeros.
    Frozen,
    /// Only the subtree's last vertex is unfrozen: the codewords are all zeros and all
    /// ones, a repetition code `RM(0, d)`. A single unfrozen vertex is the case `d = 0`.
    Repetition,
    /// Single parity check `RM(d - 1, d)` (`d >= 2`): only local vertex `0` is frozen;
    /// every valid word has even parity.
    Spc,
    /// First-order Reed–Muller code `RM(1, d)` (`d >= 3`): unfrozen vertices are exactly
    /// those of local weight `>= d - 1`, decoded in one step via Fast Walsh–Hadamard Transform.
    FirstOrder,
    /// Every vertex is unfrozen: every word is a codeword, `RM(d, d)`.
    Free,
    /// Anything else: recurse into the two halves.
    Mixed,
}

/// Classify every subtree of the decoding tree, heap-indexed: node 1 is the whole cube,
/// node `k` has halves `2k` and `2k + 1`, and vertex `v` is leaf `n + v`.
pub(crate) fn classify_subtrees(is_unfrozen: &[bool]) -> Vec<Subtree> {
    let n = is_unfrozen.len();
    let mut unfrozen = vec![0usize; 2 * n];
    let mut size = vec![1usize; 2 * n];
    let mut start = vec![0usize; 2 * n];
    let mut last_unfrozen = vec![false; 2 * n];
    for (v, &u) in is_unfrozen.iter().enumerate() {
        unfrozen[n + v] = usize::from(u);
        start[n + v] = v;
        last_unfrozen[n + v] = u;
    }
    for k in (1..n).rev() {
        unfrozen[k] = unfrozen[2 * k] + unfrozen[2 * k + 1];
        size[k] = 2 * size[2 * k];
        start[k] = start[2 * k];
        last_unfrozen[k] = last_unfrozen[2 * k + 1];
    }
    (0..2 * n)
        .map(|k| match unfrozen[k] {
            0 => Subtree::Frozen,
            1 if last_unfrozen[k] => Subtree::Repetition,
            u if u == size[k] => Subtree::Free,
            u if size[k] >= 4 && u == size[k] - 1 && !is_unfrozen[start[k]] => Subtree::Spc,
            u if size[k] >= 8
                && u == size[k].trailing_zeros() as usize + 1
                && (0..size[k]).all(|x| {
                    is_unfrozen[start[k] + x] == (x.count_ones() >= size[k].trailing_zeros() - 1)
                }) =>
            {
                Subtree::FirstOrder
            }
            _ => Subtree::Mixed,
        })
        .collect()
}

/// A list decoder for one cube, with room for any list size up to its width.
pub(crate) trait ListDecode: Debug + Send {
    /// Decode `y` (one reading per vertex: `> 0` favors 1, `|y|` is the confidence)
    /// keeping at most `list_size` paths, which must not exceed the decoder's width.
    fn decode(&mut self, y: &[f64], list_size: usize, subtrees: &[Subtree]);
    /// Number of paths left in the list.
    fn paths(&self) -> usize;
    /// Metric of the `rank`-th cheapest path. A finished path's min-sum metric is its
    /// codeword's disagreement cost: the sum of `|y|` where the two disagree in sign.
    fn metric(&self, rank: usize) -> f64;
    /// Codeword bits of the `rank`-th cheapest path, one per vertex.
    fn word(&self, rank: usize, out: &mut Vec<bool>);
    /// Lowest metric among paths dropped from the list. Metrics only grow down the tree,
    /// so no codeword outside the final list costs less than this.
    fn pruned_min(&self) -> f64;
}

/// Largest list size `new_list_decoder` supports.
pub(crate) const MAX_LIST_SIZE: usize = 256;

/// A decoder for `list_size` paths on the `dims`-cube.
pub(crate) fn new_list_decoder(dims: u32, list_size: usize) -> Box<dyn ListDecode> {
    let cap = list_size.clamp(1, MAX_LIST_SIZE).next_power_of_two();
    Box::new(SclDecoder::new(dims, cap))
}

// =========================================================================
// Shared vectorizable kernels over contiguous slices
// =========================================================================

/// Fast total ordering on non-negative `f32` (clears `-0.0` sign bit; single integer compare).
#[inline(always)]
fn cmp_nonneg_f32(a: f32, b: f32) -> Ordering {
    (a.to_bits() & 0x7fff_ffff).cmp(&(b.to_bits() & 0x7fff_ffff))
}

#[inline(always)]
fn min_sum_slice(l1: &[f32], l2: &[f32], out: &mut [f32]) {
    let n = out.len().min(l1.len()).min(l2.len());
    for i in 0..n {
        let ua = l1[i].to_bits();
        let ub = l2[i].to_bits();
        let sign = (ua ^ ub) & SIGN_BIT;
        let mag = (ua & 0x7fff_ffff).min(ub & 0x7fff_ffff);
        out[i] = f32::from_bits(mag | sign);
    }
}

#[inline(always)]
fn combine_g_slice(l1: &[f32], l2: &[f32], u_masks: &[u32], out: &mut [f32]) {
    let n = out.len().min(l1.len()).min(l2.len()).min(u_masks.len());
    for i in 0..n {
        out[i] = l2[i] + f32::from_bits(l1[i].to_bits() ^ u_masks[i]);
    }
}

#[inline(always)]
fn xor_sums_slice(u_left: &mut [u32], c_right: &[u32]) {
    let n = u_left.len().min(c_right.len());
    for i in 0..n {
        u_left[i] ^= c_right[i];
    }
}

#[inline(always)]
fn extract_signs_slice(llrs: &[f32], out: &mut [u32]) {
    let n = out.len().min(llrs.len());
    for i in 0..n {
        out[i] = llrs[i].to_bits() & SIGN_BIT;
    }
}

/// Fast insertion sort for small slices (`<= 32` indices), avoiding generic quicksort codegen.
#[inline]
fn sort_indices_by_metric(indices: &mut [usize], metrics: &[f32]) {
    if indices.len() <= 32 {
        for i in 1..indices.len() {
            let idx = indices[i];
            let key = metrics[idx].to_bits() & 0x7fff_ffff;
            let mut j = i;
            while j > 0 && (metrics[indices[j - 1]].to_bits() & 0x7fff_ffff) > key {
                indices[j] = indices[j - 1];
                j -= 1;
            }
            indices[j] = idx;
        }
    } else {
        indices.sort_unstable_by(|&a, &b| cmp_nonneg_f32(metrics[a], metrics[b]));
    }
}

#[inline]
fn sort_mags_small(mags: &mut [(f32, u32)]) {
    if mags.len() <= 32 {
        for i in 1..mags.len() {
            let item = mags[i];
            let key = item.0.to_bits() & 0x7fff_ffff;
            let mut j = i;
            while j > 0 && (mags[j - 1].0.to_bits() & 0x7fff_ffff) > key {
                mags[j] = mags[j - 1];
                j -= 1;
            }
            mags[j] = item;
        }
    } else {
        mags.sort_unstable_by(|a, b| cmp_nonneg_f32(a.0, b.0));
    }
}

#[inline(always)]
fn fwht_8(x: &mut [f32; 8]) {
    let (a0, a1) = (x[0] + x[1], x[0] - x[1]);
    let (a2, a3) = (x[2] + x[3], x[2] - x[3]);
    let (b0, b1, b2, b3) = (a0 + a2, a1 + a3, a0 - a2, a1 - a3);
    let (c0, c1) = (x[4] + x[5], x[4] - x[5]);
    let (c2, c3) = (x[6] + x[7], x[6] - x[7]);
    let (d0, d1, d2, d3) = (c0 + c2, c1 + c3, c0 - c2, c1 - c3);
    x[0] = b0 + d0;
    x[1] = b1 + d1;
    x[2] = b2 + d2;
    x[3] = b3 + d3;
    x[4] = b0 - d0;
    x[5] = b1 - d1;
    x[6] = b2 - d2;
    x[7] = b3 - d3;
}

/// In-place contiguous Fast Walsh–Hadamard Transform on `buf` (`buf.len() >= 8`, power of 2).
/// Unrolls `len == 8` and `len == 16` into registers; larger sizes fuse `half = 1, 2, 4`
/// per 8-element block and vectorize `half >= 8` cleanly.
#[inline]
fn fwht_contiguous(buf: &mut [f32]) {
    if buf.len() == 8 {
        let arr: &mut [f32; 8] = buf.try_into().unwrap();
        fwht_8(arr);
        return;
    }
    if buf.len() == 16 {
        let (lo, hi) = buf.split_at_mut(8);
        let lo8: &mut [f32; 8] = lo.try_into().unwrap();
        let hi8: &mut [f32; 8] = hi.try_into().unwrap();
        fwht_8(lo8);
        fwht_8(hi8);
        for (a, b) in lo8.chunks_exact_mut(4).zip(hi8.chunks_exact_mut(4)) {
            for k in 0..4 {
                let x = a[k];
                let y = b[k];
                a[k] = x + y;
                b[k] = x - y;
            }
        }
        return;
    }
    for c in buf.chunks_exact_mut(8) {
        let arr: &mut [f32; 8] = c.try_into().unwrap();
        fwht_8(arr);
    }
    let mut half = 8usize;
    while half < buf.len() {
        for block in buf.chunks_exact_mut(2 * half) {
            let (lo, hi) = block.split_at_mut(half);
            for (a, b) in lo.chunks_exact_mut(4).zip(hi.chunks_exact_mut(4)) {
                for k in 0..4 {
                    let x = a[k];
                    let y = b[k];
                    a[k] = x + y;
                    b[k] = x - y;
                }
            }
        }
        half *= 2;
    }
}

/// Copy `src` (`len = src.len()`), sum its magnitudes and Walsh–Hadamard transform it:
/// `len == 8` stays in registers (`arr8`), larger sizes use the `fwht` scratch.
#[inline(always)]
fn load_and_transform<'a>(
    src: &[f32],
    arr8: &'a mut [f32; 8],
    fwht: &'a mut [f32],
) -> (&'a [f32], f32) {
    let mut abs_sum = 0.0f32;
    if src.len() == 8 {
        arr8.copy_from_slice(src);
        for &v in src {
            abs_sum += v.abs();
        }
        fwht_8(arr8);
        (&arr8[..], abs_sum)
    } else {
        let fw = &mut fwht[..src.len()];
        for (dst, &v) in fw.iter_mut().zip(src) {
            *dst = v;
            abs_sum += v.abs();
        }
        fwht_contiguous(fw);
        (&*fw, abs_sum)
    }
}

/// Fill `out[0..len]` with sign masks (`0` or `SIGN_BIT`) for RM(1, d) codeword
/// `c(x) = popcount(a & x) ^ b` via O(len) bit-doubling (no `count_ones`).
#[inline]
fn fill_first_order_masks(out: &mut [u32], a: usize, b: bool) {
    let m0 = if b { SIGN_BIT } else { 0 };
    if out.len() >= 8 {
        let f0 = if a & 1 != 0 { SIGN_BIT } else { 0 };
        let f1 = if a & 2 != 0 { SIGN_BIT } else { 0 };
        let f2 = if a & 4 != 0 { SIGN_BIT } else { 0 };
        let m1 = m0 ^ f0;
        let m2 = m0 ^ f1;
        let m3 = m1 ^ f1;
        out[0] = m0;
        out[1] = m1;
        out[2] = m2;
        out[3] = m3;
        out[4] = m0 ^ f2;
        out[5] = m1 ^ f2;
        out[6] = m2 ^ f2;
        out[7] = m3 ^ f2;
        let mut half = 8usize;
        let mut bit = 3u32;
        while half < out.len() {
            let flip = if (a >> bit) & 1 != 0 { SIGN_BIT } else { 0 };
            let (lo, hi) = out[..2 * half].split_at_mut(half);
            for (d, s) in hi.chunks_exact_mut(4).zip(lo.chunks_exact(4)) {
                for k in 0..4 {
                    d[k] = s[k] ^ flip;
                }
            }
            half *= 2;
            bit += 1;
        }
        return;
    }
    out[0] = m0;
    let mut half = 1usize;
    let mut bit = 0u32;
    while half < out.len() {
        let flip = if (a >> bit) & 1 != 0 { SIGN_BIT } else { 0 };
        let (lo, hi) = out[..2 * half].split_at_mut(half);
        for (dst, &src) in hi.iter_mut().zip(lo.iter()) {
            *dst = src ^ flip;
        }
        half *= 2;
        bit += 1;
    }
}

// =========================================================================
// Flat lane-major SCL decoder (`L = 1..=256`)
// =========================================================================

/// A surviving child: its metric plus `(parent lane << 24) | payload` (24-bit payload).
#[derive(Clone, Copy, Debug)]
struct Cand {
    metric: f32,
    info: u32,
}

impl Cand {
    #[inline(always)]
    fn new(metric: f32, payload: u32, parent: usize) -> Self {
        // Payloads are sign masks (`SIGN_BIT`) only for repetition forks; map them to bit 23.
        let payload = if payload == SIGN_BIT { 0x0080_0000 } else { payload };
        debug_assert!(payload < (1 << 24) && parent < 256);
        Cand { metric, info: ((parent as u32) << 24) | payload }
    }

    #[inline(always)]
    fn parent(self) -> usize {
        (self.info >> 24) as usize
    }

    #[inline(always)]
    fn payload(self) -> u32 {
        self.info & 0x00FF_FFFF
    }
}

/// Bounded max-heap of the `limit` cheapest candidates (`buf[0]` is the worst kept), with the
/// cheapest metric ever rejected or evicted in `pruned_min`.
#[derive(Debug)]
struct TopK {
    buf: Vec<Cand>,
    limit: usize,
    pruned_min: f32,
}

impl TopK {
    fn new(cap: usize) -> Self {
        Self { buf: Vec::with_capacity(cap), limit: cap, pruned_min: f32::INFINITY }
    }

    #[inline(always)]
    fn clear(&mut self) {
        self.buf.clear();
    }

    #[inline(always)]
    fn cutoff(&self) -> f32 {
        if self.buf.len() == self.limit { self.buf[0].metric } else { f32::INFINITY }
    }

    #[inline(always)]
    fn fold_pruned(&mut self, cost: f32) {
        if cost < self.pruned_min {
            self.pruned_min = cost;
        }
    }

    /// Offer one candidate; returns the live cutoff afterwards.
    #[inline(always)]
    fn push(&mut self, metric: f32, payload: u32, parent: usize) -> f32 {
        let limit = self.limit;
        let len = self.buf.len();
        if len < limit {
            self.buf.push(Cand::new(metric, payload, parent));
            let mut i = len;
            while i > 0 {
                let p = (i - 1) >> 1;
                if self.buf[p].metric < self.buf[i].metric {
                    self.buf.swap(p, i);
                    i = p;
                } else {
                    break;
                }
            }
            if len + 1 == limit { self.buf[0].metric } else { f32::INFINITY }
        } else {
            let top = self.buf[0].metric;
            if metric < top {
                self.fold_pruned(top);
                self.buf[0] = Cand::new(metric, payload, parent);
                let mut i = 0usize;
                loop {
                    let left = (i << 1) + 1;
                    if left >= limit {
                        break;
                    }
                    let right = left + 1;
                    let largest =
                        if right < limit && self.buf[right].metric > self.buf[left].metric { right } else { left };
                    if self.buf[largest].metric > self.buf[i].metric {
                        self.buf.swap(i, largest);
                        i = largest;
                    } else {
                        break;
                    }
                }
                self.buf[0].metric
            } else {
                self.fold_pruned(metric);
                top
            }
        }
    }
}

/// A set of flipped vertices in the single-parent lazy best-first `FlipSet` DAG.
/// The set is `prev`'s set plus the path's `rank`-th weakest vertex, which replaces
/// `prev`'s own vertex when `replaces` is set.
#[derive(Clone, Copy, Debug)]
struct FlipSet {
    metric: f64,
    prev: u32,
    rank: u16,
    replaces: bool,
    odd: bool,
}

/// Reused workspace for Stage-2 per-parent `FlipSet` fallback in `Spc` and `Free` forks.
#[derive(Debug, Default)]
struct FlipScratch {
    sets: Vec<FlipSet>,
    queue: BinaryHeap<Reverse<(u64, u32)>>,
    ranked: Vec<(f32, u32)>,
    ranges: Vec<(u32, u32)>,
    flips: Vec<u32>,
}

#[derive(Debug)]
struct SclDecoder {
    dims: u32,
    n: usize,
    cap: usize,
    list_size: usize,
    active: usize,
    metrics: Vec<f32>,
    /// Shared read-only received LLRs (level `dims`, polar convention: `> 0` favors 0).
    root_llrs: Vec<f32>,
    /// Flat lane-major LLR bank for levels `0..dims`.
    /// Level `d` starts at `cap * ((1 << d) - 1)` and holds `cap` slots of length `1 << d`.
    llr_bank: Vec<f32>,
    /// Flat partial sums (sign masks `0` / `SIGN_BIT`): lane `p` occupies `p * n .. (p + 1) * n`.
    sums: Vec<u32>,
    /// Paths sorted by metric at end of decode.
    order: Vec<usize>,
    /// Top-`list_size` candidate heap and the pruned-metric lower bound.
    topk: TopK,
    /// Reusable buffer for RM(1, d) FWHT.
    fwht: Vec<f32>,
    /// Parent ordering scratch for `FirstOrder` cutoff pruning.
    p_order: Vec<usize>,
    /// Per-parent summaries for Stage-1 `Spc` / `Free`.
    p_par: Vec<bool>,
    p_i0: Vec<u32>,
    p_i1: Vec<u32>,
    p_v0: Vec<f32>,
    p_v1: Vec<f32>,
    p_second: Vec<f32>,
    /// Stage-2 per-parent best-first `FlipSet` fallback workspace for `Spc` / `Free`.
    flip: FlipScratch,
    /// Lane reassignment scratch.
    lane_payload: Vec<u32>,
    lane_parent: Vec<usize>,
}

impl SclDecoder {
    fn new(dims: u32, cap: usize) -> Self {
        let n = 1usize << dims;
        Self {
            dims,
            n,
            cap,
            list_size: cap,
            active: 1,
            metrics: vec![0.0; cap],
            root_llrs: vec![0.0; n],
            llr_bank: vec![0.0; cap * (n - 1)],
            sums: vec![0u32; cap * n],
            order: Vec::with_capacity(cap),
            fwht: vec![0.0; n],
            topk: TopK::new(cap),
            p_order: Vec::with_capacity(cap),
            p_par: vec![false; cap],
            p_i0: vec![0; cap],
            p_i1: vec![0; cap],
            p_v0: vec![0.0; cap],
            p_v1: vec![0.0; cap],
            p_second: vec![0.0; cap],
            flip: FlipScratch::default(),
            lane_payload: vec![0u32; cap],
            lane_parent: vec![0usize; cap],
        }
    }

    #[inline(always)]
    fn level_base(&self, dim: u32) -> usize {
        self.cap * ((1usize << dim) - 1)
    }

    #[inline(always)]
    fn llr_slice(&self, dim: u32, path: usize) -> &[f32] {
        if dim == self.dims {
            &self.root_llrs
        } else {
            let len = 1usize << dim;
            let base = self.level_base(dim) + path * len;
            &self.llr_bank[base..base + len]
        }
    }

    fn step(&mut self, dim: u32, offset: usize, node: usize, subtrees: &[Subtree]) {
        let len = 1usize << dim;
        let n = self.n;
        match subtrees[node] {
            Subtree::Frozen => {
                for p in 0..self.active {
                    let llrs = self.llr_slice(dim, p);
                    let mut cost = 0.0f32;
                    for &l in llrs {
                        cost += (-l).max(0.0);
                    }
                    self.metrics[p] += cost;
                    let base = p * n + offset;
                    self.sums[base..base + len].fill(0);
                }
                return;
            }
            Subtree::Repetition => {
                self.fork_repetition(dim, offset);
                return;
            }
            Subtree::Spc => {
                self.fork_spc(dim, offset);
                return;
            }
            // The candidate payload holds `(a << 1) | b` in 24 bits, so `dim <= 23`.
            Subtree::FirstOrder if dim <= 23 => {
                self.fork_first_order(dim, offset);
                return;
            }
            Subtree::Free => {
                self.fork_free(dim, offset);
                return;
            }
            _ => {}
        }

        let half = len / 2;
        let child_dim = dim - 1;
        let child_base = self.level_base(child_dim);

        // 1. Left half: min-sum box-plus into lane `p` at `child_dim`.
        if dim == self.dims {
            let (l1, l2) = self.root_llrs.split_at(half);
            let child_bank = &mut self.llr_bank[child_base..child_base + self.cap * half];
            for p in 0..self.active {
                min_sum_slice(l1, l2, &mut child_bank[p * half..(p + 1) * half]);
            }
        } else {
            let parent_base = self.level_base(dim);
            let (low, high) = self.llr_bank.split_at_mut(parent_base);
            let child_bank = &mut low[child_base..];
            let parent_bank = &high[..self.cap * len];
            for p in 0..self.active {
                let (l1, l2) = parent_bank[p * len..(p + 1) * len].split_at(half);
                min_sum_slice(l1, l2, &mut child_bank[p * half..(p + 1) * half]);
            }
        }

        self.step(child_dim, offset, 2 * node, subtrees);

        // 2. Right half: g(l1, l2, u) into lane `p` at `child_dim`.
        if dim == self.dims {
            let (l1, l2) = self.root_llrs.split_at(half);
            let child_bank = &mut self.llr_bank[child_base..child_base + self.cap * half];
            for p in 0..self.active {
                let sbase = p * n + offset;
                combine_g_slice(
                    l1,
                    l2,
                    &self.sums[sbase..sbase + half],
                    &mut child_bank[p * half..(p + 1) * half],
                );
            }
        } else {
            let parent_base = self.level_base(dim);
            let (low, high) = self.llr_bank.split_at_mut(parent_base);
            let child_bank = &mut low[child_base..];
            let parent_bank = &high[..self.cap * len];
            for p in 0..self.active {
                let (l1, l2) = parent_bank[p * len..(p + 1) * len].split_at(half);
                let sbase = p * n + offset;
                combine_g_slice(
                    l1,
                    l2,
                    &self.sums[sbase..sbase + half],
                    &mut child_bank[p * half..(p + 1) * half],
                );
            }
        }

        self.step(child_dim, offset + half, 2 * node + 1, subtrees);

        // 3. Combine: the left half's codeword bits are u_left ^ c_right.
        for p in 0..self.active {
            let sbase = p * n + offset;
            let (u_left, c_right) = self.sums[sbase..sbase + len].split_at_mut(half);
            xor_sums_slice(u_left, c_right);
        }
    }

    /// Reassign lanes in place from the bounded `self.topk` heap (`<= list_size` entries):
    /// each parent's first surviving child keeps the parent's lane, and extra surviving
    /// children move into dead lanes, copying decided prefix bits and only the still-live
    /// ancestor LLR rows (`offset & (1 << (d - 1)) == 0`).
    fn assign_lanes(&mut self, dim: u32, offset: usize) -> usize {
        let new_active = self.topk.buf.len();
        let n = self.n;

        if self.cap <= 64 {
            let mut kept = 0u64;
            let mut seen = 0u64;
            for &c in &self.topk.buf {
                let p = c.parent();
                let bit = 1u64 << p;
                if kept & bit == 0 {
                    kept |= bit;
                    self.metrics[p] = c.metric;
                    self.lane_payload[p] = c.payload();
                    self.lane_parent[p] = p;
                }
            }
            let mut free = !kept;
            for &c in &self.topk.buf {
                let p = c.parent();
                let bit = 1u64 << p;
                if seen & bit == 0 {
                    seen |= bit;
                    continue;
                }
                let lane = free.trailing_zeros() as usize;
                free &= free - 1;
                self.metrics[lane] = c.metric;
                self.lane_payload[lane] = c.payload();
                self.lane_parent[lane] = p;
                for d in dim + 1..self.dims {
                    if offset & (1 << (d - 1)) == 0 {
                        let dlen = 1usize << d;
                        let base = self.level_base(d);
                        self.llr_bank
                            .copy_within(base + p * dlen..base + (p + 1) * dlen, base + lane * dlen);
                    }
                }
                if offset > 0 {
                    let src = p * n;
                    self.sums.copy_within(src..src + offset, lane * n);
                }
            }
        } else {
            let mut kept = [0u64; 4];
            let mut seen = [0u64; 4];
            for &c in &self.topk.buf {
                let p = c.parent();
                let bit = 1u64 << (p & 63);
                if kept[p >> 6] & bit == 0 {
                    kept[p >> 6] |= bit;
                    self.metrics[p] = c.metric;
                    self.lane_payload[p] = c.payload();
                    self.lane_parent[p] = p;
                }
            }
            let mut next_free = 0usize;
            for &c in &self.topk.buf {
                let p = c.parent();
                let bit = 1u64 << (p & 63);
                if seen[p >> 6] & bit == 0 {
                    seen[p >> 6] |= bit;
                    continue;
                }
                while kept[next_free >> 6] & (1u64 << (next_free & 63)) != 0 {
                    next_free += 1;
                }
                let lane = next_free;
                next_free += 1;
                self.metrics[lane] = c.metric;
                self.lane_payload[lane] = c.payload();
                self.lane_parent[lane] = p;
                for d in dim + 1..self.dims {
                    if offset & (1 << (d - 1)) == 0 {
                        let dlen = 1usize << d;
                        let base = self.level_base(d);
                        self.llr_bank
                            .copy_within(base + p * dlen..base + (p + 1) * dlen, base + lane * dlen);
                    }
                }
                if offset > 0 {
                    let src = p * n;
                    self.sums.copy_within(src..src + offset, lane * n);
                }
            }
        }

        self.active = new_active;
        new_active
    }

    /// Unified sign writer for `Spc` and `Free` survivors: writes hard signs and flips either
    /// Stage-1's two weakest positions (`RANGE_TAG` clear) or Stage-2's `flip.ranges[s_idx]`.
    #[inline]
    fn write_spc_free_signs(&mut self, dim: u32, offset: usize, new_active: usize) {
        let len = 1usize << dim;
        let n = self.n;
        let level_base = if dim == self.dims { 0 } else { self.level_base(dim) };
        for k in 0..new_active {
            let parent = self.lane_parent[k];
            let payload = self.lane_payload[k];
            let sbase = k * n + offset;
            let llrs: &[f32] = if dim == self.dims {
                &self.root_llrs[..len]
            } else {
                &self.llr_bank[level_base + parent * len..level_base + (parent + 1) * len]
            };
            let out = &mut self.sums[sbase..sbase + len];
            extract_signs_slice(llrs, out);
            if payload & RANGE_TAG == 0 {
                if payload & 1 != 0 {
                    out[self.p_i0[parent] as usize] ^= SIGN_BIT;
                }
                if payload & 2 != 0 {
                    out[self.p_i1[parent] as usize] ^= SIGN_BIT;
                }
            } else {
                let (start, end) = self.flip.ranges[(payload & !RANGE_TAG) as usize];
                for &vertex in &self.flip.flips[start as usize..end as usize] {
                    out[vertex as usize] ^= SIGN_BIT;
                }
            }
        }
    }

    /// Repetition subtree `RM(0, d)`: each path forks into all 0s and all 1s.
    #[inline(never)]
    fn fork_repetition(&mut self, dim: u32, offset: usize) {
        let len = 1usize << dim;
        let n = self.n;
        self.topk.clear();
        for p in 0..self.active {
            let llrs = self.llr_slice(dim, p);
            let (mut c0, mut c1) = (0.0f32, 0.0f32);
            for &l in llrs {
                c0 += (-l).max(0.0);
                c1 += l.max(0.0);
            }
            let m = self.metrics[p];
            self.topk.push(m + c0, 0, p);
            self.topk.push(m + c1, SIGN_BIT, p);
        }
        let new_active = self.assign_lanes(dim, offset);
        for k in 0..new_active {
            let mask = if self.lane_payload[k] == 0 { 0 } else { SIGN_BIT };
            let sbase = k * n + offset;
            self.sums[sbase..sbase + len].fill(mask);
        }
    }

    /// First-order subtree `RM(1, d)` via register-unrolled FWHT and live top-`L` max-heap.
    #[inline(never)]
    fn fork_first_order(&mut self, dim: u32, offset: usize) {
        let len = 1usize << dim;
        let n = self.n;
        let list_size = self.list_size;
        self.topk.clear();

        // Fast path when only 1 path is active (always true on the widest left-spine node).
        if self.active == 1 {
            let m = self.metrics[0];
            let src: &[f32] = if dim == self.dims {
                &self.root_llrs[..len]
            } else {
                let base = self.cap * ((1usize << dim) - 1);
                &self.llr_bank[base..base + len]
            };
            let mut arr8 = [0.0f32; 8];
            let (hs, abs_sum) = load_and_transform(src, &mut arr8, &mut self.fwht);
            let topk = &mut self.topk;
            let mut cutoff = f32::INFINITY;
            if len >= list_size {
                let mut h_thresh = f32::NEG_INFINITY;
                let mut max_skipped = f32::NEG_INFINITY;
                let mut min_abs_h = f32::INFINITY;
                for (a, &h) in hs.iter().enumerate() {
                    let ha = h.abs();
                    if ha < min_abs_h {
                        min_abs_h = ha;
                    }
                    if ha > h_thresh {
                        let c = (0.5 * (abs_sum - ha)).max(0.0);
                        let code = ((a as u32) << 1) | u32::from(h < 0.0);
                        let new_cut = topk.push(m + c, code, 0);
                        if new_cut < cutoff {
                            cutoff = new_cut;
                            h_thresh = abs_sum - 2.0 * (cutoff - m);
                        }
                    } else if ha > max_skipped {
                        max_skipped = ha;
                    }
                }
                if max_skipped > f32::NEG_INFINITY {
                    let skip_cost = m + (0.5 * (abs_sum - max_skipped)).max(0.0);
                    if skip_cost < topk.pruned_min {
                        topk.pruned_min = skip_cost;
                    }
                }
                let opp_min = m + 0.5 * (abs_sum + min_abs_h);
                if opp_min < topk.pruned_min {
                    topk.pruned_min = opp_min;
                }
            } else {
                for (a, &h) in hs.iter().enumerate() {
                    let c0 = (0.5 * (abs_sum - h)).max(0.0);
                    let c1 = (0.5 * (abs_sum + h)).max(0.0);
                    let a2 = (a as u32) << 1;
                    topk.push(m + c0, a2, 0);
                    topk.push(m + c1, a2 | 1, 0);
                }
            }
            let new_active = self.assign_lanes(dim, offset);
            for k in 0..new_active {
                let code = self.lane_payload[k];
                let a = (code >> 1) as usize;
                let b = (code & 1) != 0;
                let sbase = k * n + offset;
                fill_first_order_masks(&mut self.sums[sbase..sbase + len], a, b);
            }
            return;
        }

        // Process parents from cheapest metric to costliest so the heap cutoff tightens immediately.
        self.p_order.clear();
        self.p_order.extend(0..self.active);
        sort_indices_by_metric(&mut self.p_order, &self.metrics);

        let mut cutoff = f32::INFINITY;
        for idx in 0..self.p_order.len() {
            let p = self.p_order[idx];
            let m = self.metrics[p];
            if m >= cutoff && m >= self.topk.pruned_min {
                break;
            }

            let src: &[f32] = if dim == self.dims {
                &self.root_llrs[..len]
            } else {
                let base = self.cap * ((1usize << dim) - 1) + p * len;
                &self.llr_bank[base..base + len]
            };
            let mut arr8 = [0.0f32; 8];
            let (hs, abs_sum) = load_and_transform(src, &mut arr8, &mut self.fwht);
            let topk = &mut self.topk;

            let mut h_thresh = if cutoff.is_finite() {
                abs_sum - 2.0 * (cutoff - m) - 1e-4 * abs_sum.max(1.0)
            } else {
                f32::NEG_INFINITY
            };
            let mut max_skipped = f32::NEG_INFINITY;

            if len >= list_size {
                let mut min_abs_h = f32::INFINITY;
                for (a, &h) in hs.iter().enumerate() {
                    let ha = h.abs();
                    if ha < min_abs_h {
                        min_abs_h = ha;
                    }
                    if ha >= h_thresh {
                        let c = (0.5 * (abs_sum - ha)).max(0.0);
                        let code = ((a as u32) << 1) | u32::from(h < 0.0);
                        let new_cut = topk.push(m + c, code, p);
                        if new_cut < cutoff {
                            cutoff = new_cut;
                            h_thresh = abs_sum - 2.0 * (cutoff - m) - 1e-4 * abs_sum.max(1.0);
                        }
                    } else if ha > max_skipped {
                        max_skipped = ha;
                    }
                }
                let opp_min = m + 0.5 * (abs_sum + min_abs_h);
                if opp_min < topk.pruned_min {
                    topk.pruned_min = opp_min;
                }
            } else {
                for (a, &h) in hs.iter().enumerate() {
                    let a2 = (a as u32) << 1;
                    if h >= h_thresh {
                        let c0 = (0.5 * (abs_sum - h)).max(0.0);
                        let new_cut = topk.push(m + c0, a2, p);
                        if new_cut < cutoff {
                            cutoff = new_cut;
                            h_thresh = abs_sum - 2.0 * (cutoff - m) - 1e-4 * abs_sum.max(1.0);
                        }
                    } else if h > max_skipped {
                        max_skipped = h;
                    }
                    let nh = -h;
                    if nh >= h_thresh {
                        let c1 = (0.5 * (abs_sum - nh)).max(0.0);
                        let new_cut = topk.push(m + c1, a2 | 1, p);
                        if new_cut < cutoff {
                            cutoff = new_cut;
                            h_thresh = abs_sum - 2.0 * (cutoff - m) - 1e-4 * abs_sum.max(1.0);
                        }
                    } else if nh > max_skipped {
                        max_skipped = nh;
                    }
                }
            }

            if max_skipped > f32::NEG_INFINITY {
                let skip_cost = m + (0.5 * (abs_sum - max_skipped)).max(0.0);
                if skip_cost < topk.pruned_min {
                    topk.pruned_min = skip_cost;
                }
            }
        }

        let new_active = self.assign_lanes(dim, offset);
        for k in 0..new_active {
            let code = self.lane_payload[k];
            let a = (code >> 1) as usize;
            let b = (code & 1) != 0;
            let sbase = k * n + offset;
            fill_first_order_masks(&mut self.sums[sbase..sbase + len], a, b);
        }
    }

    /// Expand 3rd+ valid children for one surviving parent `p` using the `FlipSet` best-first
    /// DAG over `self.flip.ranked` (already sorted ascending, starting with `(v0, i0)` and,
    /// for `Spc`, `(v1, i1)`). Pushes improvements live into `self.topk`, updates `cutoff`
    /// and `self.topk.pruned_min`, and returns the updated `cutoff`.
    #[inline(never)]
    fn expand_parent_flipsets(
        &mut self,
        p: usize,
        m: f32,
        mut cutoff: f32,
        require_even_parity: bool,
        hard_odd: bool,
    ) -> f32 {
        let FlipScratch { sets, queue, ranked, ranges, flips } = &mut self.flip;
        let topk = &mut self.topk;
        let reach = ranked.len();
        sets.clear();
        queue.clear();

        let m64 = f64::from(m) + 0.0;
        sets.push(FlipSet {
            metric: m64,
            prev: 0,
            rank: NO_FLIP,
            replaces: false,
            odd: false,
        });
        queue.push(Reverse((m64.to_bits(), 0)));

        while let Some(Reverse((_, index))) = queue.pop() {
            let set = sets[index as usize];
            let c = set.metric as f32;
            let matches = !require_even_parity || set.odd == hard_odd;
            let is_stage1 = if require_even_parity {
                set.rank == NO_FLIP || set.rank <= 1
            } else {
                set.rank == NO_FLIP || set.rank == 0
            };

            if matches && !is_stage1 {
                if c >= cutoff {
                    topk.fold_pruned(c);
                    break;
                }
                let start = flips.len() as u32;
                let (mut walk, mut replaced) = (set, false);
                while walk.rank != NO_FLIP {
                    if !replaced {
                        flips.push(ranked[usize::from(walk.rank)].1);
                    }
                    replaced = walk.replaces;
                    walk = sets[walk.prev as usize];
                }
                let s_idx = ranges.len() as u32;
                ranges.push((start, flips.len() as u32));
                cutoff = topk.push(c, RANGE_TAG | s_idx, p);
            } else if c >= cutoff && c >= topk.pruned_min {
                break;
            }

            let next = if set.rank == NO_FLIP { 0 } else { usize::from(set.rank) + 1 };
            if next < reach {
                let step = f64::from(ranked[next].0);
                let mut push = |metric: f64, replaces: bool, odd: bool| {
                    let val = metric + 0.0;
                    let idx = sets.len() as u32;
                    queue.push(Reverse((val.to_bits(), idx)));
                    sets.push(FlipSet {
                        metric: val,
                        prev: index,
                        rank: next as u16,
                        replaces,
                        odd,
                    });
                };
                push(set.metric + step, false, !set.odd);
                if set.rank != NO_FLIP {
                    let last = f64::from(ranked[next - 1].0);
                    push(set.metric + (step - last), true, set.odd);
                }
            }
        }
        cutoff
    }

    /// Exact Single Parity Check subtree `RM(d - 1, d)` (`d >= 2`):
    /// 1. Register-only Pass 1 finds each parent's parity and two weakest corners, pushing
    ///    1st-best and 2nd-best valid children straight into `topk`.
    /// 2. Pass 2 keeps `topk` intact and runs `expand_parent_flipsets` ONLY for parents
    ///    whose 2nd-best clears `cutoff` and that have at least one extra corner within
    ///    `bit_limit`, preserving 100% exact top-`L` and `pruned_min`.
    #[inline(never)]
    fn fork_spc(&mut self, dim: u32, offset: usize) {
        let len = 1usize << dim;
        let level_base = if dim == self.dims { 0 } else { self.level_base(dim) };
        self.topk.clear();

        // Pass 1: exact 1st- and 2nd-best valid SPC children per parent into the top-L heap.
        for p in 0..self.active {
            let m = self.metrics[p];
            let llrs: &[f32] = if dim == self.dims {
                &self.root_llrs[..len]
            } else {
                &self.llr_bank[level_base + p * len..level_base + (p + 1) * len]
            };
            let mut par = (llrs[0].to_bits() ^ llrs[1].to_bits()) & SIGN_BIT;
            let (mut v0, mut i0, mut v1, mut i1) = {
                let a0 = llrs[0].abs();
                let a1 = llrs[1].abs();
                if a0 <= a1 { (a0, 0u32, a1, 1u32) } else { (a1, 1u32, a0, 0u32) }
            };
            for x in 2..len {
                let l = llrs[x];
                par ^= l.to_bits() & SIGN_BIT;
                let a = l.abs();
                if a < v0 {
                    v1 = v0;
                    i1 = i0;
                    v0 = a;
                    i0 = x as u32;
                } else if a < v1 {
                    v1 = a;
                    i1 = x as u32;
                }
            }
            let odd = par != 0;
            self.p_par[p] = odd;
            self.p_i0[p] = i0;
            self.p_i1[p] = i1;
            self.p_v0[p] = v0;
            self.p_v1[p] = v1;

            let (base_c, base_mask, sec_c, sec_mask) = if odd {
                (m + v0, 1u32, m + v1, 2u32)
            } else {
                (m, 0u32, m + v0 + v1, 3u32)
            };
            self.p_second[p] = sec_c;
            self.topk.push(base_c, base_mask, p);
            self.topk.push(sec_c, sec_mask, p);
        }

        let mut cutoff = self.topk.cutoff();
        let k_max = self.list_size.saturating_sub(1);
        self.flip.ranges.clear();
        self.flip.flips.clear();

        // Pass 2: expand 3rd+ children ONLY for parents whose 2nd-best child cleared `cutoff`.
        for p in 0..self.active {
            if self.p_second[p] > cutoff
                || (self.p_second[p] == cutoff && self.topk.pruned_min <= cutoff)
            {
                continue;
            }
            let m = self.metrics[p];
            let odd = self.p_par[p];
            let v0 = self.p_v0[p];
            let v1 = self.p_v1[p];
            let i0 = self.p_i0[p] as usize;
            let i1 = self.p_i1[p] as usize;
            let llrs: &[f32] = if dim == self.dims {
                &self.root_llrs[..len]
            } else {
                &self.llr_bank[level_base + p * len..level_base + (p + 1) * len]
            };

            let budget = if cutoff.is_finite() {
                (cutoff - m).max(0.0) * (1.0 + 1e-5) + 1e-6
            } else {
                f32::INFINITY
            };
            let bit_limit = if odd { budget } else { budget - v0 };

            self.flip.ranked.clear();
            self.flip.ranked.push((v0, i0 as u32));
            self.flip.ranked.push((v1, i1 as u32));
            let mut outside_min = f32::INFINITY;
            for (x, &l) in llrs.iter().enumerate() {
                if x == i0 || x == i1 {
                    continue;
                }
                let a = l.abs();
                if k_max > 0 && a <= bit_limit {
                    self.flip.ranked.push((a, x as u32));
                } else if a < outside_min {
                    outside_min = a;
                }
            }

            if self.flip.ranked.len() == 2 {
                let out_cost = m + if odd { outside_min } else { v0 + outside_min };
                self.topk.fold_pruned(out_cost);
                continue;
            }

            if self.flip.ranked.len() - 2 > k_max {
                let extras = &mut self.flip.ranked[2..];
                extras.select_nth_unstable_by(k_max - 1, |a, b| cmp_nonneg_f32(a.0, b.0));
                for &(val, _) in &extras[k_max..] {
                    if val < outside_min {
                        outside_min = val;
                    }
                }
                self.flip.ranked.truncate(2 + k_max);
            }
            sort_mags_small(&mut self.flip.ranked[2..]);
            let out_cost = m + if odd { outside_min } else { v0 + outside_min };

            cutoff = self.expand_parent_flipsets(p, m, cutoff, true, odd);
            self.topk.fold_pruned(out_cost);
        }

        let new_active = self.assign_lanes(dim, offset);
        self.write_spc_free_signs(dim, offset, new_active);
    }

    /// Exact Rate-1 (`Free`) subtree `RM(d, d)`:
    /// 1st-best child is hard decision (`0`), 2nd-best flips the single weakest bit (`v0`).
    /// Pass 2 expands 3rd+ children per parent with `expand_parent_flipsets`.
    #[inline(never)]
    fn fork_free(&mut self, dim: u32, offset: usize) {
        let len = 1usize << dim;
        let level_base = if dim == self.dims { 0 } else { self.level_base(dim) };
        self.topk.clear();

        for p in 0..self.active {
            let m = self.metrics[p];
            let llrs: &[f32] = if dim == self.dims {
                &self.root_llrs[..len]
            } else {
                &self.llr_bank[level_base + p * len..level_base + (p + 1) * len]
            };
            let mut v0 = llrs[0].abs();
            let mut i0 = 0u32;
            for x in 1..len {
                let a = llrs[x].abs();
                if a < v0 {
                    v0 = a;
                    i0 = x as u32;
                }
            }
            self.p_i0[p] = i0;
            self.p_v0[p] = v0;
            self.p_second[p] = m + v0;
            self.topk.push(m, 0, p);
            self.topk.push(m + v0, 1, p);
        }

        let mut cutoff = self.topk.cutoff();
        let k_max = self.list_size.saturating_sub(1);
        self.flip.ranges.clear();
        self.flip.flips.clear();

        for p in 0..self.active {
            if self.p_second[p] > cutoff
                || (self.p_second[p] == cutoff && self.topk.pruned_min <= cutoff)
            {
                continue;
            }
            let m = self.metrics[p];
            let v0 = self.p_v0[p];
            let i0 = self.p_i0[p] as usize;
            let llrs: &[f32] = if dim == self.dims {
                &self.root_llrs[..len]
            } else {
                &self.llr_bank[level_base + p * len..level_base + (p + 1) * len]
            };

            let budget = if cutoff.is_finite() {
                (cutoff - m).max(0.0) * (1.0 + 1e-5) + 1e-6
            } else {
                f32::INFINITY
            };

            self.flip.ranked.clear();
            self.flip.ranked.push((v0, i0 as u32));
            let mut outside_min = f32::INFINITY;
            for (x, &l) in llrs.iter().enumerate() {
                if x == i0 {
                    continue;
                }
                let a = l.abs();
                if k_max > 0 && a <= budget {
                    self.flip.ranked.push((a, x as u32));
                } else if a < outside_min {
                    outside_min = a;
                }
            }

            if self.flip.ranked.len() == 1 {
                self.topk.fold_pruned(m + outside_min);
                continue;
            }

            if self.flip.ranked.len() - 1 > k_max {
                let extras = &mut self.flip.ranked[1..];
                extras.select_nth_unstable_by(k_max - 1, |a, b| cmp_nonneg_f32(a.0, b.0));
                for &(val, _) in &extras[k_max..] {
                    if val < outside_min {
                        outside_min = val;
                    }
                }
                self.flip.ranked.truncate(1 + k_max);
            }
            sort_mags_small(&mut self.flip.ranked[1..]);

            cutoff = self.expand_parent_flipsets(p, m, cutoff, false, false);
            self.topk.fold_pruned(m + outside_min);
        }

        let new_active = self.assign_lanes(dim, offset);
        self.write_spc_free_signs(dim, offset, new_active);
    }

    #[inline]
    fn finish_decode(&mut self) {
        self.order.clear();
        self.order.extend(0..self.active);
        sort_indices_by_metric(&mut self.order, &self.metrics);
    }
}

impl ListDecode for SclDecoder {
    fn decode(&mut self, y: &[f64], list_size: usize, subtrees: &[Subtree]) {
        assert!((1..=self.cap).contains(&list_size), "list size {list_size} needs a wider decoder");
        self.list_size = list_size;
        self.topk.limit = list_size;
        self.active = 1;
        self.metrics[0] = 0.0;
        self.topk.pruned_min = f32::INFINITY;
        for (dst, &r) in self.root_llrs.iter_mut().zip(y) {
            *dst = -r as f32;
        }
        self.step(self.dims, 0, 1, subtrees);
        self.finish_decode();
    }

    fn paths(&self) -> usize {
        self.active
    }

    fn metric(&self, rank: usize) -> f64 {
        f64::from(self.metrics[self.order[rank]])
    }

    fn word(&self, rank: usize, out: &mut Vec<bool>) {
        let lane = self.order[rank];
        let base = lane * self.n;
        out.clear();
        out.extend(self.sums[base..base + self.n].iter().map(|&m| m != 0));
    }

    fn pruned_min(&self) -> f64 {
        f64::from(self.topk.pruned_min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xorshift(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    /// Readings in (-4, 4) on a dyadic grid of 1/64, so that all costs are exact in `f32`.
    fn readings(n: usize, state: &mut u64) -> Vec<f64> {
        (0..n).map(|_| ((xorshift(state) % 511) as f64 - 255.0) / 64.0).collect()
    }

    /// The cost of every codeword of RM(r, m), cheapest first, with the codeword.
    fn all_codewords(r: u32, m: u32, y: &[f64]) -> (Vec<bool>, Vec<(f64, Vec<bool>)>) {
        let n = 1usize << m;
        let is_unfrozen: Vec<bool> = (0..n).map(|v: usize| v.count_ones() >= m - r).collect();
        let free: Vec<usize> = (0..n).filter(|&v| is_unfrozen[v]).collect();
        let mut words = Vec::with_capacity(1 << free.len());
        for message in 0u64..1 << free.len() {
            let mut word = vec![false; n];
            for (i, &v) in free.iter().enumerate() {
                word[v] = message >> i & 1 == 1;
            }
            let mut half = 1;
            while half < n {
                for block in word.chunks_exact_mut(2 * half) {
                    let (lo, hi) = block.split_at_mut(half);
                    lo.iter_mut().zip(hi.iter()).for_each(|(a, &b)| *a ^= b);
                }
                half *= 2;
            }
            let cost: f64 = word.iter().zip(y).filter(|&(&c, &l)| c != (l > 0.0)).map(|(_, l)| l.abs()).sum();
            words.push((cost, word));
        }
        words.sort_by(|a, b| a.0.total_cmp(&b.0));
        (is_unfrozen, words)
    }

    #[test]
    fn classifies_spc_subtrees() {
        // RM(2, 3): only vertex 0 is frozen.
        let is_unfrozen: Vec<bool> = (0..8).map(|v| v != 0).collect();
        assert_eq!(classify_subtrees(&is_unfrozen)[1], Subtree::Spc);
        // RM(1, 2): single parity check on 4 vertices (also classified as Spc).
        let is_unfrozen: Vec<bool> = (0..4).map(|v| v != 0).collect();
        assert_eq!(classify_subtrees(&is_unfrozen)[1], Subtree::Spc);
        // RM(2, 4) = (RM(1, 3) | RM(2, 3)): FirstOrder left half, Spc right half.
        let is_unfrozen: Vec<bool> = (0..16u32).map(|v| v.count_ones() >= 2).collect();
        let subtrees = classify_subtrees(&is_unfrozen);
        assert_eq!((subtrees[1], subtrees[2], subtrees[3]), (Subtree::Mixed, Subtree::FirstOrder, Subtree::Spc));
        // RM(3, 3): every vertex is unfrozen.
        assert_eq!(classify_subtrees(&vec![true; 8])[1], Subtree::Free);
    }

    /// On a lone `Spc` subtree the list is exactly the cheapest even-weight words, and
    /// `pruned_min` is exactly the cost of the next one.
    #[test]
    fn spc_fork_keeps_the_cheapest_words() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        for m in [2u32, 3, 4] {
            for _ in 0..40 {
                let y = readings(1 << m, &mut state);
                let (is_unfrozen, words) = all_codewords(m - 1, m, &y);
                let subtrees = classify_subtrees(&is_unfrozen);
                assert_eq!(subtrees[1], Subtree::Spc);
                for list_size in [1usize, 2, 3, 4, 8, 16, 32] {
                    let mut decoder = new_list_decoder(m, list_size);
                    decoder.decode(&y, list_size, &subtrees);
                    let kept = list_size.min(words.len());
                    assert_eq!(decoder.paths(), kept);
                    let mut word = Vec::new();
                    for (rank, expected) in words.iter().enumerate().take(kept) {
                        assert_eq!(decoder.metric(rank), expected.0, "m={m} L={list_size} rank={rank}");
                        decoder.word(rank, &mut word);
                        let cost: f64 =
                            word.iter().zip(&y).filter(|&(&c, &l)| c != (l > 0.0)).map(|(_, l)| l.abs()).sum();
                        assert_eq!(cost, expected.0);
                        assert_eq!(word.iter().filter(|&&b| b).count() % 2, 0);
                    }
                    let next = words.get(kept).map_or(f64::INFINITY, |w| w.0);
                    assert_eq!(decoder.pruned_min(), next, "m={m} L={list_size}");
                }
            }
        }
    }

    /// On a lone `Free` subtree the list is exactly the cheapest words overall, and
    /// `pruned_min` is exactly the cost of the next one.
    #[test]
    fn free_fork_keeps_the_cheapest_words() {
        let mut state = 0xD1B5_4A32_D192_ED03u64;
        for m in [2u32, 3] {
            for _ in 0..40 {
                let y = readings(1 << m, &mut state);
                let (is_unfrozen, words) = all_codewords(m, m, &y);
                let subtrees = classify_subtrees(&is_unfrozen);
                assert_eq!(subtrees[1], Subtree::Free);
                for list_size in [1usize, 2, 3, 4, 8, 16, 32] {
                    let mut decoder = new_list_decoder(m, list_size);
                    decoder.decode(&y, list_size, &subtrees);
                    let kept = list_size.min(words.len());
                    assert_eq!(decoder.paths(), kept);
                    let mut word = Vec::new();
                    for (rank, expected) in words.iter().enumerate().take(kept) {
                        assert_eq!(decoder.metric(rank), expected.0, "m={m} L={list_size} rank={rank}");
                        decoder.word(rank, &mut word);
                        let cost: f64 =
                            word.iter().zip(&y).filter(|&(&c, &l)| c != (l > 0.0)).map(|(_, l)| l.abs()).sum();
                        assert_eq!(cost, expected.0);
                    }
                    let next = words.get(kept).map_or(f64::INFINITY, |w| w.0);
                    assert_eq!(decoder.pruned_min(), next, "m={m} L={list_size}");
                }
            }
        }
    }

    /// With `Spc` / `Free` subtrees below other forks: every path is a distinct codeword whose
    /// metric is its cost, and no codeword outside the list costs less than `pruned_min`.
    #[test]
    fn list_with_spc_subtrees_is_sound() {
        let mut state = 0x0123_4567_89AB_CDEFu64;
        for (r, m) in [(2u32, 4u32), (3, 4), (2, 5)] {
            for _ in 0..20 {
                let y = readings(1 << m, &mut state);
                let (is_unfrozen, words) = all_codewords(r, m, &y);
                let subtrees = classify_subtrees(&is_unfrozen);
                assert!(subtrees.contains(&Subtree::Spc));
                for list_size in [1usize, 2, 4, 8, 16, 32] {
                    let mut decoder = new_list_decoder(m, list_size);
                    decoder.decode(&y, list_size, &subtrees);
                    let mut listed: Vec<Vec<bool>> = Vec::new();
                    let mut word = Vec::new();
                    for rank in 0..decoder.paths() {
                        decoder.word(rank, &mut word);
                        let found = words.iter().find(|w| w.1 == word).expect("a codeword");
                        assert_eq!(decoder.metric(rank), found.0, "RM({r},{m}) L={list_size}");
                        assert!(!listed.contains(&word));
                        listed.push(word.clone());
                    }
                    let outside = words.iter().find(|w| !listed.contains(&w.1)).map_or(f64::INFINITY, |w| w.0);
                    assert!(decoder.pruned_min() <= outside, "RM({r},{m}) L={list_size}");
                }
            }
        }
    }
}
