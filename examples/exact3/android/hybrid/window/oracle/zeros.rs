// Use the target's optimized Rust intrinsics, even for a debug Cargo check.
use std::hint::black_box;
mod k { include!(concat!(env!("AH_ABI"), "/hybrid.rs")); }
fn maximum(a: f32,b: f32) -> u32 {
    let mut y=[0;9];
    let mut x=[0;10];
    x[0]=1f32.to_bits();
    x[1]=x[0];
    x[5]=a.to_bits();
    x[7]=b.to_bits();
    x[9]=(cfg!(target_arch="aarch64") as u32)<<1;
    assert_eq!(k::ah_window_resize_window(&x,&mut y).unwrap(),1);
    y[7]
}
fn main() {
    for a in [0.0f32,-0.] {
        for b in [0.0f32,-0.] {
            let (a,b)=(black_box(a),black_box(b));
            let (lo,hi)=(a.min(b).to_bits(),a.max(b).to_bits());
            assert_eq!(maximum(a,b),hi);
            assert_eq!(maximum(-a,-b)^0x80000000,lo);
            println!("{:08x} {:08x} {lo:08x} {hi:08x}",a.to_bits(),b.to_bits());
        }
    }
}
