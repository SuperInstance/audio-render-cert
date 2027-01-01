# PRE-REGISTRATION — audio-render-cert 0.1.0 (frozen before the first test)

Lane: grok9 audio-render. Date: 2027-01-01 UTC (local 2026-12-31 AKST).
Written BEFORE any `cargo test`, `cargo clippy`, or battery score of this
crate. The kill is never re-tuned.

## Object

A publishable Rust crate `audio-render-cert` 0.1.0. It renders one named
CPU-reference fixture to a PCM buffer and certifies bit-exactness by a
sha256 digest of those bytes. It also runs a 7-bit MIDI scaling battery
across 128 declared regimes and a 16-bit exhaustive scaling leg. The
Python companion is an independent oracle for the scaling batteries and
for digest / first-divergence checks. It is not a crate dependency.

crates.io name check at freeze: `audio-render-cert` absent (HTTP 404).
The crate is therefore named `audio-render-cert` 0.1.0.

## Live organ versions (crates.io, User-Agent nightshift-ledger, freeze)

| crate | max | rust-version |
|---|---|---|
| pose-band-cert | 0.1.1 | 1.70 |
| dyadic-exact | 0.2.0 | 1.74 |
| deterministic-transcendental | 0.1.2 | 1.86 |
| ternary-engine-q32 | 0.3.0 | 1.70 |
| bitplane-ternary | 0.1.1 | 1.70 |
| honest-core (pose-band lock) | pin 0.1.1 | 1.70 |
| fidelity-cert (pose-band lock) | pin 0.1.1 | 1.70 |

MSRV of this crate inherits the MAX: **1.86**, from
`deterministic-transcendental` 0.1.2. v3 lock is required only when
MSRV < 1.78; 1.86 does not trigger that rule. The lockfile is still
committed.

## What a regime is (frozen)

A **regime** is one declared MIDI Control Change index `r` in `{0,…,127}`.
M2-115-U v1.0.1 §3.1 assigns Min-Center-Max scaling to every Control
Change message. Each regime therefore runs the same declared MCM law.
The 128 regimes are 128 declared controllers, not 128 distinct maps.
The denominator is `128 × 128`, not a collapsed unique-map count.

Zero-Extension and Stepped are named extra legs with their own
denominators. They are not folded into the 128 CC regimes.

## Named fixture (frozen)

`sine-cc-v0`:

- sample rate 8000 Hz, 256 mono samples, PCM i16 little-endian
- MIDI note 69, frequency 440 Hz exactly
- 7-bit velocity 100, upscaled Min-Center-Max 7→16
- amplitude = `vel16 * 2^-16` as an exact dyadic
- oscillator phase increment from pinned `PI_Q64` of
  `deterministic-transcendental` 0.1.2:
  `phase_inc = round_half_away((2 * PI_Q64 * 440) / 8000)` in Q64.64
- three partials at 1×, 2×, 3× phase; each sample uses
  `sin_q64` (pinned approximation, **not** exact sine)
- ternary weights `[+1, −1, +1]` mix the three partial magnitudes
  through `bitplane-ternary` 0.1.1 `matvec_exact`; the same mix must
  equal `ternary-engine-q32` 0.3.0 `try_matvec` bits, or the render
  refuses
- mix and amplitude scaling use `dyadic-exact` 0.2.0; overflow refuses
- PCM conversion, integer only, no `f32`/`f64` on the decision path:
  `q = mix * 32767`; round half away from zero to integer; if the
  integer is outside `[-32768, 32767]`, refuse; emit i16 LE
- digest = SHA-256 of the 512 PCM bytes, via `dyadic-exact::sha256`

`pose-band-cert` 0.1.1 certifies a declared band on a stream whose keys
are the fixture velocity held as Q16 units. An identity replace with
epsilon 0 must ACCEPT. A planted replace that leaves the declared band
must REFUSE-DELTA. This is a band certificate. It is not an audio
determinism claim.

## Frozen kill

The crate is **killed** unless ALL of the following hold. Counts print
denominators.

1. **K1 digest-stable.** Two renders of `sine-cc-v0` are byte-identical.
   Digests match. Score **2/2** renders identical, **1/1** digest pair.
2. **K2 planted perturbation.** For each frozen sample index
   `{0, 128, 255}`, flip that one i16 by XOR `0x0001`. The digest
   changes, and first-divergence localization returns that exact index.
   Score **3/3** digest changes and **3/3** localized.
