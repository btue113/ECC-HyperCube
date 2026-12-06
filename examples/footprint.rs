//! Memory footprint of each code: heap bytes for its tables, its decoder scratch, lazily built
//! state, and the peak during a decode, measured with a counting allocator.
//!
//! ```sh
//! cargo run --release --example footprint > docs/wer/footprint.csv
//! ```
//!
//! Columns: `tables` = heap held by the code after construction; `scratch` = heap held by one
//! caller-owned scratch (`scratch()`, or an `RmScratch` after 40 warm-up decodes, when it has grown to
//! its working size); `lazy` = heap the code itself keeps after those decodes (tables built on first use);
//! `decode_peak` = the most heap held at once during one decode, above what was held before it;
//! `decode_allocs` = allocations in one decode with warm scratch. Struct sizes on the stack
//! (`size_of`) are small and left out. Words are noisy (Eb/N0 near each code's WER 1e-4) so the
//! decoders do real work; for the RM ensemble the worst case (pure noise) is measured too.
use ecc_hypercube::{Ag3LineCode, EgCyclic, GldpcRate, HypercubeGldpc, ReedMuller, RmScratch};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering::Relaxed};

struct Counting;

static LIVE: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicIsize = AtomicIsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: forwards every call to the system allocator unchanged; only counts bytes.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let live = LIVE.fetch_add(layout.size() as isize, Relaxed) + layout.size() as isize;
        PEAK.fetch_max(live, Relaxed);
        ALLOCS.fetch_add(1, Relaxed);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size() as isize, Relaxed);
        System.dealloc(ptr, layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let live = LIVE.fetch_add(new_size as isize - layout.size() as isize, Relaxed)
            + new_size as isize
            - layout.size() as isize;
        PEAK.fetch_max(live, Relaxed);
        ALLOCS.fetch_add(1, Relaxed);
        System.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn live() -> isize {
    LIVE.load(Relaxed)
}

/// Runs `f` and returns (heap held afterwards, peak above the start, allocations).
fn measure<T>(f: impl FnOnce() -> T) -> (T, isize, isize, usize) {
    let start = live();
    PEAK.store(start, Relaxed);
    let a0 = ALLOCS.load(Relaxed);
    let out = f();
    (
        out,
        live() - start,
        PEAK.load(Relaxed) - start,
        ALLOCS.load(Relaxed) - a0,
    )
}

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

fn llrs(cw: &[bool], db: f64, k: usize, noise_only: bool, rng: &mut Rng) -> Vec<f64> {
    let n = cw.len();
    let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt();
    let scale = 2.0 / (sigma * sigma);
    cw.iter()
        .map(|&b| {
            scale
                * (if noise_only {
                    0.0
                } else if b {
                    1.0
                } else {
                    -1.0
                } + sigma * rng.gaussian())
        })
        .collect()
}

fn row(code: &str, tables: isize, scratch: isize, lazy: isize, peak: isize, allocs: usize) {
    println!("\"{code}\",{tables},{scratch},{lazy},{peak},{allocs}");
}

fn main() {
    let mut rng = Rng(0xF007_9417);
    println!("code,tables,scratch,lazy,decode_peak,decode_allocs");

    for s in [4u32, 5, 6] {
        let (eg, tables, _, _) = measure(|| EgCyclic::new(s).unwrap());
        let (n, k, w) = (eg.codeword_len(), eg.message_len(), eg.words_len());
        let mut msg = vec![0u64; eg.message_words_len()];
        for x in &mut msg {
            *x = rng.next();
        }
        let mut cw = vec![0u64; w];
        eg.encode_packed(&msg, &mut cw).unwrap();
        for _ in 0..eg.guaranteed_flips() {
            let b = (rng.next() % n as u64) as usize;
            cw[b / 64] ^= 1 << (b % 64);
        }
        let ((), _, peak, allocs) = measure(|| {
            eg.decode_packed(&mut cw).unwrap();
        });
        row(
            &format!("EgCyclic ({n}, {k}) decode_packed"),
            tables,
            0,
            0,
            peak,
            allocs,
        );
    }

    for (r, m, copies, list, db) in [
        (3u32, 7u32, 8usize, 4usize, 3.5),
        (4, 8, 8, 4, 3.6),
        (4, 9, 16, 4, 2.7),
    ] {
        let (rm, tables, _, _) = measure(|| ReedMuller::new(r, m).unwrap());
        let (n, k) = (rm.block_len(), rm.message_len());
        let word = |noise_only: bool, rng: &mut Rng| {
            let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
            llrs(&rm.encode(&msg).unwrap(), db, k, noise_only, rng)
        };
        // warm-up: grow the scratch to its working size and let the code build any lazy tables,
        // on noisy and pure-noise words; then split what stays into scratch and code-held state
        let start = live();
        let mut scratch = RmScratch::new();
        for noise_only in [false, true] {
            for _ in 0..20 {
                let y = word(noise_only, &mut rng);
                drop(rm.decode_soft_ensemble_checked_with_scratch(&y, list, copies, &mut scratch));
            }
        }
        let held = live() - start;
        drop(scratch);
        let lazy = live() - start;
        let scratch_bytes = held - lazy;
        // measured decodes, on a fresh scratch warmed the same way
        let mut scratch = RmScratch::new();
        for noise_only in [false, true] {
            for _ in 0..20 {
                let y = word(noise_only, &mut rng);
                drop(rm.decode_soft_ensemble_checked_with_scratch(&y, list, copies, &mut scratch));
            }
        }
        let (mut peak, mut allocs) = (0isize, 0usize);
        for noise_only in [false, true] {
            for _ in 0..20 {
                let y = word(noise_only, &mut rng);
                let (_, _, p, a) = measure(|| {
                    drop(rm.decode_soft_ensemble_checked_with_scratch(
                        &y,
                        list,
                        copies,
                        &mut scratch,
                    ));
                });
                peak = peak.max(p);
                allocs = allocs.max(a);
            }
        }
        row(
            &format!("RM ensemble {copies}×{list} ({n}, {k})"),
            tables,
            scratch_bytes,
            lazy,
            peak,
            allocs,
        );
    }

    for n in [512usize, 1024, 2048] {
        let (code, tables, _, _) = measure(|| HypercubeGldpc::new(n, GldpcRate::Rate1_2).unwrap());
        let k = code.message_len();
        let (mut scratch, scratch_bytes, _, _) = measure(|| code.scratch());
        let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
        let y: Vec<f32> = llrs(&code.encode(&msg).unwrap(), 1.0, k, false, &mut rng)
            .iter()
            .map(|&v| v as f32)
            .collect();
        let (_, lazy, _, _) = measure(|| code.decode_into_scratch(&y, 50, &mut scratch).unwrap());
        let (_, _, peak, allocs) =
            measure(|| code.decode_into_scratch(&y, 50, &mut scratch).unwrap());
        row(
            &format!("HypercubeGldpc ({n}, {k}) decode_into_scratch"),
            tables,
            scratch_bytes,
            lazy,
            peak,
            allocs,
        );
    }

    {
        let (code, tables, _, _) = measure(Ag3LineCode::frob9_512);
        let (n, k) = (code.codeword_len(), code.message_len());
        let (mut scratch, scratch_bytes, _, _) = measure(|| code.scratch());
        let msg: Vec<bool> = (0..k).map(|_| rng.next() & 1 == 1).collect();
        let y: Vec<f32> = llrs(&code.encode(&msg).unwrap(), 1.5, k, false, &mut rng)
            .iter()
            .map(|&v| v as f32)
            .collect();
        let (_, lazy, _, _) = measure(|| code.decode_into_scratch(&y, 50, &mut scratch).unwrap());
        let (_, _, peak, allocs) =
            measure(|| code.decode_into_scratch(&y, 50, &mut scratch).unwrap());
        row(
            &format!("Ag3LineCode ({n}, {k}) decode_into_scratch"),
            tables,
            scratch_bytes,
            lazy,
            peak,
            allocs,
        );
    }
}
