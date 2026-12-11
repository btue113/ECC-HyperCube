//! Cyclic Euclidean Geometry codes `EG(2, 2^s)` on the `2s`-dimensional Boolean hypercube.
//!
//! Splits each non-zero corner address in `{1, …, 2^(2s) - 1}` into `(X, Y) ∈ GF(2^s)^2 \ {(0, 0)}`
//! and enforces even parity on every affine line `aX + bY = 1` not passing through the origin
//! (Weldon 1966/1967, Rudolph 1967, Lin 1968, Kasami–Lin–Peterson 1968).
//!
//! # Parameters (`n = 4^s - 1`, `k = 4^s - 3^s`, `q = 2^s` orthogonal votes per bit)
//!
//! | `s` | `(n, k)` | Rate | Votes/bit `q` | Guaranteed flips `t = q/2` | Shift table |
//! | :-: | :---: | :---: | :-: | :-: | :---: |
//! | 2 | `(15, 7)` | 46.7% | 4 | 2 | 16 B |
//! | 3 | `(63, 37)` | 58.7% | 8 | 4 | 32 B |
//! | 4 | `(255, 175)` | 68.6% | 16 | 8 | 64 B |
//! | 5 | `(1023, 781)` | 76.3% | 32 | 16 | 128 B |
//! | 6 | `(4095, 3367)` | 82.2% | 64 | 32 | 256 B |
//!
//! Because `GF(4^s)*` acts sharply transitively on all `4^s - 1` non-origin lines, every line is a
//! cyclic shift of a single `q`-point base line. That lets the decoder:
//!
//! 1. Store only `q` shift offsets (no `O(n · q)` incidence tables).
//! 2. Bit-slice **within a single codeword** (`[u64; W]`, zero batching delay) for fast clean-block
//!    early exit and multi-stage speculative parallel threshold peeling.
//! 3. Roll back on hard frames to `O(1)`-bucketed max-fails-first sequential peeling
//!    (Kou–Lin–Fossorier 2001).
//!
//! All methods take `&self` with no internal lock and can be shared freely across threads.

use alloc::{vec, vec::Vec};
use crate::{Bits, Error};

const MAX_WORDS: usize = 64; // up to s = 6 (n = 4095 = 64 * 64 - 1)
const MAX_N: usize = 4095; // up to s = 6 (n = 4^6 - 1)
const MAX_Q: usize = 64; // up to s = 6 (q = 64)
/// Soft decoding: a block's median |LLR| maps into `[SOFT_MEDIAN_Q, 2 · SOFT_MEDIAN_Q)` integer units.
const SOFT_MEDIAN_Q: f32 = 64.0;
/// Soft decoding: channel values are clamped to `±SOFT_CH_CAP` (64–128 × the median |LLR|).
const SOFT_CH_CAP: i32 = 8192;

#[inline(always)]
fn wrap_add(a: usize, b: usize, n: usize) -> usize {
    let s = a + b;
    if s >= n {
        s - n
    } else {
        s
    }
}

fn poly_deg(p: &[u64]) -> Option<usize> {
    for (wi, &w) in p.iter().enumerate().rev() {
        if w != 0 {
            return Some(wi * 64 + 63 - w.leading_zeros() as usize);
        }
    }
    None
}

fn poly_xor_shift(dst: &mut [u64], src: &[u64], shift: usize) {
    let ws = shift >> 6;
    let bs = shift & 63;
    let Some(sd) = poly_deg(src) else { return };
    let top_w = sd >> 6;
    if bs == 0 {
        for i in 0..=top_w {
            dst[i + ws] ^= src[i];
        }
    } else {
        for i in 0..=top_w {
            dst[i + ws] ^= src[i] << bs;
            if i + ws + 1 < dst.len() {
                dst[i + ws + 1] ^= src[i] >> (64 - bs);
            }
        }
    }
}

fn poly_divmod(num: &[u64], den: &[u64]) -> (Vec<u64>, Vec<u64>) {
    let mut rem = num.to_vec();
    let mut quo = vec![0u64; num.len()];
    let dd = poly_deg(den).expect("division by zero polynomial");
    while let Some(rd) = poly_deg(&rem) {
        if rd < dd {
            break;
        }
        let sh = rd - dd;
        quo[sh >> 6] |= 1u64 << (sh & 63);
        poly_xor_shift(&mut rem, den, sh);
    }
    (quo, rem)
}

fn poly_gcd(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut x = a.to_vec();
    let mut y = b.to_vec();
    while poly_deg(&y).is_some() {
        let (_, r) = poly_divmod(&x, &y);
        x = y;
        y = r;
    }
    x
}

fn primitive_poly(m: u32) -> usize {
    match m {
        4 => 0b10011,
        6 => 0b1000011,
        8 => 0b100011101,
        10 => 0b10000001001,
        12 => 0x1053,
        _ => unreachable!("s validated in 2..=6"),
    }
}

/// Result of decoding an [`EgCyclic`] codeword via the `Bits` API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgDecision {
    /// Decoded systematic message bits (length `k`).
    pub message: Bits,
    /// Decoded codeword bits (length `n`, with parity at `0..parity_len` and message at `parity_len..n`).
    /// Unchanged from the received word when `converged` is `false`.
    pub codeword: Bits,
    /// `true` iff decoding found a valid codeword (all `n` affine-line parity checks hold) within
    /// [`EgCyclic::max_accepted_flips`] (`< 1.25 * q`).
    ///
    /// Note that `converged == true` guarantees a *valid* codeword, not necessarily the
    /// transmitted one: past the guaranteed radius `t = q / 2` (especially for smaller `s <= 4`),
    /// another codeword can sit closer to the received word than the one sent.
    pub converged: bool,
    /// Number of bits flipped relative to the received word (`0` when `converged` is `false`).
    pub flips: usize,
}

/// Result of in-place packed decoding via [`EgCyclic::decode_packed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EgPackedDecision {
    /// `true` iff decoding found a valid codeword within [`EgCyclic::max_accepted_flips`]
    /// (`< 1.25 * q`). Guarantees a valid codeword, not necessarily the transmitted one past
    /// `t = q / 2`.
    pub converged: bool,
    /// Number of bits flipped relative to the received word (`0` when `converged` is `false`).
    pub flips: usize,
    /// `true` if the speculative intra-block bit-sliced stages rolled back to sequential peeling.
    pub used_peel: bool,
}

/// Result of soft-decision decoding via [`EgCyclic::decode_soft`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgSoftDecision {
    /// Decoded systematic message bits (length `k`). Filled in even when `converged` is
    /// `false` (from the last iteration's hard decision), so check `converged` first.
    pub message: Bits,
    /// Decoded codeword bits (length `n`, parity at `0..parity_len`, message at `parity_len..n`).
    pub codeword: Bits,
    /// `true` iff all `n` affine-line parity checks held.
    pub converged: bool,
    /// Number of flooding iterations executed (`0` when hard decisions already satisfied all checks).
    pub iters: usize,
}

/// Result of zero-allocation soft-decision decoding via [`EgCyclic::decode_soft_into`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EgSoftPackedDecision {
    /// `true` iff all `n` affine-line parity checks held.
    pub converged: bool,
    /// Number of flooding iterations executed (`0` when hard decisions already satisfied all checks).
    pub iters: usize,
}

/// Reusable scratch buffers for zero-allocation soft decoding with [`EgCyclic`].
#[derive(Debug, Clone)]
pub struct EgSoftScratch {
    n: usize,
    q: usize,
    ch_i32: Vec<i32>,
    post_i16: Vec<i16>,
    post_next_i32: Vec<i32>,
    m1_i16: Vec<i16>,
    m2_i16: Vec<i16>,
    sm1_i16: Vec<i16>,
    sm2_i16: Vec<i16>,
    m1_idx: Vec<u8>,
    idx_new: Vec<u8>,
    par: Vec<u8>,
    par_new: Vec<u8>,
    signs: Vec<u8>,
}

impl EgSoftScratch {
    /// Allocates soft-decoder scratch buffers sized for `code`.
    pub fn new(code: &EgCyclic) -> Self {
        let n = code.codeword_len();
        let q = code.votes_per_bit();
        Self {
            n,
            q,
            ch_i32: vec![0; n],
            post_i16: vec![0; 2 * n],
            post_next_i32: vec![0; 2 * n],
            m1_i16: vec![0; n],
            m2_i16: vec![0; n],
            sm1_i16: vec![0; n],
            sm2_i16: vec![0; n],
            m1_idx: vec![0; n],
            idx_new: vec![0; n],
            par: vec![0; n],
            par_new: vec![0; n],
            signs: vec![0; n * q],
        }
    }
}

