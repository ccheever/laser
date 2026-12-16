#![allow(dead_code)]
mod k { include!("abi/unit.rs"); }
fn main() {
    let mut p=[0;54];
    let b=k::RcBox3::default();
    assert!(!k::rc_planes(&[0;15],&mut p).unwrap());
    assert!(!k::rc_planes(&[0;16],&mut p[..53]).unwrap());
    assert!(!k::rc_outside(&p[..53],&b).unwrap());
    assert!(k::rc_planes(&[0;16],&mut p).unwrap());
    // Constant term only. Hold one comparison at equality, then the other.
    let max=f64::from(f32::MAX);
    p[4]=(-max).to_bits();
    p[8]=max.to_bits();
    assert!(!k::rc_outside(&p,&b).unwrap());
    p[8]=max.to_bits()-1;
    assert!(k::rc_outside(&p,&b).unwrap());
    let mag=1.0f64;
    let margin=8.*(mag*f64::from(f32::EPSILON)+f64::from(f32::MIN_POSITIVE));
    p[8]=mag.to_bits();
    p[4]=(-margin).to_bits();
    assert!(!k::rc_outside(&p,&b).unwrap());
    p[4]+=1;
    assert!(k::rc_outside(&p,&b).unwrap());
}
