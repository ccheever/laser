use std::{hint::black_box, time::Instant};

#[cfg(k)]
include!(concat!(env!("TMPDIR"), "/timed/bench.rs"));

#[cfg(k)]
fn sweep(seed: u64) -> u64 {
    ffi::tt_sweep(seed).unwrap()
}

#[cfg(not(k))]
fn sweep(mut h: u64) -> u64 {
    use exact_text_tables::*;
    for c in (0..0x110000).filter_map(char::from_u32) {
        let mut mix = |x: u32| h = (h ^ u64::from(x)).wrapping_mul(1099511628211);
        mix(line_break_class(c) as u32);
        mix(east_asian_width(c) as u32);
        mix(bidi_class(c) as u32);
        mix(bidi_bracket(c).map_or(0, |(g, t)| ((g as u32) << 2) | t as u32));
        mix(bidi_mirroring_glyph(c).map_or(0, |g| g as u32));
        mix(grapheme_break_class(c) as u32);
        mix(indic_conjunct_break(c) as u32);
        mix(is_extended_pictographic(c) as u32);
        mix(is_unassigned_cn(c) as u32);
        mix(is_pi_or_pf(c) as u32);
        mix(is_mn_or_mc(c) as u32);
        mix(script(c) as u32);
        let tags = script_extensions(c);
        mix(tags.len() as u32);
        for &tag in tags {
            mix(tag as u32);
        }
    }
    h
}

fn main() {
    let seed = 0xcbf29ce484222325;
    let warm = black_box(sweep(black_box(seed)));
    let start = Instant::now();
    let digest = black_box(sweep(black_box(seed)));
    let ns = start.elapsed().as_nanos();
    assert_eq!(warm, digest);
    println!("{digest:016x} {ns}");
}
