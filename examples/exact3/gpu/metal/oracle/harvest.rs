// Sibling of the unchanged private modules in the disposable oracle crate.
use super::*;
use std::io::Write;

pub(super) fn vector_file(name: &str) -> std::fs::File {
    std::fs::File::create(std::path::PathBuf::from(std::env::var_os("GM_WORK").unwrap()).join(name))
        .unwrap()
}

pub(super) fn rng(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn ticks() {
    let mut file = vector_file("ticks.tsv");
    let mut differences = 0;
    let mut cases = vec![
        // Copied from tests::timestamp_tick_conversion_rejects_error_value_and_degenerate_calibration.
        (MTLCounterErrorValue, 100, (0, 0), (1000, 1000)),
        (10, MTLCounterErrorValue, (0, 0), (1000, 1000)),
        (10, 20, (100, 50), (100, 60)),
        (10, 20, (100, 50), (200, 50)),
        (100, 200, (1000, 500), (2000, 750)),
        (200, 100, (1000, 500), (2000, 750)),
        (1, 1, (0, 0), (1, 1)),
        (1, 1, (0, 1), (1, 1)),
        (u64::MAX - 3, u64::MAX - 1, (0, 0), (1, 1)),
        (1, u64::MAX, (0, 0), (1, 2)),
        (0, 1, (0, 0), (1, 2)),
        (0, 3, (0, 0), (3, 2)),
        (0, 1, (1, 0), (0, 1)),
        (0, 1, (0, 1), (1, 0)),
        (0, 1 << 63, (1, 1), (2, 2)),
        (0, 1 << 63, (0, 0), (2, 1)),
        (0, u64::MAX - 1, (0, 0), (1, 1)),
        (0, u64::MAX - 2047, (0, 0), (1, 1)),
        (0, 1, (0, 0), (u64::MAX, 1)),
        (u64::MAX - 1, u64::MAX - 2, (0, 0), (1, 1)),
    ];
    let mut seed = 0x94434c00badf00d;
    for _ in 0..128 {
        let [a, b, c, d, e, f] = std::array::from_fn(|_| rng(&mut seed));
        cases.push((
            a.min(b),
            a.max(b),
            (c.min(e), d.min(f)),
            (c.max(e), d.max(f)),
        ));
        cases.push((a, b, (c, d), (e, f)));
    }
    for (a, b, (c, d), (e, f)) in cases {
        let platform = timestamps::convert_ticks(a, b, (c, d), (e, f));
        let answer = if a == MTLCounterErrorValue || b == MTLCounterErrorValue || e <= c || f <= d {
            None
        } else {
            let scale = (e - c) as f64 / (f - d) as f64;
            let ns = libm::round(b.saturating_sub(a) as f64 * scale);
            (ns < 18446744073709551616.0).then_some(ns as u64)
        };
        differences += usize::from(platform != answer);
        writeln!(
            file,
            "{a} {b} {c} {d} {e} {f} {}",
            answer.unwrap_or(u64::MAX)
        )
        .unwrap();
    }
    println!("platform round differences {differences}");
}
