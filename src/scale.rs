//! M2-115-U v1.0.1 bit scaling. Integer only. Loud range refuse.

use crate::error::CertError;

/// Min-Center-Max upscale. Spec §3.3.1. `src_bits > 1`, `dst_bits <= 32`.
pub fn mcm_up(src: u32, src_bits: u8, dst_bits: u8) -> Result<u32, CertError> {
    if src_bits <= 1 || dst_bits > 32 || src_bits >= dst_bits {
        return Err(CertError::Range);
    }
    let src_max = max_value(src_bits)?;
    if src > src_max {
        return Err(CertError::Range);
    }
    let scale_bits = dst_bits - src_bits;
    let src_center = 1u32 << (src_bits - 1);
    let mut bit_shifted = src
        .checked_shl(u32::from(scale_bits))
        .ok_or(CertError::Overflow)?;
    if src <= src_center {
        return Ok(bit_shifted);
    }
    let repeat_bits = src_bits - 1;
    let repeat_mask = (1u32 << repeat_bits) - 1;
    let mut repeat_value = src & repeat_mask;
    if scale_bits > repeat_bits {
        repeat_value = repeat_value
            .checked_shl(u32::from(scale_bits - repeat_bits))
            .ok_or(CertError::Overflow)?;
    } else {
        repeat_value >>= repeat_bits - scale_bits;
    }
    while repeat_value != 0 {
        bit_shifted |= repeat_value;
        repeat_value >>= repeat_bits;
    }
    if bit_shifted > max_value(dst_bits)? {
        return Err(CertError::Range);
    }
    Ok(bit_shifted)
}

/// Min-Center-Max downscale. Spec §3.4.1: `src >> (src_bits - dst_bits)`.
pub fn mcm_down(src: u32, src_bits: u8, dst_bits: u8) -> Result<u32, CertError> {
    if dst_bits == 0 || dst_bits >= src_bits || src_bits > 32 {
        return Err(CertError::Range);
    }
    if src > max_value(src_bits)? {
        return Err(CertError::Range);
    }
    Ok(src >> (src_bits - dst_bits))
}

/// Zero-extension upscale. Spec §4.3.1: `src << scaleBits`.
pub fn ze_up(src: u32, src_bits: u8, dst_bits: u8) -> Result<u32, CertError> {
    if src_bits == 0 || dst_bits > 32 || src_bits >= dst_bits {
        return Err(CertError::Range);
    }
    if src > max_value(src_bits)? {
        return Err(CertError::Range);
    }
    let scale_bits = dst_bits - src_bits;
    let out = src
        .checked_shl(u32::from(scale_bits))
        .ok_or(CertError::Overflow)?;
    if out > max_value(dst_bits)? {
        return Err(CertError::Range);
    }
    Ok(out)
}

/// Zero-extension rounding downscale. Spec §4.4.1.
pub fn ze_down_round(src: u32, src_bits: u8, dst_bits: u8) -> Result<u32, CertError> {
    if dst_bits == 0 || dst_bits >= src_bits || src_bits > 32 {
        return Err(CertError::Range);
    }
    if src > max_value(src_bits)? {
        return Err(CertError::Range);
    }
    let scale_bits = src_bits - dst_bits;
    let half = 1u32 << (scale_bits - 1);
    let shifted = src.checked_add(half).ok_or(CertError::Overflow)? >> scale_bits;
    let max = max_value(dst_bits)?;
    Ok(if shifted > max { max } else { shifted })
}

/// Naive left shift. Not the MCM map above center.
pub fn naive_up(src: u32, src_bits: u8, dst_bits: u8) -> Result<u32, CertError> {
    ze_up(src, src_bits, dst_bits)
}

/// Largest value of `bits` bits.
pub fn max_value(bits: u8) -> Result<u32, CertError> {
    if bits == 0 || bits > 32 {
        return Err(CertError::Range);
    }
    if bits == 32 {
        Ok(u32::MAX)
    } else {
        Ok((1u32 << bits) - 1)
    }
}

/// Frozen Table 5 rows: 7-bit input, expected 16-bit MCM output.
pub const TABLE5: [(u32, u32); 9] = [
    (0, 0),
    (5, 2560),
    (30, 15360),
    (32, 16384),
    (64, 32768),
    (70, 35888),
    (96, 49412),
    (120, 61895),
    (127, 65535),
];

/// Fetched Table 9 row for 7-bit 127. The ZE pseudocode yields 65024.
pub const TABLE9_127_LISTED: u32 = 1_019_392;