/// Cyclic Euclidean Geometry code `EG(2, 2^s)` (`s = 2..=6`).
///
/// ```
/// use ecc_hypercube::EgCyclic;
///
/// let eg = EgCyclic::new(4).unwrap(); // (255, 175), 68.6% rate, fixes >= 8 flips
/// let msg: Vec<bool> = (0..eg.message_len()).map(|i| i % 3 == 0).collect();
/// let mut rx = eg.encode(&msg).unwrap();
/// for pos in [1, 17, 42, 88, 129, 170, 211, 250] {
///     rx[pos] ^= true;
/// }
/// let dec = eg.decode(&rx).unwrap();
/// assert!(dec.converged);
/// assert_eq!(dec.message, msg);
/// ```
#[derive(Debug, Clone)]
pub struct EgCyclic {
    s: u32,
    n: usize,
    k: usize,
    parity_len: usize,
    q: usize,
    words: usize,
    msg_words: usize,
    last_mask: u64,
    /// `d[0..q]`: sorted offsets of the base affine line (line `l` contains `(l + d[j]) % n`).
    d: Vec<u16>,
    /// `r[0..q]`: sorted reverse offsets `(n - d[j]) % n` (corner `c` sits on `(c + r[j]) % n`).
    r: Vec<u16>,
    /// Strictly descending speculative bit-sliced peel thresholds.
    stages: [usize; 5],
    stage_len: usize,
    /// Cyclic generator polynomial `g(X)` of degree `parity_len = 3^s - 1`.
    gen_poly: Vec<u64>,
}

impl EgCyclic {
    /// Constructs `EG(2, 2^s)` of block length `n = 4^s - 1` and message length `k = 4^s - 3^s`.
    ///
    /// Supports `s` in `2..=6` (`n = 15, 63, 255, 1023, 4095`).
    pub fn new(s: u32) -> Result<Self, Error> {
        if !(2..=6).contains(&s) {
            return Err(Error::Unsupported(
                "EgCyclic supports s in 2..=6 (block lengths 15, 63, 255, 1023, 4095)",
            ));
        }
        let m = 2 * s;
        let n = (1usize << m) - 1;
        let q = 1usize << s;
        let poly = primitive_poly(m);

        let mut els = vec![0usize; n];
        let mut log = vec![0usize; n + 1];
        let mut x = 1usize;
        for (i, slot) in els.iter_mut().enumerate() {
            *slot = x;
            log[x] = i;
            x <<= 1;
            if x & (1 << m) != 0 {
                x ^= poly;
            }
        }
        let step = q + 1;
        let mut d: Vec<u16> = (0..q)
            .map(|i| {
                let c_val = if i == 0 { 0 } else { els[(i - 1) * step] };
                let pt = if c_val == 0 {
                    1
                } else {
                    1 ^ els[(log[c_val] + 1) % n]
                };
                log[pt] as u16
            })
            .collect();
        d.sort_unstable();
        let mut r: Vec<u16> = d.iter().map(|&dj| ((n - dj as usize) % n) as u16).collect();
        r.sort_unstable();

        // Generator polynomial g(X) = (X^n + 1) / gcd(X^n + 1, sum X^((n - d_j) % n)).
        let poly_words = n / 64 + 2;
        let mut xn1 = vec![0u64; poly_words];
        xn1[0] = 1;
        xn1[n >> 6] |= 1u64 << (n & 63);
        let mut lstar = vec![0u64; poly_words];
        for &rj in &r {
            let idx = rj as usize;
            lstar[idx >> 6] |= 1u64 << (idx & 63);
        }
        let h = poly_gcd(&xn1, &lstar);
        let (gen_poly, rem) = poly_divmod(&xn1, &h);
        debug_assert!(poly_deg(&rem).is_none());
        let parity_len = poly_deg(&gen_poly).expect("non-zero generator polynomial");
        debug_assert_eq!(parity_len, 3usize.pow(s) - 1);
        let k = n - parity_len;

        let words = n.div_ceil(64);
        let msg_words = k.div_ceil(64);
        let rem_bits = n & 63;
        let last_mask = if rem_bits == 0 {
            u64::MAX
        } else {
            (1u64 << rem_bits) - 1
        };

        // Strictly descending, duplicate-free threshold schedule down to `q / 2 + 1`.
        let t_min = q / 2 + 1;
        let raw_stages = if q == 4 {
            [4, 3, 0, 0, 0]
        } else {
            [
                (3 * q / 4).max(t_min),
                (5 * q / 8).max(t_min),
                (9 * q / 16).max(t_min),
                (t_min + 1).min(q),
                t_min,
            ]
        };
        let mut stages = [0usize; 5];
        let mut stage_len = 0usize;
        for &th in &raw_stages {
            if th >= t_min && (stage_len == 0 || th < stages[stage_len - 1]) {
                stages[stage_len] = th;
                stage_len += 1;
            }
        }

        Ok(Self {
            s,
            n,
            k,
            parity_len,
            q,
            words,
            msg_words,
            last_mask,
            d,
            r,
            stages,
            stage_len,
            gen_poly,
        })
    }

    /// Field extension parameter `s` (`n = 4^s - 1`, `q = 2^s`).
    #[inline]
    pub fn s(&self) -> u32 {
        self.s
    }

    /// Block length `n = 4^s - 1`.
    #[inline]
    pub fn codeword_len(&self) -> usize {
        self.n
    }

    /// Message length `k = 4^s - 3^s`.
    #[inline]
    pub fn message_len(&self) -> usize {
        self.k
    }

    /// Parity length `n - k = 3^s - 1`.
    #[inline]
    pub fn parity_len(&self) -> usize {
        self.parity_len
    }

    /// Number of orthogonal affine lines through every bit (`q = 2^s`).
    #[inline]
    pub fn votes_per_bit(&self) -> usize {
        self.q
    }

    /// Worst-case guaranteed correctable bit flips (`q / 2`, minimum distance `>= q + 1`).
    #[inline]
    pub fn guaranteed_flips(&self) -> usize {
        self.q / 2
    }

    /// Maximum flip count accepted for a decoded codeword (`(5 * q) / 4 - 1`, i.e. `< 1.25 * q`).
    ///
    /// Any candidate codeword requiring more flips than this is rejected as an uncorrectable
    /// failure (`converged = false`), preventing distant misdecodes far beyond the error bound
    /// (for example `>= 40` flips at `s = 5`) from being reported as converged.
    #[inline]
    pub fn max_accepted_flips(&self) -> usize {
        (5 * self.q) / 4 - 1
    }

    /// Number of `u64` words needed to hold one packed codeword (`ceil(n / 64)`).
    #[inline]
    pub fn words_len(&self) -> usize {
        self.words
    }

    /// Number of `u64` words needed to hold one packed message (`ceil(k / 64)`).
    #[inline]
    pub fn message_words_len(&self) -> usize {
        self.msg_words
    }

    /// Code rate `k / n`.
    #[inline]
    pub fn rate(&self) -> f64 {
        self.k as f64 / self.n as f64
    }

    /// Systematic cyclic encoding of `k` message bits into an `n`-bit codeword
    /// (parity at `0..parity_len`, message at `parity_len..n`).
    pub fn encode(&self, message: &[bool]) -> Result<Bits, Error> {
        if message.len() != self.k {
            return Err(Error::Length {
                expected: self.k,
                got: message.len(),
            });
        }
        let mut msg_w = [0u64; MAX_WORDS];
        for (i, &b) in message.iter().enumerate() {
            if b {
                msg_w[i >> 6] |= 1u64 << (i & 63);
            }
        }
        let mut cw_w = [0u64; MAX_WORDS];
        self.encode_packed(&msg_w[..self.msg_words], &mut cw_w[..self.words])?;
        Ok((0..self.n)
            .map(|c| (cw_w[c >> 6] >> (c & 63)) & 1 != 0)
            .collect())
    }

