# PRE-REGISTRATION — audio-render-cert 0.1.1

Frozen 2027-01-01 (UTC) BEFORE the first 0.1.1 test. Never re-tuned.

## Why this version exists

The published 0.1.0 crate's GitHub CI was RED (run 53099964183): four kill tests
(`k1_two_renders_digest_stable`, `k2_planted_perturbation_localizes`,
`k3_seven_bit_battery_matches_oracle`, `k4_sixteen_bit_exhaustive_matches_oracle`)
panicked with `FileNotFoundError` on `/home/proart/tmp/arc-mcm16.bin`.

Root cause: `tests/kill.rs` computed its scratch path as

    std::env::var("TMPDIR").unwrap_or_else(|_| "/home/proart/tmp".into())

CI runners do not set `TMPDIR`, so the hardcoded fallback was used and that
directory does not exist in a clean runner. The kills passed locally only
because the local gate exports `TMPDIR=/home/proart/tmp`. The crate was
therefore NOT standalone-reproducible in CI. This is a portability defect, not
a measurement change.

## Scope of this patch (minimal, behavior-preserving)

1. `tests/kill.rs::tmp_path` uses `std::env::temp_dir().join(name)` — honors
   `TMPDIR` when set, otherwise the platform temp dir. No new dependency.
2. `Cargo.toml`: version 0.1.0 -> 0.1.1; `exclude` gains `gate.log` (a local
   gate log with machine-local absolute paths was shipped in the 0.1.0
   tarball — packaging hygiene).
3. `tests/kill.rs`: the pinned `PRE_SHA` constant is updated to the hash of
   this document, and `PRE-REGISTRATION-v1.md` / `PRE-REGISTRATION-v1.sha256`
   preserve the 0.1.0 freeze verbatim (sha256
   `ca767942d4673e28a22d62290984e4ba7ea17fe64b25431c12b3cfb129b676a3`).

NOT changed: `src/**` (byte-identical), `python/oracle.py` (byte-identical),
all kill assertions, all digests, all expected values, all fixture data, the
dependency set, the MSRV, the license fields.

## Frozen kills (denominators required)

| id | kill | expectation |
|---|---|---|
| K0 | 0.1.0 suite re-fires | all 10 tests + 2 doctests pass, identical per-test outcomes to the 0.1.0 baseline |
| K1 | two renders byte-identical | digest pair unchanged (`1f22632754b6aaf58dceae3d8f69649757780647709dfbcd72b78f9d306a85f7`) |
| K2 | planted perturbation changes the digest and localizes | 3/3 |
| K3 | 7-bit battery matches the oracle | 16384/16384 |
| K4 | 16-bit exhaustive matches the oracle | 8388608/8388608 |
| K5 | **NEW — clean-environment portability** | the kill battery passes with `TMPDIR` unset and with a temp dir that does not contain `/home/proart/tmp`; this is the kill that failed in 0.1.0 CI |
| K6 | oracle computation unchanged | `python/oracle.py` sha256 identical to 0.1.0; the oracle's own outputs identical |
| K7 | no new dependency | dependency set identical to 0.1.0 |
| K8 | the old freeze is preserved | `PRE-REGISTRATION-v1.md` sha256 == `ca767942d4673e28a22d62290984e4ba7ea17fe64b25431c12b3cfb129b676a3` |

## Honest boundaries (unchanged from 0.1.0)

- One machine is not a cross-device claim.
- The NVFP4 / GPU leg is `CouldNotLook` on RTX 4050 (sm_89 needs sm_120).
- Web Audio API 1.1 ED (2026-12-21): 0 `determinis` hits, 0 `bit-exact` hits —
  no browser determinism claim.
- Web MIDI 2.0 API: `No draft` — no Web MIDI 2.0 render path.
- `sin_q64` is a pinned approximation, not exact sine.
- M2-115-U v1.0.1 Table 9 lists 127 -> 1019392; the ZE pseudocode yields 65024.
  The crate follows the pseudocode and keeps the table row.
- 32-bit exhaustive was not run. Not-run is not a pass.

## Model-diversity consult (before this freeze)

`deepinfra/anthropic/claude-haiku-4-5` was consulted before this freeze. It
recommended `std::env::temp_dir()` over shipping pre-generated oracle dumps,
on the grounds that the kill battery's integrity depends on runtime oracle
execution rather than cached fixtures, and that pre-generated fixtures become
stale when the oracle changes. That recommendation was adopted. It also
suggested asserting the oracle file was successfully created and holds the
expected bytes; K3/K4 already assert exactly that against the oracle output.