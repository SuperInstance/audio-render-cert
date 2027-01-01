//! Loud refusal types. Overflow never wraps.

use core::fmt;

/// Every failure on the certificate path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CertError {
    /// A named fixture is not in the frozen table.
    UnknownFixture,
    /// Exact arithmetic overflowed. The render is refused.
    Overflow,
    /// A scaled MIDI value left its declared bit width.
    Range,
    /// PCM conversion left the i16 range. The render is refused.
    PcmRange {
        /// Sample index that refused.
        index: usize,
    },
    /// Bitplane and ternary-engine mixes disagreed.
    TernaryParity {
        /// Sample index that refused.
        index: usize,
    },
    /// A reserved trit code was supplied.
    ReservedTrit,
    /// `|sin_q64|` was not strictly below 1, so Q0.32 magnitude refused.
    SinMagnitude,
    /// pose-band-cert refused to issue a report.
    Band(String),
    /// Two PCM buffers have different lengths.
    LengthMismatch,
}

impl fmt::Display for CertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFixture => f.write_str("unknown fixture"),
            Self::Overflow => f.write_str("exact overflow"),
            Self::Range => f.write_str("value outside declared bit width"),
            Self::PcmRange { index } => write!(f, "PCM range refuse at sample {index}"),
            Self::TernaryParity { index } => {
                write!(f, "ternary parity refuse at sample {index}")
            }
            Self::ReservedTrit => f.write_str("reserved trit code"),
            Self::SinMagnitude => f.write_str("pinned sine magnitude refused"),
            Self::Band(s) => write!(f, "pose-band-cert: {s}"),
            Self::LengthMismatch => f.write_str("PCM length mismatch"),
        }
    }
}

impl std::error::Error for CertError {}

impl From<dyadic_exact::Error> for CertError {
    fn from(_: dyadic_exact::Error) -> Self {
        Self::Overflow
    }
}

impl From<dyadic_exact::gemm::GemmError> for CertError {
    fn from(_: dyadic_exact::gemm::GemmError) -> Self {
        Self::Overflow
    }
}
