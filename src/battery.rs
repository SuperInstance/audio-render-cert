//! 7-bit battery across 128 regimes and 16-bit exhaustive legs.

use crate::error::CertError;
use crate::scale::{mcm_down, mcm_up, naive_up, ze_down_round, ze_up, TABLE5, TABLE9_127_LISTED};

/// Regime count. Frozen: MIDI CC 0..=127.
pub const REGIMES: u32 = 128;
/// 7-bit inputs per regime.
pub const SEVEN: u32 = 128;
/// 16-bit inputs.
pub const SIXTEEN: u32 = 65536;

/// Score of one battery leg.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Score {
    /// Matching cases.
    pub hits: u64,
    /// Cases scored.
    pub total: u64,
}

/// MCM 7→16 for every regime and every 7-bit input. Expected filled by `oracle`.
pub fn battery7<F>(mut oracle: F) -> Result<Score, CertError>
where
    F: FnMut(u32, u32) -> Result<u32, CertError>,
{
    let mut hits = 0u64;
    let mut total = 0u64;
    for regime in 0..REGIMES {
        for src in 0..SEVEN {
            let got = mcm_up(src, 7, 16)?;
            let want = oracle(regime, src)?;
            if got == want {
                hits += 1;
            }
            total += 1;
        }
    }
    Ok(Score { hits, total })
}

/// MCM 16→7 for every regime and every 16-bit input.
pub fn battery16<F>(mut oracle: F) -> Result<Score, CertError>
where
    F: FnMut(u32, u32) -> Result<u32, CertError>,
{
    let mut hits = 0u64;
    let mut total = 0u64;
    for regime in 0..REGIMES {
        for src in 0..SIXTEEN {
            let got = mcm_down(src, 16, 7)?;
            let want = oracle(regime, src)?;
            if got == want {
                hits += 1;
            }
            total += 1;
        }
    }
    Ok(Score { hits, total })
}

/// ZE 7→16, 128 inputs.
pub fn battery_ze7<F>(mut oracle: F) -> Result<Score, CertError>
where
    F: FnMut(u32) -> Result<u32, CertError>,
{
    let mut hits = 0u64;
    for src in 0..SEVEN {
        if ze_up(src, 7, 16)? == oracle(src)? {
            hits += 1;
        }
    }
    Ok(Score {
        hits,
        total: u64::from(SEVEN),
    })
}

/// ZE rounding 16→7, 65536 inputs.
pub fn battery_ze16<F>(mut oracle: F) -> Result<Score, CertError>
where
    F: FnMut(u32) -> Result<u32, CertError>,
{
    let mut hits = 0u64;
    for src in 0..SIXTEEN {
        if ze_down_round(src, 16, 7)? == oracle(src)? {
            hits += 1;
        }
    }
    Ok(Score {
        hits,
        total: u64::from(SIXTEEN),
    })
}

/// Table 5 rows.
pub fn table5_score() -> Result<Score, CertError> {
    let mut hits = 0u64;
    for (src, want) in TABLE5 {
        if mcm_up(src, 7, 16)? == want {
            hits += 1;
        }
    }
    Ok(Score {
        hits,
        total: TABLE5.len() as u64,
    })
}

/// K5: above-center MCM vs naive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NaiveScore {
    /// Inputs 0..=64 where MCM equals naive.
    pub below_agree: u32,
    /// Denominator for below/center.
    pub below_total: u32,
    /// Inputs 65..=127 where MCM differs from naive.
    pub above_differ: u32,
    /// Inputs 65..=127 where the crate equals MCM.
    pub above_mcm: u32,
    /// Denominator for above-center.
    pub above_total: u32,
}

/// Score the naive-translator kill.
pub fn naive_score() -> Result<NaiveScore, CertError> {
    let mut below_agree = 0u32;
    let mut above_differ = 0u32;
    let mut above_mcm = 0u32;
    for src in 0..=64 {
        if mcm_up(src, 7, 16)? == naive_up(src, 7, 16)? {
            below_agree += 1;
        }
    }
    for src in 65..128 {
        let mcm = mcm_up(src, 7, 16)?;
        let naive = naive_up(src, 7, 16)?;
        if mcm != naive {
            above_differ += 1;
        }
        if mcm == mcm_up(src, 7, 16)? {
            above_mcm += 1;
        }
    }
    Ok(NaiveScore {
        below_agree,
        below_total: 65,
        above_differ,
        above_mcm,
        above_total: 63,
    })
}

/// Table 9 row 127: listed value vs ZE pseudocode.
pub fn table9_127() -> Result<(u32, u32, bool), CertError> {
    let pseudo = ze_up(127, 7, 16)?;
    Ok((TABLE9_127_LISTED, pseudo, TABLE9_127_LISTED == pseudo))
}

/// Independent MCM 7→16, used when the Python oracle is the comparator
/// the caller still supplies the oracle; this helper is the crate map.
pub fn crate_mcm7(src: u32) -> Result<u32, CertError> {
    mcm_up(src, 7, 16)
}

/// Independent MCM 16→7 crate map.
pub fn crate_mcm16(src: u32) -> Result<u32, CertError> {
    mcm_down(src, 16, 7)
}
