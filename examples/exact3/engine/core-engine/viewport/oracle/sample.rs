use exact_core::{CoreFault,layout_seam::{LayoutRefusalKey,Constraints},style_ir::BodyFont};
use exact_engine_api::Viewport;
use std::hint::black_box;

mod original {
    use super::*;
    pub type LayoutRetirement=Box<dyn FnMut()->bool>;
    include!("sample_body.rs");
}
include!("abi/viewport.rs");

fn reference([w,h,f]:[u32;3]) -> [u32;4] {
    let v=Viewport{width:f32::from_bits(w),height:f32::from_bits(h),font:f32::from_bits(f)};
    let mut row=[99;4];
    row[0]=match original::sample(v) {
        Ok(Some((space,body)))=>{
            row[1]=space.width as u32;
            row[2]=space.height as u32;
            row[3]=body.points().to_bits();
            0
        }
        Ok(None)=>1,
        Err(LayoutRefusalKey::FontRange)=>2,
        _=>panic!()
    };
    row
}
fn replay([w,h,f]:[u32;3])->[u32;4] {
    let mut row=[99;4];
    row[0]=ce_sample(w,h,f,&mut row[1..]).unwrap();
    row
}
include!("strings.rs");
include!("observations.rs");
// Exercise each side of binary32 halfway points, including values
// for which conversion via binary64 would change the result.
fn gaps() {
    let mut count=0;
    let mut seed=0x5ca1e0fdu32;
    for shift in 1..=39 {
        for _ in 0..6000 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let low=((seed&0x7fffff)|0x800000).min(0xfffffd) as i64;
            let height=(((low+2)<<shift) as f32)/64.;
            let halfway=(low<<shift)+(1i64<<(shift-1));
            for gap in [halfway-1,halfway,halfway+1,halfway-2048,halfway+2048] {
                let r=(height-gap as f32/64.).max(0.);
                let k=ce_scroll_terms(1,height.to_bits(),0,false,0,gap).unwrap();
                assert_eq!(r.to_bits(),k,"gap={gap} height={height}");
                count+=1;
            }
        }
    }
    println!("{count}");
}
fn insets() {
    fn units(points:f32, rounded:f64)->u32 {
        if points<0. || !(0. ..=f64::from(i32::MAX)).contains(&rounded) {u32::MAX}
        else {rounded as u32}
    }
    let edges=[0,0x80000000,1,0x80000001,0x3bffffff,0x3c000000,0x3c000001,
        0x4bffffff,0x4c000000,0x7f800000,0xff800000,0x7f800001,0x7fc00000];
    let mut seed=0x65b02f75u32;
    let mut diff=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits=edges.get(i).copied().unwrap_or(seed);
        let points=f32::from_bits(bits);
        let value=f64::from(points)*64.;
        let expected=units(points,libm::round(value));
        assert_eq!(ce_viewport_inset(bits).unwrap(),expected,"points={bits:x}");
        diff+=usize::from(units(points,value.round())!=expected);
    }
    println!("1000000 {diff}");
}
fn main(){
    if std::env::args().nth(1).as_deref()==Some("insets"){return insets()}
    if std::env::args().nth(1).as_deref()==Some("observations"){return observations()}
    if std::env::args().nth(1).as_deref()==Some("gaps"){return gaps()}
    if std::env::args().nth(1).as_deref()==Some("strings"){return strings()}
    let mut inputs=Vec::new();
    for x in [-1.0f32,-0.,0.,f32::from_bits(1),0.0078125f32.next_down(),0.0078125,
        1.,17.,23.,25.5,27.99,28.,53.,3355443.,3355443.25,33554430.,33554432.,
        f32::NAN,f32::INFINITY,f32::NEG_INFINITY] {
        for i in 0..3 {
            let mut v=[390.0,844.,16.];
            v[i]=x;
            inputs.push(v.map(f32::to_bits));
        }
    }
    inputs.push([0,0,u32::MAX]);
    let mut seed=0x5ca1e0fdu32;
    for _ in 0..64 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        inputs.push([seed,844f32.to_bits(),17f32.to_bits()]);
        inputs.push([390f32.to_bits(),844f32.to_bits(),seed]);
    }
    for &v in &inputs {
        let r=reference(v);
        assert_eq!(r,replay(v),"{v:?}");
        if std::env::args().len()==1 {println!("{v:?}\t{r:?}");}
    }
    if std::env::args().len()>1 {
        for i in 0..9 {
            let mut times=[0;2];
            let mut sums=[0u64;2];
            for index in [i%2,1-i%2] {
                let f=black_box([reference,replay][index]);
                let start=std::time::Instant::now();
                for _ in 0..1000 {
                    for &v in &inputs {
                        sums[index]+=black_box(f(black_box(v))).into_iter().map(u64::from).sum::<u64>();
                    }
                }
                times[index]=start.elapsed().as_nanos();
            }
            assert_eq!(sums[0],sums[1]);
            println!("{} {} {} {}",inputs.len()*1000,times[0],times[1],sums[0]);
        }
    }
}
