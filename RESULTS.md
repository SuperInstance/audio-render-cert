# RESULTS — audio-render-cert 0.1.0

Lane: grok9 audio-render. Date: 2027-01-01 UTC.
PRE-REGISTRATION.md sha256
`ca767942d4673e28a22d62290984e4ba7ea17fe64b25431c12b3cfb129b676a3`
(frozen 2027-01-01T05:10:05Z, before the first `cargo test`; unchanged
after the kill battery).

Labels: `[measured]` read off a crate run; `[verified-by-fetch]` live
registry or spec read; `[design]` a stipulation; `[inferred]` reasoned.

The kill was not re-tuned after measurement.

## Kill

| cell | result |
|---|---|
| K1 two renders byte-identical | **2/2** |
| K1 digest pair | **1/1** |
| K2 digest changes | **3/3** |
| K2 localized | **3/3** |
| K3 MCM 7→16 | **16384/16384** |
| K4 MCM 16→7 | **8388608/8388608** |
| K4 ZE 7→16 | **128/128** |
| K4 ZE 16→7 rounding | **65536/65536** |
| K4 Table 5 | **9/9** |
| K5 below/center MCM = naive | **65/65** |
| K5 above-center MCM ≠ naive | **63/63** |
| K5 crate equals MCM above center | **63/63** |
| K6 ZE pseudocode 127→16 | **65024** (**1/1**) |
| K6 Table 9 row identity with pseudocode | **0/1** |
| K7 identity band | ACCEPT **1/1** |
| K7 planted out-of-band | REFUSE-DELTA **1/1** |
| K8 ternary parity | **256/256** |

Fixture `sine-cc-v0` digest [measured]:
`1f22632754b6aaf58dceae3d8f69649757780647709dfbcd72b78f9d306a85f7`

Planted indices `{0, 128, 255}` each changed the digest and localized
to that index. Python `hashlib` matched the crate digest on the same
PCM bytes. [measured]

## Gates

| gate | result |
|---|---|
| `cargo test --locked --all-targets` stable 1.99.1 | 10/10 kill tests |
| `cargo test --locked --doc` stable | 2/2 |
| `cargo +1.86.0 test --locked --all-targets` | 10/10 |
| `cargo +1.86.0 test --locked --doc` | 2/2 |
| `cargo +1.101.0 clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

MSRV 1.86 inherited from `deterministic-transcendental` 0.1.2.
Lockfile is v4. v3 is required only when MSRV < 1.78.

## Organs composed (published pins)

| crate | pin |
|---|---|
| pose-band-cert | 0.1.1 |
| dyadic-exact | 0.2.0 |
| deterministic-transcendental | 0.1.2 |
| ternary-engine-q32 | 0.3.0 |
| bitplane-ternary | 0.1.1 |
| honest-core | 0.1.1 |
| fidelity-cert | 0.1.1 |

Lock also resolved pose-band-cert transitive crates: interval-core
0.1.4, bvh-canon 0.1.1, motion-replay-cert 0.1.1, actor-clocks 0.1.1,
tick-tape 0.1.1. [measured from Cargo.lock]

crates.io `audio-render-cert` remained absent (HTTP 404) at freeze.
[verified-by-fetch]

## Honest negatives

- Web Audio API 1.1 Editor's Draft, 21 December 2026, remeasured
  2027-01-01T05:09Z: **0** `determinis` hits, **0** `bit-exact` hits
  in 2,721,391 characters. [measured] No browser determinism claim.
- Web MIDI 2.0 API: draft state **No draft** (W3C Audio WG charter,
  frontier-sub-audio, measured 2026-12-31). No Web MIDI 2.0 path.
- NVFP4 / GPU: **CouldNotLook** on RTX 4050 sm_89. Native NVFP4 needs
  sm_120. Label **[design]**.
- One machine is not a cross-device claim.
- `sin_q64` is a pinned approximation. Eleven fixture partials landed
  on exactly 1.0 and mapped to Q0.32 `u32::MAX`. [measured]
- M2-115-U v1.0.1 Table 9 lists 127 → 1019392 / 0xF8E00. ZE
  pseudocode yields 65024 / 0xFE00. The crate follows the pseudocode.
  [verified-by-fetch]
- 32-bit exhaustive (`2^32`) was not run. Not-run is not a pass.

## Blast radius

New crate. 0 consumers. Not published.
