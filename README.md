# audio-render-cert

You have a named render recipe. You want to know whether two CPU runs
produced the same bytes, and whether a one-sample change is caught and
pointed at. This crate renders one frozen fixture, hashes the PCM, and
runs the MIDI scaling batteries that sit in front of that render.

It does not certify a browser, a GPU, or a second machine.

## What it does

- Renders fixture `sine-cc-v0`: 8000 Hz, 256 mono i16 samples, MIDI note
  69, 7-bit velocity 100.
- Upscales that velocity with M2-115-U Min-Center-Max 7→16.
- Mixes three pinned-sine partials with ternary weights `[+1, −1, +1]`.
- Hashes the 512 PCM bytes with SHA-256.
- Runs a 7-bit battery on 128 declared Control Change regimes
  (128 × 128 = 16384) and a 16-bit exhaustive MCM downscale
  (65536 × 128 = 8388608).

```rust
use audio_render_cert::{digest_hex, render_fixture, FIXTURE_NAME};

let a = render_fixture(FIXTURE_NAME).unwrap();
let b = render_fixture(FIXTURE_NAME).unwrap();
assert_eq!(a, b);
assert_eq!(digest_hex(&a).len(), 64);
assert_eq!(
    digest_hex(&a),
    "1f22632754b6aaf58dceae3d8f69649757780647709dfbcd72b78f9d306a85f7"
);
```

```text
cargo test --locked
audio-render-cert render
audio-render-cert battery
audio-render-cert certify
```

## What a regime is

A regime is one MIDI Control Change index `0..=127`. M2-115-U v1.0.1
§3.1 assigns Min-Center-Max to every Control Change. The 128 maps are
the same law on 128 declared controllers. The denominator stays
`128 × 128`.

## Honest limits

- Web Audio API 1.1 Editor's Draft, 21 December 2026: 0 hits for
  `determinis`, 0 hits for `bit-exact`. No browser determinism claim.
- Web MIDI 2.0: draft state No draft. No Web MIDI 2.0 render path.
- NVFP4 / GPU: CouldNotLook on RTX 4050 sm_89. Label `[design]`.
- `deterministic-transcendental` sine is a pinned approximation.
- M2-115 is recommended practices, not universal MIDI 2.0 conformance.
- Table 9 lists 7-bit 127 → 1019392; the ZE pseudocode yields 65024.
  The crate follows the pseudocode and keeps the table row as a
  recorded inconsistency.
- One machine is not a cross-device claim.
- 32-bit exhaustive is finite and was not run.

Measured denominators live in `RESULTS.md`.

MSRV 1.86, inherited from `deterministic-transcendental` 0.1.2.
`#![forbid(unsafe_code)]`. License: MIT OR Apache-2.0.
