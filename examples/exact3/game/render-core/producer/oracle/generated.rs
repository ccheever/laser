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
    let floats=float_inputs();
    println!("{{\"phase_and_bias\":{floats},\"splice\":{count},\"inserted\":{matched}}}");
}

// Preserve the raw depth-bias payload even for NaNs. Time converts phase
// to an integer, so compare the complete wire representation.
fn float_inputs() -> usize {
    let mut cases=0;
    let mut state=0x9823acd1u32;
    for i in 0..4096 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits=[0,0x80000000,1,0x80000001,0x7f800000,0xff800000,0x7fc00001,0x7fa00321,
            1f32.to_bits(),0x4b000000,0x4b800000].get(i).copied().unwrap_or(state);
        let phase=f32::from_bits(bits);
        let p=Pipeline::new(Role::Color,"v",&[]).depth_bias(-7,phase);
        let mut descriptor=k::rc_pipeline_new(0,0,0,0).unwrap();
        assert!(k::rc_pipeline_bias(&mut descriptor,-7,bits).unwrap());
        assert_eq!(p.bias,(descriptor.bias_constant,descriptor.bias_slope));
        let tick=[0,1,1<<32,u64::MAX][i%4];
        let mut out=[0u8;16];
        let mut header=k::rc_registration_new(0,0).unwrap();
        assert!(k::rc_registration_set(&mut header,0,true).unwrap());
        let mut uniform=k::rc_uniform_new().unwrap();
        assert_eq!(k::rc_uniform_publish(&mut uniform,header,0).unwrap(),16);
        assert!(k::rc_displayed_tick(uniform,tick,bits,&[],&mut out).unwrap());
        assert_eq!(out,tail(exact_game_core::Tick(tick),phase),"phase bits {bits:x}");
        cases+=1;
    }
    cases
}
