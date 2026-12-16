use exact_kernel_style::gradient::{BackgroundImage,Gradient,StopUnit};
include!("gradient_original.rs");
include!("gradient_adapter.rs");
mod k {include!("abi/gradient.rs");}
fn check(g:&Gradient,generated:bool) {
    let (units,words)=snapshot_stops(g);
    let expected=increasing(g);
    if generated {
        assert_eq!(k::cli_snapshot_increasing(&units,&words).unwrap(),expected,"{units:?} {words:?}");
    } else {
        println!("{}\t{}\t{expected}",units.iter().map(u8::to_string).collect::<String>(),
                 words.iter().map(u32::to_string).collect::<Vec<_>>().join(","));
    }
}
fn main(){
    let mut g=BackgroundImage::check("linear-gradient(red, blue)").unwrap().layers()[0].clone();
    let default=g.stops[0];
    let special=[0,0x80000000,1,0x80000001,0x7f800000,0xff800000,0x7fc00007,0x7f800001,0x3f800000,0xbf800000,0x42c80000,0x7f7fffff];
    if let Some(limit)=std::env::args().nth(1) {
        let n:usize=limit.parse().unwrap();
        let mut seed=4567u32;
        for i in 0..n {
            g.stops.resize(2+i%13,default);
            for (j,s) in g.stops.iter_mut().enumerate() {
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                s.unit=match (seed>>16)%4 {0=>StopUnit::Px,1=>StopUnit::Percent,_=>StopUnit::Auto};
                s.at=f32::from_bits(if i%3==0 {special[(i/3+j)%special.len()]} else {seed});
            }
            check(&g,true);
        }
        println!("{n}");
        return
    }
    for s in include!("gradient_inputs.rs") {
        if let Ok(image)=BackgroundImage::check(s) {
            for g in image.layers() {check(g,false);}
        }
    }
    for raw in special {
        for k in 0..3 {
            g.stops.resize(5,default);
            for (i,s) in g.stops.iter_mut().enumerate() {
                s.unit=if i==0 {StopUnit::Percent} else if i==4 {StopUnit::Px} else {StopUnit::Auto};
                s.at=if i==0 {0.0} else {100.0};
            }
            g.stops[2*k].at=f32::from_bits(raw);
            g.stops[2*k].unit=if k==0 {StopUnit::Percent} else {StopUnit::Px};
            check(&g,false);
        }
    }
}
