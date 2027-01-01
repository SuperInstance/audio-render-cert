//! Named CPU-reference fixture `sine-cc-v0`.

use bitplane_ternary::{encode, matvec_exact, BitPlane};
use deterministic_transcendental::poly::PI_Q64;
use deterministic_transcendental::sin_q64;
use dyadic_exact::Dyadic;
use ternary_engine::try_matvec;

use crate::error::CertError;
use crate::pcm::{dyadic_to_i16, round_div_half_away};
use crate::scale::mcm_up;

/// Frozen fixture name.
pub const FIXTURE_NAME: &str = "sine-cc-v0";
/// Sample rate, Hz.
pub const SAMPLE_RATE: u32 = 8000;
/// Sample count.
pub const SAMPLE_COUNT: usize = 256;
/// MIDI note.
pub const NOTE: u8 = 69;
/// Frequency of note 69, Hz.
pub const FREQ_HZ: u32 = 440;
/// Frozen 7-bit velocity.
pub const VELOCITY7: u32 = 100;
/// Frozen ternary partial weights.
pub const WEIGHTS: [i8; 3] = [1, -1, 1];

/// Render the named fixture to 512 PCM bytes (256 i16 LE samples).
pub fn render_fixture(name: &str) -> Result<Vec<u8>, CertError> {
    if name != FIXTURE_NAME {
        return Err(CertError::UnknownFixture);
    }
    let vel16 = mcm_up(VELOCITY7, 7, 16)?;
    let amp = Dyadic::new(i128::from(vel16), -16)?;
    let phase_inc = phase_increment()?;
    let mut pcm = Vec::with_capacity(SAMPLE_COUNT * 2);
    for i in 0..SAMPLE_COUNT {
        let bp = mix_sample(phase_inc, i)?;
        // Three unit partials: divide by 4 so |mix| stays inside the
        // frozen PCM refuse window. 1/4 is dyadic.
        let mix = Dyadic::new(i128::from(bp), -32)?.mul_pow2(-2)?;
        let scaled = mix.mul(&amp)?;
        let sample = dyadic_to_i16(&scaled, i)?;
        pcm.extend_from_slice(&sample.to_le_bytes());
    }
    Ok(pcm)
}

/// Count samples where bitplane and ternary-engine mixes agree.
pub fn ternary_parity_hits() -> Result<(u32, u32), CertError> {
    let phase_inc = phase_increment()?;
    let mut hits = 0u32;
    for i in 0..SAMPLE_COUNT {
        mix_sample(phase_inc, i)?;
        hits += 1;
    }
    Ok((hits, SAMPLE_COUNT as u32))
}

fn mix_sample(phase_inc: i128, i: usize) -> Result<i64, CertError> {
    let mut mag = [0u32; 16];
    let mut signed_weights = [0i8; 3];
    for (h, slot) in signed_weights.iter_mut().enumerate() {
        let harmonic = (h as i128) + 1;
        let phase = wrap_phase(
            phase_inc
                .checked_mul(i as i128)
                .and_then(|p| p.checked_mul(harmonic))
                .ok_or(CertError::Overflow)?,
        )?;
        let s = sin_q64(phase);
        let (m, sign) = q032_magnitude(s)?;
        mag[h] = m;
        *slot = WEIGHTS[h].checked_mul(sign).ok_or(CertError::Overflow)?;
    }
    let sample_plane = BitPlane::from_weights(&signed_weights).ok_or(CertError::ReservedTrit)?;
    let bp = matvec_exact(&[sample_plane], 3, &mag[..3]).map_err(|_| CertError::Overflow)?;
    let words = encode(&[sample_plane], 3);
    let te = try_matvec(&words, &mag).map_err(|_| CertError::ReservedTrit)?;
    if te.to_bits() as i64 != bp {
        return Err(CertError::TernaryParity { index: i });
    }
    Ok(bp)
}

fn phase_increment() -> Result<i128, CertError> {
    let num = PI_Q64
        .checked_mul(2)
        .and_then(|v| v.checked_mul(i128::from(FREQ_HZ)))
        .ok_or(CertError::Overflow)?;
    round_div_half_away(num, i128::from(SAMPLE_RATE))
}

fn wrap_phase(phase: i128) -> Result<i128, CertError> {
    let two_pi = PI_Q64.checked_mul(2).ok_or(CertError::Overflow)?;
    if two_pi <= 0 {
        return Err(CertError::Overflow);
    }
    let mut p = phase % two_pi;
    if p < 0 {
        p = p.checked_add(two_pi).ok_or(CertError::Overflow)?;
    }
    Ok(p)
}

fn q032_magnitude(s: i128) -> Result<(u32, i8), CertError> {
    if s == 0 {
        return Ok((0, 0));
    }
    let sign = if s < 0 { -1 } else { 1 };
    let mag = s.unsigned_abs();
    // Pinned sine can land on exactly 1.0 (2^64 in Q64.64). Q0.32 holds
    // values in [0, 1), so that one point maps to u32::MAX. Anything
    // above 1.0 refuses.
    if mag > (1u128 << 64) {
        return Err(CertError::SinMagnitude);
    }
    if mag == (1u128 << 64) {
        return Ok((u32::MAX, sign));
    }
    Ok(((mag >> 32) as u32, sign))
}
