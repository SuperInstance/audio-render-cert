//! Integer PCM conversion. No floating point on the decision path.

use dyadic_exact::Dyadic;

use crate::error::CertError;

/// `mix * 32767`, round half away from zero, refuse outside i16.
pub fn dyadic_to_i16(mix: &Dyadic, index: usize) -> Result<i16, CertError> {
    let scaled = mix.mul(&Dyadic::from_int(32767))?;
    let n = round_half_away(&scaled)?;
    if n < i128::from(i16::MIN) || n > i128::from(i16::MAX) {
        return Err(CertError::PcmRange { index });
    }
    Ok(n as i16)
}

/// Round a dyadic to the nearest integer, ties away from zero.
pub fn round_half_away(d: &Dyadic) -> Result<i128, CertError> {
    let mant = d.mantissa();
    let exp = d.exponent();
    if mant == 0 {
        return Ok(0);
    }
    if exp >= 0 {
        let shift = u32::try_from(exp).map_err(|_| CertError::Overflow)?;
        if shift >= 127 {
            return Err(CertError::Overflow);
        }
        return mant.checked_shl(shift).ok_or(CertError::Overflow);
    }
    let k = u32::try_from(-exp).map_err(|_| CertError::Overflow)?;
    if k >= 128 {
        return Ok(0);
    }
    let neg = mant < 0;
    let mag = mant.unsigned_abs();
    let half = 1u128 << (k - 1);
    let rounded = mag.checked_add(half).ok_or(CertError::Overflow)? >> k;
    let signed = i128::try_from(rounded).map_err(|_| CertError::Overflow)?;
    Ok(if neg { -signed } else { signed })
}

/// Round `num / den` half away from zero. `den > 0`.
pub fn round_div_half_away(num: i128, den: i128) -> Result<i128, CertError> {
    if den <= 0 {
        return Err(CertError::Range);
    }
    let neg = num < 0;
    let mag = num.unsigned_abs();
    let d = den as u128;
    let half = d / 2;
    let rounded = mag.checked_add(half).ok_or(CertError::Overflow)? / d;
    let signed = i128::try_from(rounded).map_err(|_| CertError::Overflow)?;
    Ok(if neg { -signed } else { signed })
}
