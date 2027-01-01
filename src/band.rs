//! Velocity band certificate via pose-band-cert. Not an audio-determinism claim.

use fidelity_cert::Rational;
use honest_core::Sha256;
use pose_band_cert::{
    certify, Band, BandSet, Edit, EditOp, EditValue, FrameRange, Key, Stream, Unit,
};

use crate::error::CertError;
use crate::render::VELOCITY7;

/// Verdict codes from the two frozen band cells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BandCells {
    /// Identity replace verdict code.
    pub identity: &'static str,
    /// Out-of-band replace verdict code.
    pub planted: &'static str,
}

/// Run the frozen identity and planted band cells.
pub fn velocity_band_cells() -> Result<BandCells, CertError> {
    let stream = velocity_stream()?;
    let bands = BandSet::new(vec![Band::new(
        0,
        FrameRange::new(0, 2).map_err(|e| CertError::Band(format!("{e:?}")))?,
        Rational::zero(),
        Unit::Q16_UNIT,
    )
    .map_err(|e| CertError::Band(format!("{e:?}")))?])
    .map_err(|e| CertError::Band(format!("{e:?}")))?;

    let identity = Edit::new(vec![EditOp::Replace {
        channel: 0,
        frame: 0,
        value: EditValue::Q(VELOCITY7 as i64),
    }]);
    let planted = Edit::new(vec![EditOp::Replace {
        channel: 0,
        frame: 0,
        value: EditValue::Q(VELOCITY7 as i64 + 8),
    }]);
    let id_report =
        certify(&stream, &identity, &bands).map_err(|e| CertError::Band(format!("{e:?}")))?;
    let plant_report =
        certify(&stream, &planted, &bands).map_err(|e| CertError::Band(format!("{e:?}")))?;
    Ok(BandCells {
        identity: id_report.verdict.code(),
        planted: plant_report.verdict.code(),
    })
}

fn velocity_stream() -> Result<Stream, CertError> {
    let den = 1_i128 << 16;
    let exact =
        Rational::new(i128::from(VELOCITY7), den).map_err(|e| CertError::Band(format!("{e:?}")))?;
    let keys = vec![Key {
        channel: 0,
        frame: 0,
        exact,
    }];
    let mut hasher = Sha256::new();
    hasher.update(b"audio-render-cert/velocity-stream/v0");
    hasher.update(&VELOCITY7.to_le_bytes());
    let digest = hasher.finalize();
    Stream::new(
        2,
        vec![0],
        vec![Unit::Q16_UNIT],
        vec![(-128, 256)],
        keys,
        digest,
        "audio-render-cert/velocity-stream/v0",
    )
    .map_err(|e| CertError::Band(format!("{e:?}")))
}
