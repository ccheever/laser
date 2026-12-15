use exact_tui_stub::{OverlayMode, ReloadPhase};
include!(env!("TUI_ABI"));

fn main() {
    let atoms: &[&[u8]] = &[
        b"",
        b"auto",
        b"off",
        b"errors-only",
        b"idle",
        b"compiling",
        b"staged",
        b"waiting_for_match",
        b"applying",
        b"error",
        b"\t",
        b" ",
        b"\r\n",
        b"\0",
        "\u{85}".as_bytes(),
        "\u{3000}".as_bytes(),
        b"\x80",
        b"\xf0",
        b"\xed\xa0\x80",
        b"\"\\",
        b"\xe2\x80\x88",
        b"\xef\xbb\xbf",
    ];
    let mut dst = vec![0u8; 1024];
    let mut raw = Vec::new();
    let mut seed = 0x684d1001u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed.rotate_left(13) as usize
    };
    let mut invalid = 0;
    let mut refused = 0;
    let mut total = 0;
    for i in 0..1_000_000 {
        raw.clear();
        let k = next() % 6;
        for _ in 0..k {
            raw.extend_from_slice(atoms[next() % atoms.len()]);
        }
        match i % 8 {
            0 => raw.push((i >> 3) as u8),
            1 => {
                let cp = (next() % 0x110000) as u32;
                raw.extend_from_slice(
                    char::from_u32(cp)
                        .unwrap_or('a')
                        .encode_utf8(&mut [0; 4])
                        .as_bytes(),
                );
            }
            2 if !raw.is_empty() => {
                let p = next() % raw.len();
                raw[p] = next() as u8;
            }
            _ => {}
        }
        let phase = ffi::tui_phase(&raw).unwrap();
        let overlay = ffi::tui_overlay(&raw, &mut dst).unwrap();
        if let Ok(s) = std::str::from_utf8(&raw) {
            assert_eq!(phase, ReloadPhase::parse(s) as u32, "{i} {raw:?}");
            match OverlayMode::parse_strict(s) {
                Ok(m) => assert_eq!(overlay, m as u32, "{i} {raw:?}"),
                Err(e) => {
                    refused += 1;
                    assert_eq!(overlay, 3 + e.len() as u32, "{i} {raw:?}");
                    assert_eq!(&dst[..e.len()], e.as_bytes(), "{i} {raw:?}");
                }
            }
        } else {
            invalid += 1;
            assert_eq!((phase, overlay), (u32::MAX, u32::MAX), "{i} {raw:?}");
        }
        total += 1;
    }
    println!("{total} {invalid} {refused} {} {}",surface_generated(),args_generated());
}
