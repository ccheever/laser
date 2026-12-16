// Exercise the release host instructions separately from Cargo's test profile.
mod k { include!(env!("BINDINGS")); }

#[inline(never)]
fn host(op: u8, a: f64, b: f64) -> f64 {
    match op {
        15 => a+b, 16 => a-b, 17 => a*b, 18 => a/b, 19 => a%b, _ => unreachable!(),
    }
}

fn main() {
    let cases: &[(u32,&[u8],u64)] = include!(env!("PAIRS"));
    let target = u32::from(cfg!(target_arch = "aarch64"));
    let mut native=0;
    for &(arm,code,expected) in cases {
        let mut dst=[0;9];
        let size=k::web_bindings_constant(arm,code,&[0;24],&[0,code.len() as u32,1],
            &mut [0],&mut [0;16],&mut [0;128],&mut [0;128],&mut [0;128],
            &mut [0;128],&mut [0;128],&mut [0;128],&mut dst).unwrap();
        assert_eq!((size,dst[0]),(9,0));
        let result=u64::from_le_bytes(dst[1..].try_into().unwrap());
        assert_eq!(result,expected,"policy {arm}, {code:?}");
        if arm==target {
            let a=f64::from_le_bytes(code[1..9].try_into().unwrap());
            let b=f64::from_le_bytes(code[10..18].try_into().unwrap());
            let rust=host(code[18],std::hint::black_box(a),std::hint::black_box(b));
            assert_eq!(result,rust.to_bits(),"op {}, {:x}, {:x}",code[18],a.to_bits(),b.to_bits());
            native+=1;
        }
    }
    assert!(native>0 && native*2==cases.len());
    println!("{} {native} {}",std::env::consts::ARCH,cases.len());
}