    /// Systematic cyclic encoding on packed LSB-first `u64` slices (zero heap allocation).
    ///
    /// `message` must have length [`Self::message_words_len`] (bits `0..k`) and `out_codeword`
    /// must have length [`Self::words_len`] (bits `0..n`).
    pub fn encode_packed(&self, message: &[u64], out_codeword: &mut [u64]) -> Result<(), Error> {
        if message.len() != self.msg_words {
            return Err(Error::Length {
                expected: self.msg_words,
                got: message.len(),
            });
        }
        if out_codeword.len() != self.words {
            return Err(Error::Length {
                expected: self.words,
                got: out_codeword.len(),
            });
        }
        let mut out = [0u64; MAX_WORDS];
        let ps = self.parity_len;
        let ws = ps >> 6;
        let bs = ps & 63;
        let top_k_bits = self.k & 63;
        let msg_last_mask = if top_k_bits == 0 {
            u64::MAX
        } else {
            (1u64 << top_k_bits) - 1
        };
        for (i, &word_val) in message.iter().enumerate() {
            let v = if i + 1 == self.msg_words {
                word_val & msg_last_mask
            } else {
                word_val
            };
            if bs == 0 {
                out[i + ws] |= v;
            } else {
                out[i + ws] |= v << bs;
                if i + ws + 1 < self.words {
                    out[i + ws + 1] |= v >> (64 - bs);
                }
            }
        }
        let mut rem = out;
        let g_words = (self.parity_len >> 6) + 1;
        for deg in (self.parity_len..self.n).rev() {
            if (rem[deg >> 6] >> (deg & 63)) & 1 != 0 {
                let sh = deg - self.parity_len;
                let gws = sh >> 6;
                let gbs = sh & 63;
                if gbs == 0 {
                    for i in 0..g_words {
                        rem[i + gws] ^= self.gen_poly[i];
                    }
                } else {
                    for i in 0..g_words {
                        rem[i + gws] ^= self.gen_poly[i] << gbs;
                        if i + gws + 1 < self.words {
                            rem[i + gws + 1] ^= self.gen_poly[i] >> (64 - gbs);
                        }
                    }
                }
            }
        }
        for i in 0..g_words {
            out[i] ^= rem[i];
        }
        out[self.words - 1] &= self.last_mask;
        out_codeword.copy_from_slice(&out[..self.words]);
        Ok(())
    }

    /// Extracts the `k` systematic message bits (`parity_len..n`) from a packed codeword.
    pub fn extract_message_packed(
        &self,
        codeword: &[u64],
        out_message: &mut [u64],
    ) -> Result<(), Error> {
        if codeword.len() != self.words {
            return Err(Error::Length {
                expected: self.words,
                got: codeword.len(),
            });
        }
        if out_message.len() != self.msg_words {
            return Err(Error::Length {
                expected: self.msg_words,
                got: out_message.len(),
            });
        }
        let ps = self.parity_len;
        let ws = ps >> 6;
        let bs = ps & 63;
        for (i, dst) in out_message.iter_mut().enumerate() {
            let lo = if ws + i < self.words {
                codeword[ws + i] >> bs
            } else {
                0
            };
            let hi = if bs > 0 && ws + i + 1 < self.words {
                codeword[ws + i + 1] << (64 - bs)
            } else {
                0
            };
            *dst = lo | hi;
        }
        let top_k_bits = self.k & 63;
        if top_k_bits != 0 {
            out_message[self.msg_words - 1] &= (1u64 << top_k_bits) - 1;
        }
        Ok(())
    }

    /// Returns `true` iff all `n` affine-line parity checks hold on `word`.
    pub fn is_codeword(&self, word: &[bool]) -> Result<bool, Error> {
        if word.len() != self.n {
            return Err(Error::Length {
                expected: self.n,
                got: word.len(),
            });
        }
        let mut w = [0u64; MAX_WORDS];
        for (c, &b) in word.iter().enumerate() {
            if b {
                w[c >> 6] |= 1u64 << (c & 63);
            }
        }
        let mut syn = [0u64; MAX_WORDS];
        Ok(self.syndromes_words(&w, &mut syn))
    }

    /// Returns `true` iff all `n` affine-line parity checks hold on a packed codeword.
    pub fn is_codeword_packed(&self, codeword: &[u64]) -> Result<bool, Error> {
        if codeword.len() != self.words {
            return Err(Error::Length {
                expected: self.words,
                got: codeword.len(),
            });
        }
        let mut w = [0u64; MAX_WORDS];
        w[..self.words].copy_from_slice(codeword);
        w[self.words - 1] &= self.last_mask;
        let mut syn = [0u64; MAX_WORDS];
        Ok(self.syndromes_words(&w, &mut syn))
    }

    /// Hard-decision decoding of an `n`-bit received word.
    pub fn decode(&self, received: &[bool]) -> Result<EgDecision, Error> {
        if received.len() != self.n {
            return Err(Error::Length {
                expected: self.n,
                got: received.len(),
            });
        }
        let mut w = [0u64; MAX_WORDS];
        for (c, &b) in received.iter().enumerate() {
            if b {
                w[c >> 6] |= 1u64 << (c & 63);
            }
        }
        let dec = self.decode_packed(&mut w[..self.words])?;
        let codeword: Bits = (0..self.n)
            .map(|c| (w[c >> 6] >> (c & 63)) & 1 != 0)
            .collect();
        let message = codeword[self.parity_len..].to_vec();
        Ok(EgDecision {
            message,
            codeword,
            converged: dec.converged,
            flips: dec.flips,
        })
    }

    /// In-place single-block packed decoder (zero heap allocations on every block).
    ///
    /// 1. Clean-block fast path (`syndromes == 0`).
    /// 2. Speculative intra-block bit-sliced threshold passes; commits immediately if `syndromes == 0`
    ///    within [`Self::max_accepted_flips`].
    /// 3. Rollback + `O(1)`-bucketed max-fails-first sequential peeling on the rare hard frames
    ///    (uses stack buffers in an out-of-line helper so neither path allocates).
    pub fn decode_packed(&self, codeword: &mut [u64]) -> Result<EgPackedDecision, Error> {
        if codeword.len() != self.words {
            return Err(Error::Length {
                expected: self.words,
                got: codeword.len(),
            });
        }

        let w = self.words;
        // Reject any candidate codeword needing >= 1.25 * q flips: legitimate peeling stays well
        // below this bound (e.g. <= 36 flips at s = 5, <= 74 at s = 6), whereas distant misdecodes
        // far past t = q/2 often jump >= 40 flips at s = 5 and are better reported as failures.
        let max_flips = self.max_accepted_flips();

        let mut word = [0u64; MAX_WORDS];
        word[..w].copy_from_slice(codeword);
        word[w - 1] &= self.last_mask;
        let orig_word = word;

        // Step 0: Clean-block fast path.
        let mut orig_syn_w = [0u64; MAX_WORDS];
        if self.syndromes_words(&word, &mut orig_syn_w) {
            codeword.copy_from_slice(&word[..w]);
            return Ok(EgPackedDecision {
                converged: true,
                flips: 0,
                used_peel: false,
            });
        }

        // Step 1: Speculative intra-block bit-sliced stages on `cand`.
        let mut cand = word;
        let mut syn_w = orig_syn_w;
        let mut init_planes = [[0u64; MAX_WORDS]; 7];
        let cb = self.count_fails_planes(&syn_w, &mut init_planes);
        let mut flip_mask = [0u64; MAX_WORDS];

        Self::ge_mask_words(&init_planes, cb, w, self.stages[0], &mut flip_mask);
        let mut ch0 = 0u64;
        for i in 0..w {
            cand[i] ^= flip_mask[i];
            ch0 |= flip_mask[i];
        }
        cand[w - 1] &= self.last_mask;
        if ch0 != 0 && self.syndromes_words(&cand, &mut syn_w) {
            // Flip cap: fall through to sequential peel if speculative flips wandered too far.
            let flips = Self::word_hamming(&orig_word[..w], &cand[..w]);
            if flips <= max_flips {
                codeword.copy_from_slice(&cand[..w]);
                return Ok(EgPackedDecision {
                    converged: true,
                    flips,
                    used_peel: false,
                });
            }
        }

        let mut planes = [[0u64; MAX_WORDS]; 7];
        for &th in &self.stages[1..self.stage_len] {
            self.count_fails_planes(&syn_w, &mut planes);
            Self::ge_mask_words(&planes, cb, w, th, &mut flip_mask);
            let mut ch = 0u64;
            for i in 0..w {
                cand[i] ^= flip_mask[i];
                ch |= flip_mask[i];
            }
            cand[w - 1] &= self.last_mask;
            if ch != 0 && self.syndromes_words(&cand, &mut syn_w) {
                let flips = Self::word_hamming(&orig_word[..w], &cand[..w]);
                if flips <= max_flips {
                    codeword.copy_from_slice(&cand[..w]);
                    return Ok(EgPackedDecision {
                        converged: true,
                        flips,
                        used_peel: false,
                    });
                }
                break;
            }
        }

        // Step 2: Roll back to `orig_word` and run O(1)-bucketed max-fails-first sequential peel.
        if self.peel_from_words(&orig_word, &orig_syn_w, &init_planes, cb, &mut word) {
            // Flip cap: leave input unchanged and flag failure if peeling wandered >= 1.25 * q flips.
            let flips = Self::word_hamming(&orig_word[..w], &word[..w]);
            if flips <= max_flips {
                codeword.copy_from_slice(&word[..w]);
                return Ok(EgPackedDecision {
                    converged: true,
                    flips,
                    used_peel: true,
                });
            }
        }

        codeword.copy_from_slice(&orig_word[..w]);
        Ok(EgPackedDecision {
            converged: false,
            flips: 0,
            used_peel: true,
        })
    }

