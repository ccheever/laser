//! Differential oracle. This example links the stock library in a scratch workspace.
use exact_android::fields::*;

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn traits([cap, kb, key, content]: [u32; 4], flags: u32, word: u32, color: u32) {
    let v = pack_traits(
        cap,
        kb,
        key,
        content,
        flags & 1 != 0,
        flags & 2 != 0,
        flags & 4 != 0,
        flags & 8 != 0,
    );
    let h = unpack_traits(word, color);
    let fields = [
        cap,
        kb,
        key,
        content,
        flags,
        v,
        word,
        color,
        h.capitalization,
        h.keyboard,
        h.returnkey,
        h.content,
        h.correction_off as u32,
        h.spelling_off as u32,
        h.secure as u32,
        h.placeholder_coloured as u32,
        h.placeholder_color,
    ];
    println!("T {}", fields.map(|v| v.to_string()).join(" "));
}

fn main() {
    utf_cases();
    // fields.rs::packed_traits_round_trip_and_preserve_transparent_colour
    let word = pack_traits(3, 7, 5, 38, true, true, true, true);
    traits([3, 7, 5, 38], 15, word, 0);
    let mut seed = 1246;
    for i in 0..32 {
        traits([1 << i; 4], i & 15, 1 << i, u32::MAX);
    }
    for i in [0, 7, 8, 63, 64, u32::MAX] {
        traits([i; 4], i & 15, i, 0);
    }
    for _ in 0..48 {
        traits(
            [(); 4].map(|_| next(&mut seed)),
            next(&mut seed) & 15,
            next(&mut seed),
            next(&mut seed),
        );
    }
}

fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|b| format!("{b:02x}")).collect()
}

fn utf(units: &[u16]) {
    let bytes: Vec<_> = units.iter().flat_map(|u| u.to_le_bytes()).collect();
    let value = decode_utf16_strict(units);
    let result = value
        .as_ref()
        .map(|s| hex(s.as_bytes()))
        .unwrap_or("!".into());
    println!("U {} {result}", hex(&bytes));
}

fn utf_cases() {
    // All samples in the decoder and JNI guard tests.
    for s in [
        "hi\0🚀end",
        "Hello 🚀 world",
        "Math 𝕳 and CJK 𠀀",
        "with\0nul\0bytes",
        "",
    ] {
        utf(&s.encode_utf16().collect::<Vec<_>>());
    }
    for u in [
        0, 1, 0x7f, 0x80, 0x7ff, 0x800, 0xd7ff, 0xd800, 0xdbff, 0xdc00, 0xdfff, 0xe000, 0xfeff,
        0xffff,
    ] {
        utf(&[u]);
        utf(&[0x41, u, 0xdc00, 0x42]);
        utf(&[0xd800, u]);
        utf(&[0xdbff, u]);
    }
    let mut seed = 0xa1246;
    for n in 1..=24 {
        let v: Vec<_> = (0..n).map(|_| (next(&mut seed) >> 16) as u16).collect();
        utf(&v);
    }
}
