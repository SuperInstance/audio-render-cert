//! Frozen kill battery. PRE-REGISTRATION.md sha256 is pinned.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use audio_render_cert::{
    battery16, battery7, battery_ze16, battery_ze7, digest_hex, first_divergence, mcm_down, mcm_up,
    naive_score, perturb_sample, render_fixture, table5_score, table9_127, ternary_parity_hits,
    velocity_band_cells, ze_down_round, ze_up, FIXTURE_NAME,
};

const PRE_SHA: &str = "ca767942d4673e28a22d62290984e4ba7ea17fe64b25431c12b3cfb129b676a3";

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn tmp_path(name: &str) -> PathBuf {
    let dir = std::env::var("TMPDIR").unwrap_or_else(|_| "/home/proart/tmp".into());
    PathBuf::from(dir).join(name)
}

fn python_dump(cmd: &str, out: &PathBuf) {
    let script = crate_dir().join("python/oracle.py");
    let status = Command::new("python3")
        .arg(&script)
        .arg(cmd)
        .arg(out)
        .status()
        .expect("python3 oracle");
    assert!(status.success(), "oracle {cmd} failed");
}

#[test]
fn pre_registration_hash_is_frozen() {
    let bytes = fs::read(crate_dir().join("PRE-REGISTRATION.md")).unwrap();
    let got = sha256_hex(&bytes);
    assert_eq!(got, PRE_SHA);
    let sidecar = fs::read_to_string(crate_dir().join("PRE-REGISTRATION.sha256")).unwrap();
    assert!(sidecar.starts_with(PRE_SHA));
}

#[test]
fn k1_two_renders_digest_stable() {
    let a = render_fixture(FIXTURE_NAME).unwrap();
    let b = render_fixture(FIXTURE_NAME).unwrap();
    assert_eq!(a.len(), 512);
    assert_eq!(a, b, "K1 byte identity");
    assert_eq!(digest_hex(&a), digest_hex(&b), "K1 digest pair");
    let path = tmp_path("arc-k1.pcm");
    fs::write(&path, &a).unwrap();
    let script = crate_dir().join("python/oracle.py");
    let out = Command::new("python3")
        .arg(&script)
        .arg("digest")
        .arg(&path)
        .output()
        .unwrap();
    assert!(out.status.success());
    let py = String::from_utf8(out.stdout).unwrap();
    assert_eq!(py.trim(), digest_hex(&a));
}

#[test]
fn k2_planted_perturbation_localizes() {
    let pcm = render_fixture(FIXTURE_NAME).unwrap();
    let mut digest_changed = 0u32;
    let mut localized = 0u32;
    for idx in [0usize, 128, 255] {
        let planted = perturb_sample(&pcm, idx).unwrap();
        if digest_hex(&pcm) != digest_hex(&planted) {
            digest_changed += 1;
        }
        if first_divergence(&pcm, &planted).unwrap() == Some(idx) {
            localized += 1;
        }
        let a = tmp_path(&format!("arc-k2-a-{idx}.pcm"));
        let b = tmp_path(&format!("arc-k2-b-{idx}.pcm"));
        fs::write(&a, &pcm).unwrap();
        fs::write(&b, &planted).unwrap();
        let script = crate_dir().join("python/oracle.py");
        let out = Command::new("python3")
            .arg(&script)
            .arg("diverge")
            .arg(&a)
            .arg(&b)
            .output()
            .unwrap();
        assert!(out.status.success());
        let py = String::from_utf8(out.stdout).unwrap();
        assert_eq!(py.trim(), idx.to_string());
    }
    assert_eq!(digest_changed, 3, "K2 digest changes 3/3");
    assert_eq!(localized, 3, "K2 localized 3/3");
}

#[test]
fn k3_seven_bit_battery_matches_oracle() {
    let path = tmp_path("arc-mcm7.bin");
    python_dump("dump-mcm7", &path);
    let oracle = fs::read(&path).unwrap();
    assert_eq!(oracle.len(), 128 * 128 * 2);
    let mut i = 0usize;
    let score = battery7(|_regime, src| {
        let lo = oracle[i];
        let hi = oracle[i + 1];
        i += 2;
        let want = u16::from_le_bytes([lo, hi]) as u32;
        let _ = src;
        Ok(want)
    })
    .unwrap();
    assert_eq!(score.hits, 16384, "K3 hits");
    assert_eq!(score.total, 16384, "K3 denominator");
}

