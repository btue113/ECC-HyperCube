//! Reed-Muller error correcting codes built on hypercubes.
//!
//! ```
//! use ecc_hypercube::{format_bits, parse_bits, ReedMuller};
//!
//! let rm = ReedMuller::new(1, 4).unwrap();
//! let encoded = rm.encode(&parse_bits("10110").unwrap()).unwrap();
//! assert_eq!(format_bits(&encoded), "1011000110001101");
//!
//! let mut received = encoded.clone();
//! received[3] ^= true; // flip a bit in transit
//! assert_eq!(format_bits(&rm.decode(&received).unwrap()), "10110");
//! ```

//!
//! # `no_std`
//!
//! The library builds without the standard library (it needs `alloc`): turn off the default
//! `std` feature. Without `std`, [`CubeCode`] and [`ReedMuller`] keep their lazily built tables
//! and shared list-decoder scratch in `core::cell` types inside the struct, so they are not
//! `Sync`, whichever method you call: to decode from several threads or interrupt handlers,
//! give each context its own `CubeCode` / `ReedMuller` (or guard one with your own lock).
//! [`HypercubeGldpc`] and [`EgCyclic`] stay `Send + Sync` either way.
//! The `cubecode` command-line tool needs `std`.
//!
//! Decode speeds have only been measured on desktop CPUs. The RM ensemble works in `f64`,
//! which microcontrollers with a single-precision FPU (Cortex-M4F/M33) run in software;
//! `HypercubeGldpc` uses `f32`, and `EgCyclic` uses integer bit operations (with integer
//! `i16`/`i32` inner arithmetic and per-block `f32` LLR normalization for soft decoding).

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(any(feature = "std", test))]
extern crate std;

mod sync;

pub mod cube_code;
pub mod eg_cyclic;
pub mod gldpc;
pub mod hypercube;
mod list_decoder;
pub mod llr_scale;
pub mod reed_muller;

pub use cube_code::{CubeCode, RmScratch, SoftDecision, TiltSchedule};
pub use eg_cyclic::{
    EgCyclic, EgDecision, EgPackedDecision, EgSoftDecision, EgSoftPackedDecision, EgSoftScratch,
};
pub use gldpc::{GldpcDecision, GldpcRate, GldpcScratch, HypercubeGldpc};
pub use hypercube::HyperCube;
pub use llr_scale::LlrScaleEstimator;
pub use reed_muller::ReedMuller;

use alloc::{string::String, vec::Vec};
use core::fmt;

/// A bit string; index 0 is the leftmost character of its text form.
pub type Bits = Vec<bool>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidParams { cw_dims: u32, p_dims: u32 },
    InvalidOrder { r: u32, m: u32 },
    Length { expected: usize, got: usize },
    NotBinary(char),
    Unsupported(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::InvalidParams { cw_dims, p_dims } => write!(
                f,
                "invalid cube code: need 0 < dims <= {} and parity dims < dims, got dims={cw_dims}, parity dims={p_dims}",
                cube_code::MAX_DIMS
            ),
            Error::InvalidOrder { r, m } => write!(f, "invalid Reed-Muller code RM({r},{m}): need r < m"),
            Error::Length { expected, got } => write!(f, "expected {expected} bits, got {got}"),
            Error::NotBinary(c) => write!(f, "not a binary digit: {c:?}"),
            Error::Unsupported(what) => write!(f, "unsupported: {what}"),
        }
    }
}

impl core::error::Error for Error {}

pub fn parse_bits(s: &str) -> Result<Bits, Error> {
    s.chars()
        .map(|c| match c {
            '0' => Ok(false),
            '1' => Ok(true),
            other => Err(Error::NotBinary(other)),
        })
        .collect()
}

pub fn format_bits(bits: &[bool]) -> String {
    bits.iter().map(|&b| if b { '1' } else { '0' }).collect()
}

/// Which codes can be shared between threads: checked at compile time, with and without `std`.
#[cfg(test)]
mod thread_safety {
    use super::*;

    fn send_sync<T: Send + Sync>() {}
    fn send<T: Send>() {}

    #[test]
    fn codes_are_send_and_sync() {
        send_sync::<HypercubeGldpc>();
        send_sync::<EgCyclic>();
        send::<RmScratch>(); // one per thread: it moves between threads but is not shared
        #[cfg(feature = "std")]
        {
            send_sync::<CubeCode>();
            send_sync::<ReedMuller>();
        }
    }
}
