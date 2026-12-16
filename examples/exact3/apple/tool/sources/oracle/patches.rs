#![allow(dead_code, unused_imports)]
mod k {
    include!("abi/fixture_patch.rs");
}
fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed = 0xa1314567u32;
    let mut dst = [0u8; 1024];
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let needle =
            ["x", "aa", "π", "🦀", "\0", "\n", "x\tx", "  view\n    svg"][seed as usize % 8];
        let value = ["", "π", "\n", "🦀", "x", "x\0", "\r\n"][((seed >> 5) % 7) as usize];
        let mut text = format!("{}\n{seed:x}", needle.repeat(((seed >> 9) % 5) as usize));
        if seed & 64 != 0 {
            text.push_str(needle);
        }
        if seed & 128 != 0 {
            text.push_str("aaa");
        }
        let mode = (seed >> 17) % 3;
        let hits = text.matches(needle).count();
        let expected = match mode {
            1 => text.replacen(needle, value, 1),
            2 if hits != 1 => String::new(),
            _ => text.replace(needle, value),
        };
        let mut count = [u32::MAX];
        let written = k::at_sources_fixture_patch(
            text.as_bytes(),
            needle.as_bytes(),
            value.as_bytes(),
            mode,
            &mut count,
            &mut dst,
        )
        .unwrap();
        if count[0] as usize != hits
            || written != expected.len() as i64
            || !dst.starts_with(expected.as_bytes())
        {
            panic!("case={i} seed={seed:x} text={text:?} needle={needle:?} mode={mode} value={value:?} expected={expected:?} got={written}");
        }
    }
    println!("{n}");
}