    /// Allocates reusable scratch buffers for [`Self::decode_soft_with_scratch`] and
    /// [`Self::decode_soft_into`].
    pub fn soft_scratch(&self) -> EgSoftScratch {
        EgSoftScratch::new(self)
    }

    /// Soft-decision normalized min-sum belief propagation (`α = 3/8`, posterior damping `0.75`).
    ///
    /// Each line keeps only its two smallest magnitudes, their position and its parity (`O(n)`),
    /// plus one sign per line–point edge (`n · q` bytes, the bulk of the scratch). Arithmetic is
    /// integer (`i16`/`i32`) after scaling each block by its median |LLR| (to within a factor
    /// of 2) and clamping at 64–128 times that. Multiplying every LLR by the same positive
    /// factor therefore makes no measurable difference (a `±6 dB` noise-variance mismatch has
    /// no effect; powers of two are bit-identical), and a few very large or infinite LLRs are
    /// clamped instead of drowning out the others.
    ///
    /// Convention (matches [`crate::HypercubeGldpc::decode_soft`]):
    /// `llrs[i] > 0.0` favors bit `1` (`true`), `llrs[i] < 0.0` favors bit `0` (`false`).
    ///
    /// `max_iters`: 50 is a good default. At `(1023, 781)`, 3.5 dB, it halves the word errors
    /// of 20 iterations (`1.3e-4` against `2.5e-4`) at no cost on good blocks, but pure noise
    /// always runs the full budget, so its worst case grows 2.5× (1.5 ms at 50, single thread).
    ///
    /// The returned word is the last iteration's hard decision even when `converged` is
    /// `false`; check `converged` before trusting the message.
    ///
    /// Notes by block length:
    /// - `s = 5` (`(1023, 781)`) is the recommended size: about 0.8 dB from the normal
    ///   approximation at WER `1e-4`, with `0` undetected errors and `0` pure-noise accepts
    ///   in measurements.
    /// - `s = 4` (`(255, 175)`, `d_min >= 17`) cannot detect its own errors: about half its
    ///   word errors converge to a wrong codeword, and it accepts 5–8% of pure-noise blocks.
    ///   Use it only behind a CRC.
    /// - `s = 6` (`(4095, 3367)`) has `262,080` parity-check edges, about 1.2 dB from the
    ///   normal approximation, and much higher latency and scratch footprint (`~368 KB`).
    ///
    /// Based on Kou, Lin & Fossorier (2001) and Chen & Fossorier (2002).
    ///
    /// ```
    /// use ecc_hypercube::EgCyclic;
    ///
    /// let eg = EgCyclic::new(4).unwrap();
    /// let msg: Vec<bool> = (0..eg.message_len()).map(|i| i % 5 == 0).collect();
    /// let cw = eg.encode(&msg).unwrap();
    /// let mut llrs: Vec<f32> = cw.iter().map(|&b| if b { 4.0 } else { -4.0 }).collect();
    /// for &pos in &[0usize, 17, 44, 89, 130, 172, 211, 240, 250] {
    ///     llrs[pos] = -0.25 * llrs[pos].signum();
    /// }
    /// let dec = eg.decode_soft(&llrs, 20).unwrap();
    /// assert!(dec.converged);
    /// assert_eq!(dec.message, msg);
    /// ```
    pub fn decode_soft(&self, llrs: &[f32], max_iters: usize) -> Result<EgSoftDecision, Error> {
        let mut scratch = self.soft_scratch();
        self.decode_soft_with_scratch(llrs, max_iters, &mut scratch)
    }

    /// Soft-decision decoding reusing `scratch` (still allocates the returned `Bits`).
    pub fn decode_soft_with_scratch(
        &self,
        llrs: &[f32],
        max_iters: usize,
        scratch: &mut EgSoftScratch,
    ) -> Result<EgSoftDecision, Error> {
        let mut cw_w = [0u64; MAX_WORDS];
        let dec = self.decode_soft_into(llrs, max_iters, scratch, &mut cw_w[..self.words])?;
        let codeword: Bits = (0..self.n)
            .map(|c| (cw_w[c >> 6] >> (c & 63)) & 1 != 0)
            .collect();
        let message = codeword[self.parity_len..].to_vec();
        Ok(EgSoftDecision {
            message,
            codeword,
            converged: dec.converged,
            iters: dec.iters,
        })
    }

