#![allow(dead_code, unused_imports, unused_variables, unexpected_cfgs)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k {
    include!("abi/unit.rs");
}
fn main() {
    let mut state = 103291234u32;
    let mut draw = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let mut count = 0;
    let mut matched = 0;
    let mut out = [0u8; 512];
    let atoms = [
        "",
        ">,\n}",
        ">,\n",
        "}",
        ">,\r\n}",
        ">,\n}>",
        ">",
        ",",
        "\n",
        "time: vec4u,",
        "\0",
        "🕒",
        ">,\n }",
        "λ",
        "//{\n",
        ">,\n}>,\n}",
    ];
    for case in 0..1_000_000 {
        let mut src = String::new();
        for _ in 0..(draw() >> 27) {
            if draw() >> 29 == 0 {
                src.push(char::from_u32((draw() >> 12) % 0x110000).unwrap_or('�'));
            } else {
                src.push_str(atoms[(draw() >> 28) as usize]);
            }
        }
        let mut want = src.clone();
        splice_time(&mut want);
        matched += usize::from(want != src);
        let n = want.len();
        out.fill(0xa5);
        let size = k::rc_splice_time(src.as_bytes(), &mut out[..n.saturating_sub(1)]).unwrap();
        assert!(
            size == n as u64 && out.iter().all(|&x| x == 0xa5),
            "short {case} {src:?}"
        );
        let size = k::rc_splice_time(src.as_bytes(), &mut out[..n]).unwrap();
        assert_eq!(size, n as u64, "{case} {src:?}");
        assert_eq!(&out[..n], want.as_bytes(), "{case} {src:?}");
        count += 1;
    }
    println!("{{\"splice\":{count},\"inserted\":{matched}}}");
}
