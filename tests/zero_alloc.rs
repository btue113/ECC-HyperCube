//! Decoding allocates nothing once the caller's scratch (and output) have grown to the code's
//! sizes. A counting global allocator checks every decoder that promises this.
use ecc_hypercube::{EgCyclic, GldpcRate, HypercubeGldpc, ReedMuller, RmScratch, SoftDecision};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local!(static ALLOCS: Cell<usize> = const { Cell::new(0) });

// SAFETY: forwards every call to the system allocator unchanged; only counts this thread's
// allocations (tests run on several threads).
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        System.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn allocations(f: impl FnOnce()) -> usize {
    let before = ALLOCS.with(Cell::get);
    f();
    ALLOCS.with(Cell::get) - before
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

/// Noisy BPSK LLRs (every third word pure noise, the decoders' worst case).
fn words(cw: impl Fn(&mut Rng) -> Vec<bool>, count: usize, sigma: f64, seed: u64) -> Vec<Vec<f64>> {
    let mut rng = Rng(seed);
    (0..count)
        .map(|i| {
            let c = cw(&mut rng);
            c.iter()
                .map(|&b| {
                    let s = if i % 3 == 2 {
                        0.0
                    } else if b {
                        1.0
                    } else {
                        -1.0
                    };
                    2.0 / (sigma * sigma) * (s + sigma * rng.gaussian())
                })
                .collect()
        })
        .collect()
}

#[test]
fn rm_ensemble_into_allocates_nothing_when_warm() {
    for &(r, m, copies, list, sigma) in &[
        (3u32, 7u32, 8usize, 4usize, 0.95),
        (4, 8, 8, 4, 0.85),
        (4, 9, 16, 4, 1.0),
    ] {
        let rm = ReedMuller::new(r, m).unwrap();
        let k = rm.message_len();
        let ws = words(
            |g| {
                rm.encode(&(0..k).map(|_| g.next() & 1 == 1).collect::<Vec<_>>())
                    .unwrap()
            },
            600,
            sigma,
            7,
        );
        let (mut scratch, mut out) = (RmScratch::new(), SoftDecision::default());
        // warm-up: the scratch's pools and list buffers grow to their working sizes
        for y in &ws[..500] {
            rm.decode_soft_ensemble_checked_into(y, list, copies, &mut scratch, &mut out)
                .unwrap();
        }
        let n = allocations(|| {
            for y in &ws[500..] {
                rm.decode_soft_ensemble_checked_into(y, list, copies, &mut scratch, &mut out)
                    .unwrap();
            }
        });
        assert_eq!(
            n, 0,
            "RM({r}, {m}) {copies}x{list}: {n} allocations in 100 warm decodes"
        );
    }
}

#[test]
fn gldpc_decode_into_scratch_allocates_nothing() {
    let code = HypercubeGldpc::new(1024, GldpcRate::Rate1_2).unwrap();
    let k = code.message_len();
    let ws = words(
        |g| {
            code.encode(&(0..k).map(|_| g.next() & 1 == 1).collect::<Vec<_>>())
                .unwrap()
        },
        30,
        0.75,
        9,
    );
    let ys: Vec<Vec<f32>> = ws
        .iter()
        .map(|w| w.iter().map(|&v| v as f32).collect())
        .collect();
    let mut scratch = code.scratch();
    code.decode_into_scratch(&ys[0], 50, &mut scratch).unwrap();
    let n = allocations(|| {
        for y in &ys {
            code.decode_into_scratch(y, 50, &mut scratch).unwrap();
        }
    });
    assert_eq!(n, 0);
    // the rescue path too: pure noise never converges, so every attempt runs
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let noise: Vec<f32> = (0..code.codeword_len())
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 40) as f32 / (1u64 << 23) as f32 * 8.0 - 4.0
        })
        .collect();
    let n = allocations(|| {
        for y in ys.iter().chain([&noise]) {
            code.decode_with_rescue_into_scratch(y, 50, 64, 5, &mut scratch)
                .unwrap();
        }
    });
    assert_eq!(n, 0);
}

#[test]
fn eg_cyclic_decode_packed_allocates_nothing() {
    let eg = EgCyclic::new(5).unwrap();
    let mut rng = Rng(3);
    let msg: Vec<u64> = (0..eg.message_words_len()).map(|_| rng.next()).collect();
    let mut clean = vec![0u64; eg.words_len()];
    eg.encode_packed(&msg, &mut clean).unwrap();
    let blocks: Vec<Vec<u64>> = (0..50)
        .map(|_| {
            let mut w = clean.clone();
            for _ in 0..12 {
                let b = (rng.next() % eg.codeword_len() as u64) as usize;
                w[b / 64] ^= 1 << (b % 64);
            }
            w
        })
        .collect();
    let mut blocks = blocks;
    let n = allocations(|| {
        for w in &mut blocks {
            let _ = eg.decode_packed(w).unwrap();
        }
    });
    assert_eq!(n, 0);
}