    /// Zero-allocation soft-decision decoding into packed LSB-first `out_codeword` (`len == words_len`).
    #[allow(clippy::needless_range_loop)]
    pub fn decode_soft_into(
        &self,
        llrs: &[f32],
        max_iters: usize,
        scratch: &mut EgSoftScratch,
        out_codeword: &mut [u64],
    ) -> Result<EgSoftPackedDecision, Error> {
        if llrs.len() != self.n {
            return Err(Error::Length {
                expected: self.n,
                got: llrs.len(),
            });
        }
        if out_codeword.len() != self.words {
            return Err(Error::Length {
                expected: self.words,
                got: out_codeword.len(),
            });
        }
        if scratch.n != self.n {
            return Err(Error::Length {
                expected: self.n,
                got: scratch.n,
            });
        }
        if scratch.q != self.q {
            return Err(Error::Length {
                expected: self.q,
                got: scratch.q,
            });
        }

        let n = self.n;
        let q = self.q;
        let w = self.words;

        let mut word = [0u64; MAX_WORDS];
        for (c, &v) in llrs.iter().enumerate() {
            if v > 0.0 {
                word[c >> 6] |= 1u64 << (c & 63);
            }
        }
        let mut syn = [0u64; MAX_WORDS];
        if self.syndromes_words(&word, &mut syn) {
            out_codeword.copy_from_slice(&word[..w]);
            return Ok(EgSoftPackedDecision {
                converged: true,
                iters: 0,
            });
        }
        if max_iters == 0 {
            out_codeword.copy_from_slice(&word[..w]);
            return Ok(EgSoftPackedDecision {
                converged: false,
                iters: 0,
            });
        }

        // Per-block quantization to integers (no_std: avoid f32::round). Min-sum ignores a common
        // LLR scale, so scale by the median |LLR| and clamp at `SOFT_CH_CAP`. The median is
        // found to within a factor of 2 from a histogram of the f32 exponents (O(n), no
        // allocation). Unlike the largest or the mean |LLR|, it cannot be dragged by a few huge
        // values (a known or shortened bit passed as, say, 1e6), which would otherwise round
        // every other bit to zero. A power-of-two rescaling of all LLRs shifts every exponent
        // equally, so it leaves the result bit-identical.
        let mut hist = [0u16; 256];
        let mut nonzero = 0u32;
        for &x in llrs {
            if x.is_finite() && x != 0.0 {
                hist[((x.to_bits() >> 23) & 0xff) as usize] += 1;
                nonzero += 1;
            }
        }
        // Divide by `reference` first rather than computing `SOFT_MEDIAN_Q / reference`: when
        // `e_med <= 5`, multiplying `64.0 / 2^(e_med - 127)` would overflow `f32` to `+inf`.
        let inv_ref = if nonzero > 0 {
            let mut seen = 0u32;
            let mut e_med = 0usize;
            for (e, &c) in hist.iter().enumerate() {
                seen += c as u32;
                if 2 * seen >= nonzero {
                    e_med = e;
                    break;
                }
            }
            // `2^(e_med - 127)`; subnormals (e = 0) count as the smallest normal exponent.
            let reference = f32::from_bits((e_med.max(1) as u32) << 23);
            1.0 / reference
        } else {
            0.0
        };
        let cap = SOFT_CH_CAP as f32;
        for (i, &x) in llrs.iter().enumerate() {
            let qv = if x.is_finite() {
                let scaled = ((x * inv_ref) * SOFT_MEDIAN_Q).clamp(-cap, cap);
                if scaled >= 0.0 {
                    (scaled + 0.5) as i32
                } else {
                    (scaled - 0.5) as i32
                }
            } else if x.is_infinite() {
                if x > 0.0 {
                    SOFT_CH_CAP
                } else {
                    -SOFT_CH_CAP
                }
            } else {
                0
            };
            scratch.ch_i32[i] = qv;
            scratch.post_i16[i] = qv as i16;
            scratch.post_i16[i + n] = qv as i16;
        }

        scratch.sm1_i16[..n].fill(0);
        scratch.sm2_i16[..n].fill(0);
        scratch.m1_idx[..n].fill(0);
        scratch.par[..n].fill(0);
        scratch.signs[..n * q].fill(0);

        for iter in 1..=max_iters {
            // The loops below are branch-free over fixed-length slices so they vectorize. The
            // first iteration needs no special case: the line state starts at zero, so every
            // "old message" it subtracts is 0.
            let EgSoftScratch {
                ch_i32,
                post_i16,
                post_next_i32,
                m1_i16,
                m2_i16,
                sm1_i16,
                sm2_i16,
                m1_idx,
                idx_new,
                par,
                par_new,
                signs,
                ..
            } = &mut *scratch;
            let (m1_i16, m2_i16) = (&mut m1_i16[..n], &mut m2_i16[..n]);
            let (sm1_i16, sm2_i16) = (&mut sm1_i16[..n], &mut sm2_i16[..n]);
            let (m1_idx, idx_new) = (&mut m1_idx[..n], &mut idx_new[..n]);
            let (par, par_new) = (&mut par[..n], &mut par_new[..n]);
            m1_i16.fill(i16::MAX);
            m2_i16.fill(i16::MAX);
            idx_new.fill(0);
            par_new.fill(0);

            // Pass 1: each line's incoming messages (posterior minus what the line sent last
            // time), keeping the two smallest magnitudes, where the smallest was, and parity.
            for (j, &dj) in self.d.iter().enumerate() {
                let off = dj as usize;
                let p_slice = &post_i16[off..off + n];
                let s_slice = &mut signs[j * n..(j + 1) * n];
                let j_u8 = j as u8;
                for l in 0..n {
                    let old_mag = if m1_idx[l] == j_u8 { sm2_i16[l] } else { sm1_i16[l] };
                    // -1 when the old sign was 0
                    let neg = (((par[l] ^ s_slice[l]) ^ 1) as i16).wrapping_neg();
                    let old_msg = (old_mag ^ neg) - neg;
                    let v = p_slice[l].saturating_sub(old_msg).clamp(-16384, 16384);
                    let sb = (v > 0) as u8;
                    s_slice[l] = sb;
                    par_new[l] ^= sb;
                    let a = v.abs();
                    let m1 = m1_i16[l];
                    // All ones when `a` is the new smallest. A mask, not `if`: the compiler
                    // won't vectorize a conditional store-back of `idx_new[l]`.
                    let lower = ((a < m1) as u8).wrapping_neg();
                    m2_i16[l] = m2_i16[l].min(a.max(m1));
                    m1_i16[l] = m1.min(a);
                    idx_new[l] = (idx_new[l] & !lower) | (j_u8 & lower);
                }
            }

            for l in 0..n {
                sm1_i16[l] = ((3 * m1_i16[l] as i32) >> 3) as i16;
                sm2_i16[l] = ((3 * m2_i16[l] as i32) >> 3) as i16;
            }
            m1_idx.copy_from_slice(idx_new);
            par.copy_from_slice(par_new);

            post_next_i32[..n].copy_from_slice(&ch_i32[..n]);
            post_next_i32[n..2 * n].fill(0);

            // Pass 2: each line sends every point the scaled smallest magnitude of the others,
            // signed by the others' parity.
            for (j, &dj) in self.d.iter().enumerate() {
                let off = dj as usize;
                let pn_slice = &mut post_next_i32[off..off + n];
                let s_slice = &signs[j * n..(j + 1) * n];
                let j_u8 = j as u8;
                for l in 0..n {
                    let mag = if m1_idx[l] == j_u8 { sm2_i16[l] } else { sm1_i16[l] };
                    let neg = -(((par[l] ^ s_slice[l]) ^ 1) as i32);
                    pn_slice[l] += (mag as i32 ^ neg) - neg;
                }
            }

            let (lo, hi) = post_next_i32[..2 * n].split_at(n);
            let (post_lo, post_hi) = post_i16[..2 * n].split_at_mut(n);
            for i in 0..n {
                let val = ((3 * (lo[i] + hi[i]) + post_lo[i] as i32) >> 2).clamp(-16384, 16384) as i16;
                post_lo[i] = val;
                post_hi[i] = val;
            }

            word[..w].fill(0);
            for c in 0..n {
                if scratch.post_i16[c] > 0 {
                    word[c >> 6] |= 1u64 << (c & 63);
                }
            }
            if self.syndromes_words(&word, &mut syn) {
                out_codeword.copy_from_slice(&word[..w]);
                return Ok(EgSoftPackedDecision {
                    converged: true,
                    iters: iter,
                });
            }
        }

        out_codeword.copy_from_slice(&word[..w]);
        Ok(EgSoftPackedDecision {
            converged: false,
            iters: max_iters,
        })
    }

    #[inline(always)]
    fn word_hamming(a: &[u64], b: &[u64]) -> usize {
        a.iter()
            .zip(b)
            .map(|(&x, &y)| (x ^ y).count_ones() as usize)
            .sum()
    }

    #[inline(always)]
    fn build_doubled(&self, src: &[u64; MAX_WORDS], dbl: &mut [u64; 2 * MAX_WORDS + 1]) {
        let w = self.words;
        if self.n < 64 {
            let v = src[0] & self.last_mask;
            dbl[0] = v | (v << self.n);
            dbl[1] = if self.n == 63 { v >> 1 } else { 0 };
            return;
        }
        dbl[..w].copy_from_slice(&src[..w]);
        dbl[w - 1] = (src[w - 1] & self.last_mask) | (src[0] << 63);
        for i in 0..w - 1 {
            dbl[w + i] = (src[i] >> 1) | (src[i + 1] << 63);
        }
        dbl[2 * w - 1] = (src[w - 1] & self.last_mask) >> 1;
    }

    #[inline(always)]
    fn syndromes_words(&self, word: &[u64; MAX_WORDS], syn: &mut [u64; MAX_WORDS]) -> bool {
        let mut dbl = [0u64; 2 * MAX_WORDS + 1];
        self.build_doubled(word, &mut dbl);
        let w = self.words;
        syn[..w].fill(0);
        for &dj in &self.d {
            let sh = dj as usize;
            let wk = sh >> 6;
            let rb = sh & 63;
            if rb == 0 {
                for i in 0..w {
                    syn[i] ^= dbl[wk + i];
                }
            } else {
                let lb = 64 - rb;
                for i in 0..w {
                    syn[i] ^= (dbl[wk + i] >> rb) | (dbl[wk + i + 1] << lb);
                }
            }
        }
        syn[w - 1] &= self.last_mask;
        syn[..w].iter().fold(0u64, |acc, &x| acc | x) == 0
    }

    #[inline(always)]
    fn count_fails_planes(
        &self,
        syn: &[u64; MAX_WORDS],
        planes: &mut [[u64; MAX_WORDS]; 7],
    ) -> usize {
        let mut dbl = [0u64; 2 * MAX_WORDS + 1];
        self.build_doubled(syn, &mut dbl);
        let w = self.words;
        let cb = (usize::BITS - self.q.leading_zeros()) as usize;
        for p in planes[..cb].iter_mut() {
            p[..w].fill(0);
        }
        for &rj in &self.r {
            let sh = rj as usize;
            let wk = sh >> 6;
            let rb = sh & 63;
            let mut carry = [0u64; MAX_WORDS];
            if rb == 0 {
                carry[..w].copy_from_slice(&dbl[wk..wk + w]);
            } else {
                let lb = 64 - rb;
                for i in 0..w {
                    carry[i] = (dbl[wk + i] >> rb) | (dbl[wk + i + 1] << lb);
                }
            }
            for p in planes[..cb].iter_mut() {
                let mut any_c = 0u64;
                for i in 0..w {
                    let next = p[i] & carry[i];
                    p[i] ^= carry[i];
                    carry[i] = next;
                    any_c |= next;
                }
                if any_c == 0 {
                    break;
                }
            }
        }
        cb
    }

    #[inline(always)]
    fn ge_mask_words(
        planes: &[[u64; MAX_WORDS]; 7],
        cb: usize,
        w: usize,
        thresh: usize,
        out: &mut [u64; MAX_WORDS],
    ) {
        out[..w].fill(u64::MAX);
        for (bit, plane) in planes.iter().enumerate().take(cb) {
            if (thresh >> bit) & 1 != 0 {
                for i in 0..w {
                    out[i] &= plane[i];
                }
            } else {
                for i in 0..w {
                    out[i] |= plane[i];
                }
            }
        }
    }

