//! # audio-render-cert
//!
//! CPU-reference deterministic render certificate. A named fixture is
//! rendered to PCM and certified by a sha256 digest of those bytes.
//! A 7-bit MIDI battery runs across 128 declared regimes. A 16-bit
//! exhaustive leg runs where the domain is finite.
//!
//! This crate does not claim browser determinism, GPU NVFP4 replay, or
//! cross-device identity. See `RESULTS.md`.
//!
//! ```
//! use audio_render_cert::{digest_hex, render_fixture, FIXTURE_NAME};
//!
//! let a = render_fixture(FIXTURE_NAME).unwrap();
//! let b = render_fixture(FIXTURE_NAME).unwrap();
//! assert_eq!(a, b);
//! assert_eq!(a.len(), 512);
//! assert_eq!(digest_hex(&a).len(), 64);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod band;
pub mod battery;
pub mod digest;
pub mod error;
pub mod pcm;
pub mod render;
pub mod scale;

pub use band::{velocity_band_cells, BandCells};
pub use battery::{
    battery16, battery7, battery_ze16, battery_ze7, naive_score, table5_score, table9_127,
    NaiveScore, Score, REGIMES, SEVEN, SIXTEEN,
};
pub use digest::{digest, digest_hex, first_divergence, perturb_sample};
pub use error::CertError;
pub use render::{
    render_fixture, ternary_parity_hits, FIXTURE_NAME, FREQ_HZ, NOTE, SAMPLE_COUNT, SAMPLE_RATE,
    VELOCITY7, WEIGHTS,
};
pub use scale::{mcm_down, mcm_up, naive_up, ze_down_round, ze_up};

/// Crate version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