3. **K3 7-bit battery.** For each of 128 regimes and each of 128
   seven-bit inputs, MCM 7→16 matches the independent Python oracle.
   Score **16384/16384**.
4. **K4 16-bit exhaustive.** For each of 128 regimes and each of 65536
   sixteen-bit inputs, MCM downscale 16→7 (`>> 9`) matches the
   independent Python oracle. Score **8388608/8388608**.
   Extra finite legs, scored separately:
   - ZE 7→16 upscale: **128/128**
   - ZE 16→7 rounding downscale: **65536/65536**
   - MCM Table 5 rows `{0,5,30,32,64,70,96,120,127}`: **9/9**
5. **K5 naive translator.** On MCM 7→16, every input `<= 64` agrees
   with naive `src << 9`. Every input `> 64` is compared with naive
   `src << 9`. The crate matches MCM, not naive, on every above-center
   value where the two maps differ. The differing count is printed
   with denominator 63 (inputs 65..=127). A crate that accepts the
   naive map on those values is killed.
6. **K6 spec-table inconsistency kept.** Fetched M2-115-U v1.0.1
   Table 9 lists 7-bit 127 → `1019392` / `0xF8E00`. The ZE pseudocode
   `src << 9` yields `65024` / `0xFE00`. The crate and the oracle
   implement the pseudocode. The table row is recorded as an
   inconsistency. It is not silently rewritten into a false match.
   Score: pseudocode match **1/1**; table-row identity with
   pseudocode **0/1** (the negative is the deliverable).
7. **K7 pose-band organ.** Identity velocity replace, epsilon 0:
   ACCEPT **1/1**. Planted out-of-band replace: REFUSE-DELTA **1/1**.
8. **K8 ternary parity.** On the frozen fixture partials, bitplane
   `matvec_exact` bits equal ternary-engine `try_matvec` bits on
   **256/256** samples. A reserved trit code refuses.

Failure condition (kill fires): any K1–K8 cell misses its frozen
denominator, or a rate is printed without its denominator, or a
browser / GPU / cross-device determinism claim is published.

## Independent oracle (frozen)

`python/oracle.py` implements M2-115 pseudocode from the fetched
spec text, SHA-256 via `hashlib`, and first-divergence by scanning
PCM bytes. It does not import this crate, `dyadic-exact`, or
`deterministic-transcendental`. Render-sample independence is
limited: the oscillator uses the published pinned organ; the oracle
does not re-implement `sin_q64`. That limit is disclosed.

## Honest negatives (deliverable, same font)

- Web Audio API 1.1 Editor's Draft, 21 December 2026, remeasured at
  freeze: **0** hits for `determinis`, **0** hits for `bit-exact`.
  This crate does **not** claim browser determinism.
- Web MIDI 2.0 API: W3C Audio WG charter draft state **No draft**
  (frontier-sub-audio, measured 2026-12-31). This crate does **not**
  claim a Web MIDI 2.0 render path.
- NVFP4 / GPU leg: **CouldNotLook** on this hardware (RTX 4050,
  sm_89; native NVFP4 needs sm_120). Label **[design]**. CPU
  dyadic decode is not a GPU measurement.
- One machine is not a cross-device claim.
- `deterministic-transcendental` is a pinned approximation.
- M2-115 is recommended practices. The certificate names the
  declared regime and method. It is not universal MIDI 2.0
  conformance.
- 32-bit exhaustive (`2^32` inputs) is finite and **not run**.
  Not-run is not a pass.

## What is NOT in the kill

- Publishing. Root publishes.
- Browser OfflineAudioContext renders.
- GPU / NVFP4 tensor-core recompute.
- HARP device-in-the-loop.
- Cross-physical-device replay.

## Cross-model consult before this freeze

Claude Haiku 4.5 (`deepinfra/anthropic/claude-haiku-4-5`).
Accepted: define regime; keep the Python oracle off the Rust path;
justify each organ in the render or band path; state 16-bit scope.
Rejected: drop MSRV to 1.70 (house law inherits MAX 1.86);
`f64` PCM conversion (decision path stays integer/dyadic);
treat pose-band / ternary as optional future modes (the task
requires composing the named organs); treat 65536×128 integer
downscales as too expensive to freeze (they are finite and cheap).

## MSRV lock procedure (pre-registered)

MSRV is 1.86. `cargo +1.86.0 test --locked` is the MSRV gate.
Clippy gate is `cargo +1.101.0 clippy --all-targets -- -D warnings`.