#[test]
fn k4_sixteen_bit_exhaustive_matches_oracle() {
    let path = tmp_path("arc-mcm16.bin");
    python_dump("dump-mcm16", &path);
    let oracle = fs::read(&path).unwrap();
    assert_eq!(oracle.len(), 128 * 65536);
    let mut i = 0usize;
    let score = battery16(|_regime, src| {
        let want = u32::from(oracle[i]);
        i += 1;
        let _ = src;
        Ok(want)
    })
    .unwrap();
    assert_eq!(score.hits, 8_388_608, "K4 hits");
    assert_eq!(score.total, 8_388_608, "K4 denominator");

    let z7 = tmp_path("arc-ze7.bin");
    python_dump("dump-ze7", &z7);
    let z7b = fs::read(&z7).unwrap();
    let mut j = 0usize;
    let s7 = battery_ze7(|src| {
        let want = u16::from_le_bytes([z7b[j], z7b[j + 1]]) as u32;
        j += 2;
        let _ = src;
        Ok(want)
    })
    .unwrap();
    assert_eq!((s7.hits, s7.total), (128, 128));

    let z16 = tmp_path("arc-ze16.bin");
    python_dump("dump-ze16", &z16);
    let z16b = fs::read(&z16).unwrap();
    let mut k = 0usize;
    let s16 = battery_ze16(|src| {
        let want = u32::from(z16b[k]);
        k += 1;
        let _ = src;
        Ok(want)
    })
    .unwrap();
    assert_eq!((s16.hits, s16.total), (65536, 65536));

    let t5 = table5_score().unwrap();
    assert_eq!((t5.hits, t5.total), (9, 9));
}

#[test]
fn k5_naive_translator_disagrees_above_center() {
    let s = naive_score().unwrap();
    assert_eq!(s.below_agree, s.below_total);
    assert_eq!(s.below_total, 65);
    assert!(s.above_differ > 0, "naive must differ above center");
    assert_eq!(s.above_mcm, s.above_total);
    assert_eq!(s.above_total, 63);
    // crate map equals MCM, not naive, on a frozen above-center witness
    assert_eq!(mcm_up(70, 7, 16).unwrap(), 35888);
    assert_ne!(mcm_up(70, 7, 16).unwrap(), 70 << 9);
}

#[test]
fn k6_table9_inconsistency_kept() {
    let (listed, pseudo, same) = table9_127().unwrap();
    assert_eq!(pseudo, 65024);
    assert_eq!(listed, 1_019_392);
    assert!(!same, "table row must not be silently rewritten");
    assert_eq!(ze_up(127, 7, 16).unwrap(), 65024);
}

#[test]
fn k7_pose_band_cells() {
    let cells = velocity_band_cells().unwrap();
    assert_eq!(cells.identity, "ACCEPT");
    assert_eq!(cells.planted, "REFUSE-DELTA");
}

#[test]
fn k8_ternary_parity() {
    let pcm = render_fixture(FIXTURE_NAME).unwrap();
    assert_eq!(pcm.len(), 512);
    let (hits, total) = ternary_parity_hits().unwrap();
    assert_eq!(hits, 256);
    assert_eq!(total, 256);
}

#[test]
fn crate_maps_match_direct_oracle_spot() {
    assert_eq!(mcm_up(0, 7, 16).unwrap(), 0);
    assert_eq!(mcm_down(65535, 16, 7).unwrap(), 127);
    assert_eq!(ze_down_round(65535, 16, 7).unwrap(), 127);
}

fn sha256_hex(data: &[u8]) -> String {
    // Independent of the crate digest path: FIPS 180-4 compact hasher.
    sha256(data).iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(message: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let k: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let bit_len = (message.len() as u64) * 8;
    let mut buf = message.to_vec();
    buf.push(0x80);
    while (buf.len() % 64) != 56 {
        buf.push(0);
    }
    buf.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in buf.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}