    /// O(1)-bucketed greedy max-fails-first sequential peeling down to `q / 2 + 1`.
    ///
    /// Marked `#[inline(never)]` so the 28 KB stack workspace is only pushed on the rare hard
    /// frames that enter Step 2, giving zero heap allocations without penalizing the fast path.
    #[inline(never)]
    fn peel_from_words(
        &self,
        orig_word: &[u64; MAX_WORDS],
        orig_syn_w: &[u64; MAX_WORDS],
        init_planes: &[[u64; MAX_WORDS]; 7],
        cb: usize,
        out_word: &mut [u64; MAX_WORDS],
    ) -> bool {
        let n = self.n;
        let q = self.q;
        let min_th = q / 2 + 1;

        let mut work_bits = [0u8; MAX_N];
        let mut syn = [0u8; MAX_N];
        let mut fails = [0u8; MAX_N];
        let mut head = [u16::MAX; MAX_Q + 1];
        let mut tail = [u16::MAX; MAX_Q + 1];
        let mut prev = [u16::MAX; MAX_N];
        let mut next = [u16::MAX; MAX_N];

        let mut total_syn = 0usize;
        let mut top_b = 0usize;
        for c in 0..n {
            let wi = c >> 6;
            let bi = c & 63;
            work_bits[c] = ((orig_word[wi] >> bi) & 1) as u8;
            let sbit = ((orig_syn_w[wi] >> bi) & 1) as u8;
            syn[c] = sbit;
            total_syn += sbit as usize;
            let mut f = 0u8;
            for (bit, plane) in init_planes.iter().enumerate().take(cb) {
                f |= (((plane[wi] >> bi) & 1) as u8) << bit;
            }
            fails[c] = f;
            let b = f as usize;
            if b > top_b {
                top_b = b;
            }
            let c_u16 = c as u16;
            let t = tail[b];
            prev[c] = t;
            if t == u16::MAX {
                head[b] = c_u16;
            } else {
                next[t as usize] = c_u16;
            }
            tail[b] = c_u16;
        }

        let bucket_remove = |b: usize,
                             c: usize,
                             head: &mut [u16; MAX_Q + 1],
                             prev: &mut [u16],
                             next: &mut [u16]| {
            let p = prev[c];
            let nx = next[c];
            if p == u16::MAX {
                head[b] = nx;
            } else {
                next[p as usize] = nx;
            }
            if nx != u16::MAX {
                prev[nx as usize] = p;
            }
        };
        let bucket_push_front = |b: usize,
                                 c: usize,
                                 head: &mut [u16; MAX_Q + 1],
                                 prev: &mut [u16],
                                 next: &mut [u16]| {
            let h = head[b];
            prev[c] = u16::MAX;
            next[c] = h;
            if h != u16::MAX {
                prev[h as usize] = c as u16;
            }
            head[b] = c as u16;
        };

        let max_steps = n / 2;
        for _ in 0..max_steps {
            while top_b >= min_th && head[top_b] == u16::MAX {
                top_b -= 1;
            }
            if top_b < min_th {
                return false;
            }
            let c = head[top_b] as usize;
            bucket_remove(top_b, c, &mut head, &mut prev, &mut next);

            work_bits[c] ^= 1;
            let new_self_b = q - top_b;
            fails[c] = new_self_b as u8;
            bucket_push_front(new_self_b, c, &mut head, &mut prev, &mut next);

            for &rj in &self.r {
                let l = wrap_add(c, rj as usize, n);
                if syn[l] == 1 {
                    syn[l] = 0;
                    total_syn -= 1;
                    for &dk in &self.d {
                        let c2 = wrap_add(l, dk as usize, n);
                        if c2 != c {
                            let old_b = fails[c2] as usize;
                            bucket_remove(old_b, c2, &mut head, &mut prev, &mut next);
                            let nb = old_b - 1;
                            fails[c2] = nb as u8;
                            bucket_push_front(nb, c2, &mut head, &mut prev, &mut next);
                        }
                    }
                } else {
                    syn[l] = 1;
                    total_syn += 1;
                    for &dk in &self.d {
                        let c2 = wrap_add(l, dk as usize, n);
                        if c2 != c {
                            let old_b = fails[c2] as usize;
                            bucket_remove(old_b, c2, &mut head, &mut prev, &mut next);
                            let nb = old_b + 1;
                            fails[c2] = nb as u8;
                            bucket_push_front(nb, c2, &mut head, &mut prev, &mut next);
                            if nb > top_b {
                                top_b = nb;
                            }
                        }
                    }
                }
            }
            if total_syn == 0 {
                out_word[..self.words].fill(0);
                for (idx, &bit) in work_bits[..n].iter().enumerate() {
                    out_word[idx >> 6] |= (bit as u64) << (idx & 63);
                }
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn xorshift(state: &mut u64) -> u64 {
        let mut x = *state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *state = x;
        x
    }

    #[test]
    fn dimensions_and_params() {
        let expected = [
            (2, 15, 7, 8, 4, 2, 4),
            (3, 63, 37, 26, 8, 4, 9),
            (4, 255, 175, 80, 16, 8, 19),
            (5, 1023, 781, 242, 32, 16, 39),
            (6, 4095, 3367, 728, 64, 32, 79),
        ];
        for (s, n, k, p, q, t, cap) in expected {
            let eg = EgCyclic::new(s).unwrap();
            assert_eq!(eg.s(), s);
            assert_eq!(eg.codeword_len(), n);
            assert_eq!(eg.message_len(), k);
            assert_eq!(eg.parity_len(), p);
            assert_eq!(eg.votes_per_bit(), q);
            assert_eq!(eg.guaranteed_flips(), t);
            assert_eq!(eg.max_accepted_flips(), cap);
            assert_eq!(eg.words_len(), n.div_ceil(64));
            assert_eq!(eg.message_words_len(), k.div_ceil(64));
        }
        assert!(matches!(EgCyclic::new(1), Err(Error::Unsupported(_))));
        assert!(matches!(EgCyclic::new(7), Err(Error::Unsupported(_))));
    }

    #[test]
    fn encode_and_guaranteed_flips_all_sizes() {
        let mut rng = 0x5EED_CAFE_1234_5678u64;
        for s in 2..=6 {
            let eg = EgCyclic::new(s).unwrap();
            let t = eg.guaranteed_flips();
            for trial in 0..32 {
                let msg: Bits = (0..eg.message_len())
                    .map(|_| xorshift(&mut rng) & 1 != 0)
                    .collect();
                let cw = eg.encode(&msg).unwrap();
                assert!(eg.is_codeword(&cw).unwrap());
                assert_eq!(&cw[eg.parity_len()..], &msg[..]);

                if trial == 0 {
                    let dec = eg.decode(&cw).unwrap();
                    assert!(dec.converged);
                    assert_eq!(dec.flips, 0);
                    assert_eq!(dec.message, msg);
                }

                let mut rx = cw.clone();
                let mut picked = Vec::with_capacity(t);
                while picked.len() < t {
                    let pos = (xorshift(&mut rng) as usize) % eg.codeword_len();
                    if !picked.contains(&pos) {
                        picked.push(pos);
                        rx[pos] ^= true;
                    }
                }
                let dec = eg.decode(&rx).unwrap();
                assert!(dec.converged, "s={s} failed on {t} guaranteed flips");
                assert_eq!(dec.flips, t);
                assert_eq!(dec.message, msg);
                assert_eq!(dec.codeword, cw);
            }
        }
    }

    #[test]
    fn exhaustive_s2_and_s3_guaranteed_flips() {
        let eg2 = EgCyclic::new(2).unwrap();
        let msg2 = vec![true, false, true, true, false, false, true];
        let cw2 = eg2.encode(&msg2).unwrap();
        for i in 0..15 {
            let mut rx = cw2.clone();
            rx[i] ^= true;
            let d = eg2.decode(&rx).unwrap();
            assert!(d.converged && d.message == msg2 && d.flips == 1);
            for j in (i + 1)..15 {
                let mut rx2 = rx.clone();
                rx2[j] ^= true;
                let d2 = eg2.decode(&rx2).unwrap();
                assert!(d2.converged && d2.message == msg2 && d2.flips == 2);
            }
        }

        let eg3 = EgCyclic::new(3).unwrap();
        let mut rng = 0x1122_3344_5566_7788u64;
        let msg3: Bits = (0..eg3.message_len())
            .map(|_| xorshift(&mut rng) & 1 != 0)
            .collect();
        let mut msg3_w = vec![0u64; eg3.message_words_len()];
        for (i, &b) in msg3.iter().enumerate() {
            if b {
                msg3_w[i >> 6] |= 1u64 << (i & 63);
            }
        }
        let mut cw3_w = vec![0u64; eg3.words_len()];
        eg3.encode_packed(&msg3_w, &mut cw3_w).unwrap();
        assert!(eg3.is_codeword_packed(&cw3_w).unwrap());

        for i in 0..63 {
            for j in (i + 1)..63 {
                for k in (j + 1)..63 {
                    let mut rx = cw3_w.clone();
                    rx[0] ^= (1u64 << i) | (1u64 << j) | (1u64 << k);
                    let d = eg3.decode_packed(&mut rx).unwrap();
                    assert!(d.converged && d.flips == 3 && rx == cw3_w);
                }
            }
        }
        for _ in 0..1000 {
            let mut mask = 0u64;
            while mask.count_ones() < 4 {
                mask |= 1u64 << ((xorshift(&mut rng) as usize) % 63);
            }
            let mut rx = cw3_w.clone();
            rx[0] ^= mask;
            let d = eg3.decode_packed(&mut rx).unwrap();
            assert!(d.converged && d.flips == 4 && rx == cw3_w);
        }
    }

    #[test]
    fn beyond_bound_peeling_and_codeword_invariance() {
        let mut rng = 0xABCD_EF01_2345_6789u64;
        for (s, flips) in [(4, 11usize), (5, 22usize), (6, 44usize)] {
            let eg = EgCyclic::new(s).unwrap();
            let mut solved = 0usize;
            let trials = 64;
            for _ in 0..trials {
                let msg: Bits = (0..eg.message_len())
                    .map(|_| xorshift(&mut rng) & 1 != 0)
                    .collect();
                let cw = eg.encode(&msg).unwrap();
                let mut err = vec![false; eg.codeword_len()];
                let mut placed = 0;
                while placed < flips {
                    let pos = (xorshift(&mut rng) as usize) % eg.codeword_len();
                    if !err[pos] {
                        err[pos] = true;
                        placed += 1;
                    }
                }
                let rx_cw: Bits = cw.iter().zip(&err).map(|(&a, &b)| a ^ b).collect();
                let d_zero = eg.decode(&err).unwrap();
                let d_cw = eg.decode(&rx_cw).unwrap();
                assert_eq!(d_zero.converged, d_cw.converged);
                assert_eq!(d_zero.flips, d_cw.flips);
                let diff_matches = d_cw
                    .codeword
                    .iter()
                    .zip(&cw)
                    .zip(&d_zero.codeword)
                    .all(|((&a, &b), &z)| (a ^ b) == z);
                assert!(diff_matches, "codeword invariance violated at s={s}");
                if d_cw.converged && d_cw.message == msg {
                    solved += 1;
                }
            }
            assert!(
                solved >= trials * 3 / 4,
                "s={s} solved only {solved}/{trials} at {flips} flips"
            );
        }
    }

    #[test]
    fn packed_matches_bool_api_and_multithread_share() {
        let eg = Arc::new(EgCyclic::new(5).unwrap());
        let mut handles = Vec::new();
        for tid in 0..4u64 {
            let eg = Arc::clone(&eg);
            handles.push(std::thread::spawn(move || {
                let mut rng = 0xDEAD_BEEF_0000_0001u64 ^ (tid << 20);
                for _ in 0..64 {
                    let msg: Bits = (0..eg.message_len())
                        .map(|_| xorshift(&mut rng) & 1 != 0)
                        .collect();
                    let cw = eg.encode(&msg).unwrap();
                    let mut rx = cw.clone();
                    for _ in 0..18 {
                        let pos = (xorshift(&mut rng) as usize) % eg.codeword_len();
                        rx[pos] ^= true;
                    }
                    let d_bool = eg.decode(&rx).unwrap();

                    let mut rx_w = vec![0u64; eg.words_len()];
                    for (c, &b) in rx.iter().enumerate() {
                        if b {
                            rx_w[c >> 6] |= 1u64 << (c & 63);
                        }
                    }
                    let d_pack = eg.decode_packed(&mut rx_w).unwrap();
                    assert_eq!(d_bool.converged, d_pack.converged);
                    assert_eq!(d_bool.flips, d_pack.flips);
                    let mut out_msg_w = vec![0u64; eg.message_words_len()];
                    eg.extract_message_packed(&rx_w, &mut out_msg_w).unwrap();
                    let out_msg: Bits = (0..eg.message_len())
                        .map(|i| (out_msg_w[i >> 6] >> (i & 63)) & 1 != 0)
                        .collect();
                    assert_eq!(out_msg, d_bool.message);
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
    }

    #[test]
    fn length_errors_checked() {
        let eg = EgCyclic::new(4).unwrap();
        assert!(matches!(
            eg.encode(&[false; 10]),
            Err(Error::Length {
                expected: 175,
                got: 10
            })
        ));
        assert!(matches!(
            eg.decode(&[false; 10]),
            Err(Error::Length {
                expected: 255,
                got: 10
            })
        ));
        assert!(matches!(
            eg.decode_packed(&mut [0u64; 2]),
            Err(Error::Length {
                expected: 4,
                got: 2
            })
        ));
    }

    #[test]
    fn flip_cap_rejects_distant_codewords_and_preserves_input() {
        let mut rng = 0x9988_7766_5544_3322u64;
        let eg = EgCyclic::new(5).unwrap(); // (1023, 781), q = 32, max_accepted_flips = 39
        let w = eg.words_len();
        let mut wrong = 0usize;
        let mut failed = 0usize;
        for _ in 0..400 {
            let mut orig = vec![0u64; w];
            let mut placed = 0;
            while placed < 35 {
                let pos = (xorshift(&mut rng) as usize) % eg.codeword_len();
                if (orig[pos >> 6] >> (pos & 63)) & 1 == 0 {
                    orig[pos >> 6] |= 1u64 << (pos & 63);
                    placed += 1;
                }
            }
            let mut rx = orig.clone();
            let d = eg.decode_packed(&mut rx).unwrap();
            if d.converged {
                assert!(d.flips <= eg.max_accepted_flips());
                assert!(eg.is_codeword_packed(&rx).unwrap());
                if rx.iter().any(|&x| x != 0) {
                    wrong += 1;
                }
            } else {
                assert_eq!(d.flips, 0);
                assert_eq!(rx, orig);
                failed += 1;
            }
        }
        assert!(
            failed > 250,
            "expected mostly detected failures at 35 flips, got failed={failed}"
        );
        assert!(
            wrong <= 2,
            "expected flip cap to suppress distant misdecodes, got wrong={wrong}"
        );
    }

    #[test]
    fn soft_decode_all_sizes_and_edge_cases() {
        let mut rng = 0x1122_3344_5566_7788u64;
        for s in 2..=6 {
            let eg = EgCyclic::new(s).unwrap();
            let msg: Bits = (0..eg.message_len())
                .map(|_| xorshift(&mut rng) & 1 != 0)
                .collect();
            let cw = eg.encode(&msg).unwrap();

            let clean: Vec<f32> = cw.iter().map(|&b| if b { 4.0 } else { -4.0 }).collect();
            let dec0 = eg.decode_soft(&clean, 20).unwrap();
            assert!(dec0.converged);
            assert_eq!(dec0.iters, 0);
            assert_eq!(dec0.codeword, cw);
            assert_eq!(dec0.message, msg);

            let dec_zero_clean = eg.decode_soft(&clean, 0).unwrap();
            assert!(dec_zero_clean.converged);
            assert_eq!(dec_zero_clean.iters, 0);
            assert_eq!(dec_zero_clean.message, msg);

            let mut noisy = clean.clone();
            let flip_count = (s as usize).min(eg.guaranteed_flips());
            for pos in 0..flip_count {
                let idx = (pos * 13 + 1) % eg.codeword_len();
                noisy[idx] = -0.35 * noisy[idx].signum();
            }

            let dec_zero_noisy = eg.decode_soft(&noisy, 0).unwrap();
            assert!(!dec_zero_noisy.converged);
            assert_eq!(dec_zero_noisy.iters, 0);

            let dec1 = eg.decode_soft(&noisy, 20).unwrap();
            assert!(dec1.converged, "s={s} failed mild soft decode");
            assert!(dec1.iters > 0);
            assert_eq!(dec1.codeword, cw);
            assert_eq!(dec1.message, msg);

            let mut scratch = eg.soft_scratch();
            let mut out_w = vec![0u64; eg.words_len()];
            let dec2 = eg.decode_soft_into(&noisy, 20, &mut scratch, &mut out_w).unwrap();
            assert_eq!(dec2.converged, dec1.converged);
            assert_eq!(dec2.iters, dec1.iters);
            let mut msg_w = vec![0u64; eg.message_words_len()];
            eg.extract_message_packed(&out_w, &mut msg_w).unwrap();
            let extracted: Bits = (0..eg.message_len())
                .map(|i| (msg_w[i >> 6] >> (i & 63)) & 1 != 0)
                .collect();
            assert_eq!(extracted, msg);

            // Edge values: all zero, NaN, +/-inf (no panics, returns valid length).
            let zeros = vec![0.0f32; eg.codeword_len()];
            let dz = eg.decode_soft(&zeros, 5).unwrap();
            assert_eq!(dz.codeword.len(), eg.codeword_len());

            let mut specials = clean.clone();
            specials[0] = f32::NAN;
            specials[1] = f32::INFINITY;
            specials[2] = f32::NEG_INFINITY;
            let ds = eg.decode_soft(&specials, 5).unwrap();
            assert_eq!(ds.codeword.len(), eg.codeword_len());
        }

        // Length & scratch mismatches.
        let eg4 = EgCyclic::new(4).unwrap();
        let eg5 = EgCyclic::new(5).unwrap();
        let mut sc5 = eg5.soft_scratch();
        let mut out4 = vec![0u64; eg4.words_len()];
        assert!(matches!(
            eg4.decode_soft(&[1.0; 10], 5),
            Err(Error::Length { expected: 255, got: 10 })
        ));
        assert!(matches!(
            eg4.decode_soft_into(&vec![1.0; 255], 5, &mut eg4.soft_scratch(), &mut [0u64; 2]),
            Err(Error::Length { expected: 4, got: 2 })
        ));
        assert!(matches!(
            eg4.decode_soft_into(&vec![1.0; 255], 5, &mut sc5, &mut out4),
            Err(Error::Length { expected: 255, got: 1023 })
        ));
    }

    #[test]
    fn soft_decode_scale_invariant() {
        let mut rng = 0xCAFE_BEEF_9988_7766u64;
        for s in [4u32, 5] {
            let eg = EgCyclic::new(s).unwrap();
            let n = eg.codeword_len();
            let mut sc = eg.soft_scratch();
            for _ in 0..20 {
                let msg: Bits = (0..eg.message_len())
                    .map(|_| xorshift(&mut rng) & 1 != 0)
                    .collect();
                let cw = eg.encode(&msg).unwrap();
                let base: Vec<f32> = cw
                    .iter()
                    .map(|&b| {
                        let sig = if b { 1.0f32 } else { -1.0f32 };
                        let u = ((xorshift(&mut rng) >> 40) as f32) / ((1u32 << 24) as f32) - 0.5;
                        4.0 * (sig + 1.8 * u)
                    })
                    .collect();
                let lo: Vec<f32> = base.iter().map(|&x| x * 0.25).collect();
                let hi: Vec<f32> = base.iter().map(|&x| x * 4.0).collect();
                let tiny_scale = f32::from_bits((127 - 122) << 23); // 2^-122: tests e_med <= 5 without +inf overflow
                let tiny: Vec<f32> = base.iter().map(|&x| x * tiny_scale).collect();

                let d0 = eg.decode_soft_with_scratch(&base, 20, &mut sc).unwrap();
                let d_lo = eg.decode_soft_with_scratch(&lo, 20, &mut sc).unwrap();
                let d_hi = eg.decode_soft_with_scratch(&hi, 20, &mut sc).unwrap();
                let d_tiny = eg.decode_soft_with_scratch(&tiny, 20, &mut sc).unwrap();
                assert_eq!(d0, d_lo);
                assert_eq!(d0, d_hi);
                assert_eq!(d0, d_tiny);
            }
            assert_eq!(eg.soft_scratch().n, n);
        }
    }

    #[test]
    fn soft_decode_survives_one_huge_llr() {
        // A single correct but enormous (or infinite) LLR, as a known or shortened bit might be
        // passed, must not drown out the rest of the block.
        let eg = EgCyclic::new(5).unwrap();
        let (n, k) = (eg.codeword_len(), eg.message_len());
        let mut rng = 0x0DD5_EED5_1234_5678u64;
        let gauss = |g: &mut u64| -> f64 {
            let a = (((xorshift(g) >> 11) as f64) + 0.5) / ((1u64 << 53) as f64);
            let b = (((xorshift(g) >> 11) as f64) + 0.5) / ((1u64 << 53) as f64);
            (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
        };
        let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(3.5 / 10.0))).sqrt();
        let scale = 2.0 / (sigma * sigma);
        let mut sc = eg.soft_scratch();
        let (mut base_errs, mut big_errs, mut inf_errs) = (0, 0, 0);
        for _ in 0..200 {
            let msg: Bits = (0..k).map(|_| xorshift(&mut rng) & 1 != 0).collect();
            let cw = eg.encode(&msg).unwrap();
            let llrs: Vec<f32> = cw
                .iter()
                .map(|&b| (scale * (if b { 1.0 } else { -1.0 } + sigma * gauss(&mut rng))) as f32)
                .collect();
            let i = (xorshift(&mut rng) % n as u64) as usize;
            let sign = if cw[i] { 1.0f32 } else { -1.0 };
            let mut big = llrs.clone();
            big[i] = sign * 1.0e6;
            let mut inf = llrs.clone();
            inf[i] = sign * f32::INFINITY;
            for (y, errs) in [(&llrs, &mut base_errs), (&big, &mut big_errs), (&inf, &mut inf_errs)] {
                let d = eg.decode_soft_with_scratch(y, 50, &mut sc).unwrap();
                if !d.converged || d.message != msg {
                    *errs += 1;
                }
            }
        }
        assert!(base_errs <= 2, "baseline errors {base_errs}");
        assert!(big_errs <= base_errs + 2, "one 1e6 LLR: {big_errs} errors vs {base_errs}");
        assert!(inf_errs <= base_errs + 2, "one infinite LLR: {inf_errs} errors vs {base_errs}");
    }

    #[test]
    fn soft_decode_beyond_hard_bound_and_noise_rejection() {
        let eg = EgCyclic::new(5).unwrap(); // (1023, 781), guaranteed_flips = 16
        let n = eg.codeword_len();
        let k = eg.message_len();
        let mut rng = 0x7777_8888_9999_AAAAu64;
        let gauss = |g: &mut u64| -> f64 {
            let a = (((xorshift(g) >> 11) as f64) + 0.5) / ((1u64 << 53) as f64);
            let b = (((xorshift(g) >> 11) as f64) + 0.5) / ((1u64 << 53) as f64);
            (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
        };

        // At 3.25 dB, many blocks have > 16 hard-slice flips where hard decode fails but soft succeeds.
        let sigma = (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(3.25 / 10.0))).sqrt();
        let scale = 2.0 / (sigma * sigma);
        let mut sc = eg.soft_scratch();
        let mut recovered_beyond_hard = 0usize;
        for _ in 0..200 {
            let msg: Bits = (0..k).map(|_| xorshift(&mut rng) & 1 != 0).collect();
            let cw = eg.encode(&msg).unwrap();
            let llrs: Vec<f32> = cw
                .iter()
                .map(|&b| {
                    let s = if b { 1.0 } else { -1.0 };
                    (scale * (s + sigma * gauss(&mut rng))) as f32
                })
                .collect();
            let hard_flips = cw
                .iter()
                .zip(&llrs)
                .filter(|&(&b, &l)| b != (l > 0.0))
                .count();
            if hard_flips > eg.guaranteed_flips() {
                let hard_rx: Bits = llrs.iter().map(|&l| l > 0.0).collect();
                let hard_dec = eg.decode(&hard_rx).unwrap();
                let soft_dec = eg.decode_soft_with_scratch(&llrs, 20, &mut sc).unwrap();
                if !hard_dec.converged && soft_dec.converged && soft_dec.message == msg {
                    recovered_beyond_hard += 1;
                }
            }
        }
        assert!(
            recovered_beyond_hard >= 10,
            "expected >= 10 recoveries past hard bound, got {recovered_beyond_hard}"
        );

        // Pure noise rejection: 0/100 pure-noise blocks accepted at s = 5.
        let mut noise_accepted = 0usize;
        for _ in 0..100 {
            let llrs: Vec<f32> = (0..n).map(|_| (scale * sigma * gauss(&mut rng)) as f32).collect();
            let dec = eg.decode_soft_with_scratch(&llrs, 20, &mut sc).unwrap();
            if dec.converged {
                noise_accepted += 1;
            }
        }
        assert_eq!(noise_accepted, 0, "unexpected pure-noise accept at s = 5");
    }
}
