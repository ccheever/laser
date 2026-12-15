mod k {
    include!(concat!(env!("TMPDIR"), "/abi/wire.rs"));
    #[link(name="wire", kind="static")]
    unsafe extern "C" {}
}
use exact_sdui_wire::*;
fn random(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}
fn main() {
    formats();
    styles();
    let mut x = 0x1210;
    let mut buf = vec![];
    for _ in 0..=1024 {
        assert_eq!(compute_skeleton_id(&buf), k::sw_skeleton_id(&buf).unwrap());
        buf.push(random(&mut x) as u8);
    }
    println!("1025 skeleton ids");
}

fn formats() {
    let mut x=0x5d01;
    let mut b=[0;64];
    for v in [0.,-0.,f64::NAN,f64::INFINITY,1e30,1e-6,1e21,0.065,2528.272,400000.,f64::MAX,f64::from_bits(1)].into_iter().chain((0..1024).map(|_| f64::from_bits(random(&mut x)))) {
        for t in 0..10 {
            let expected=format_number(v,NumFmt::from_tag(t).unwrap());
            let n=k::sw_print(v.to_bits(),t.into(),&mut b).unwrap();
            assert_eq!(expected.as_bytes(),&b[..n as usize],"{v} fmt {t}");
        }
    }
    println!("10360 numeric formats");
}

fn styles() {
    let mut x=0x5d01;
    for i in 0..8192 {
        let w=random(&mut x) as u32 & [0xffffffff,0xffffff,0x337777,0x111111][i%4];
        let mut b=b"SPT1\x01".to_vec();
        b.extend(w.to_le_bytes());
        if i%7==0 { b.truncate(i%9); }
        let mut entries=[0;65];
        let status=k::sw_style_decode(&b,(b.len() as u64)<<32,&mut entries).unwrap();
        match StylePresetTable::decode(&b) {
            Ok(t)=>{assert_eq!(status,0); assert_eq!(t.entries(),&entries[1..1+entries[0] as usize]);}
            Err(e)=>assert_eq!(status,e as u32+1),
        }
        let v=k::sw_unpack(w).unwrap();
        match StylePreset::unpack(w) {
            Ok(p)=>assert_eq!(&v.to_le_bytes()[..6],&[p.surface,p.tone,p.emphasis,p.padding,p.gap,p.align]),
            Err(_)=>assert_eq!(v,u64::MAX),
        }
    }
    println!("8192 styles and tables");
}
