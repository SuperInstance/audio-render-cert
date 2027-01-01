//! CLI for the CPU-reference render certificate.

use audio_render_cert::{
    battery16, battery7, battery_ze16, battery_ze7, digest_hex, first_divergence, naive_score,
    perturb_sample, render_fixture, table5_score, table9_127, ternary_parity_hits,
    velocity_band_cells, FIXTURE_NAME,
};

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("render") => cmd_render(),
        Some("battery") => cmd_battery(),
        Some("certify") => cmd_certify(),
        _ => {
            eprintln!("usage: audio-render-cert render|battery|certify");
            std::process::exit(2);
        }
    }
}

fn cmd_render() {
    let pcm = render_fixture(FIXTURE_NAME).expect("render");
    println!("fixture {FIXTURE_NAME}");
    println!("bytes {}", pcm.len());
    println!("digest {}", digest_hex(&pcm));
}

fn cmd_battery() {
    let b7 = battery7(|_, src| audio_render_cert::mcm_up(src, 7, 16)).expect("b7");
    let b16 = battery16(|_, src| audio_render_cert::mcm_down(src, 16, 7)).expect("b16");
    let z7 = battery_ze7(|src| audio_render_cert::ze_up(src, 7, 16)).expect("z7");
    let z16 = battery_ze16(|src| audio_render_cert::ze_down_round(src, 16, 7)).expect("z16");
    let t5 = table5_score().expect("t5");
    let naive = naive_score().expect("naive");
    let (listed, pseudo, same) = table9_127().expect("t9");
    println!("mcm7 {}/{}", b7.hits, b7.total);
    println!("mcm16 {}/{}", b16.hits, b16.total);
    println!("ze7 {}/{}", z7.hits, z7.total);
    println!("ze16 {}/{}", z16.hits, z16.total);
    println!("table5 {}/{}", t5.hits, t5.total);
    println!(
        "naive below {}/{} above-differ {}/{} above-mcm {}/{}",
        naive.below_agree,
        naive.below_total,
        naive.above_differ,
        naive.above_total,
        naive.above_mcm,
        naive.above_total
    );
    println!("table9-127 listed {listed} pseudo {pseudo} identical {same}");
}

fn cmd_certify() {
    let a = render_fixture(FIXTURE_NAME).expect("a");
    let b = render_fixture(FIXTURE_NAME).expect("b");
    println!("two-run identical {}", a == b);
    println!("digest-a {}", digest_hex(&a));
    println!("digest-b {}", digest_hex(&b));
    for idx in [0usize, 128, 255] {
        let p = perturb_sample(&a, idx).expect("perturb");
        let loc = first_divergence(&a, &p).expect("loc");
        println!(
            "perturb {idx} digest-changed {} localized {:?}",
            digest_hex(&a) != digest_hex(&p),
            loc
        );
    }
    let (hits, total) = ternary_parity_hits().expect("parity");
    println!("ternary-parity {hits}/{total}");
    let bands = velocity_band_cells().expect("bands");
    println!("band-identity {}", bands.identity);
    println!("band-planted {}", bands.planted);
}
