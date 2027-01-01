# DESIGN — audio-render-cert 0.1.0

The render path is integer and dyadic after the pinned sine. Phase
comes from `PI_Q64`. Each partial is `sin_q64`, a pinned approximation.
Magnitudes enter Q0.32; signs fold into the ternary weights. Pinned
`sin_q64` can land on exactly 1.0. Q0.32 holds `[0, 1)`, so that point
maps to `u32::MAX`. A magnitude above 1.0 refuses. The mix
is checked twice: `bitplane-ternary` `matvec_exact` and
`ternary-engine-q32` `try_matvec`. Disagreement refuses.

The ternary mix of three unit partials is divided by 4 (`mul_pow2(-2)`)
so the frozen PCM refuse window can hold the named fixture. Amplitude
is `vel16 * 2^-16`. PCM is `round_half_away(mix * 32767)`. A value
outside i16 refuses.

`pose-band-cert` certifies a declared epsilon-0 band on the fixture
velocity. That cell is a band certificate.

The Python oracle implements M2-115 from the fetched spec text and
hashes PCM with `hashlib`. It does not re-implement `sin_q64`.
