// Compile against the production archive after check.sh k-only.
// The times include FFI and K probing. Input preparation is outside them.
#[allow(dead_code)]
mod k {
    include!("abi/assets.rs");
}
use std::time::Instant;

fn main() {
    println!("count\tsounds_ns\tforms_ns\tvisits_ns\tpublication_ns");
    for n in [1024, 4096, 16384, 65536] {
        let mut data = String::new();
        let mut ends = Vec::new();
        let mut visits = Vec::new();
        for i in 0..n {
            let start = data.len() as u32;
            data.push_str(&format!("assets/{i:08}.svg"));
            let end = data.len() as u32;
            ends.push(end);
            visits.extend([1, start, end, i as u32, 0, 0, 0]);
        }
        let mut slots = vec![0; 2 * n + 1];
        let mut dst = [0; 256];
        let mut wav = [0; 4];
        let text = data.as_bytes();
        let now = Instant::now();
        for i in 0..n {
            assert_eq!(
                k::cl_assets_sound_step(
                    1,
                    b"",
                    b"",
                    text,
                    &ends,
                    i as u32,
                    true,
                    b"",
                    b"",
                    0,
                    &mut [0; 15],
                    &mut wav,
                    &mut dst,
                    &mut slots
                )
                .unwrap(),
                6
            );
        }
        let sounds = now.elapsed().as_nanos();
        assert_eq!(
            k::cl_assets_sound_step(
                1,
                b"",
                b"",
                text,
                &ends,
                0,
                true,
                b"",
                b"",
                0,
                &mut [0; 15],
                &mut wav,
                &mut dst,
                &mut slots
            )
            .unwrap(),
            8
        );
        slots.fill(0);
        let now = Instant::now();
        for (i, form) in text.chunks_exact(19).enumerate() {
            let line = ends[i];
            assert_eq!(
                k::cl_icons_declare(
                    &text[..i * 19],
                    &ends[..i],
                    &ends[..i],
                    line,
                    line,
                    form,
                    &mut slots
                )
                .unwrap(),
                u32::MAX - 1
            );
        }
        let forms = now.elapsed().as_nanos();
        assert_eq!(
            k::cl_icons_declare(text, &ends, &ends, 1, 1, &text[..19], &mut slots).unwrap(),
            0
        );
        slots.fill(0);
        let now = Instant::now();
        for i in 0..n {
            assert_eq!(
                k::cl_assets_visit(text, &visits, i as u32, &mut dst, &mut slots).unwrap(),
                0
            );
        }
        let paths = now.elapsed().as_nanos();
        let mut header = [0; 4];
        let mut refused = vec![0; n];
        let mut kept = vec![0; n];
        let flags = vec![1; n];
        let now = Instant::now();
        assert!(
            k::cl_assets_icon_commit(
                text,
                &ends,
                text,
                &ends,
                &flags,
                &mut refused,
                &mut kept,
                &mut header,
                &mut slots,
                &mut vec![0; 16 * n + 2]
            )
            .unwrap()
        );
        let publish = now.elapsed().as_nanos();
        assert_eq!(header, [n as u32, 0, n as u32, 0]);
        println!("{n}\t{sounds}\t{forms}\t{paths}\t{publish}");
    }
}
