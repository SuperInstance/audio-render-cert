//! SHA-256 of PCM bytes, via the published dyadic-exact hasher.

use dyadic_exact::sha256::{sha256, sha256_hex};

use crate::error::CertError;

/// Raw digest of `bytes`.
pub fn digest(bytes: &[u8]) -> [u8; 32] {
    sha256(bytes)
}

/// Lowercase hex digest of `bytes`.
pub fn digest_hex(bytes: &[u8]) -> String {
    let (hex, _) = sha256_hex(bytes);
    String::from_utf8(hex.to_vec()).expect("hex is ascii")
}

/// First sample index whose i16 LE pair differs. `None` if identical.
pub fn first_divergence(a: &[u8], b: &[u8]) -> Result<Option<usize>, CertError> {
    if a.len() != b.len() || a.len() % 2 != 0 {
        return Err(CertError::LengthMismatch);
    }
    let n = a.len() / 2;
    for i in 0..n {
        if a[2 * i] != b[2 * i] || a[2 * i + 1] != b[2 * i + 1] {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// Copy `pcm` and XOR one sample with `0x0001`.
pub fn perturb_sample(pcm: &[u8], index: usize) -> Result<Vec<u8>, CertError> {
    if pcm.len() % 2 != 0 {
        return Err(CertError::LengthMismatch);
    }
    let n = pcm.len() / 2;
    if index >= n {
        return Err(CertError::Range);
    }
    let mut out = pcm.to_vec();
    let lo = 2 * index;
    let sample = i16::from_le_bytes([out[lo], out[lo + 1]]);
    let flipped = sample ^ 0x0001;
    out[lo..lo + 2].copy_from_slice(&flipped.to_le_bytes());
    Ok(out)
}
