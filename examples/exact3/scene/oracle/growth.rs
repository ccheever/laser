include!(concat!(env!("SCENE_DIR"),"/oracle/adapter/capacity.rs"));
fn main() {
    profiles();
    for n in [1, (1<<30)-1,1<<30, (1<<31)-1,1<<31, u32::MAX as usize-1] {
        assert_eq!(scene_growth(n) as u64,(2*n as u64).min(u32::MAX as u64));
    }
}

mod stock {
    include!(concat!(env!("TMPDIR"),"/stock-facts.rs"));
}
mod port {
    include!(concat!(env!("TMPDIR"),"/port-facts.rs"));
}
mod scene_k {
    include!(concat!(env!("TMPDIR"),"/abi/scene.rs"));
}

fn profiles() {
    use std::{cell::Cell,panic::{catch_unwind,AssertUnwindSafe}};
    std::panic::set_hook(Box::new(|_|{}));
    for n in [0,1,usize::MAX-1,usize::MAX] {
        let a=Cell::new([2,3,n]);
        let b=a.clone();
        let stock=catch_unwind(AssertUnwindSafe(||stock::Facts{work:Some(&a)}.count_input()));
        let port=catch_unwind(AssertUnwindSafe(||port::Facts{work:Some(&b)}.count_input()));
        drop(std::panic::take_hook());
        assert_eq!((a.get(),stock.is_err()),(b.get(),port.is_err()));
        if n==usize::MAX {
            assert_eq!(port.is_err(),std::env::args().nth(1).unwrap()=="on");
        }
        std::panic::set_hook(Box::new(|_|{}));
    }
    drop(std::panic::take_hook());
    // The only min/max call in the scene wire codecs is blur.max(+0).
    // For zeros the second operand wins on this x86 backend, and the
    // positive zero wins either order on arm64. Check the actual operand.
    for a in [0f32,-0.] { for b in [0f32,-0.] {
        let (a,b)=(std::hint::black_box(a),std::hint::black_box(b));
        let (lo,hi)=(a.min(b).to_bits(),a.max(b).to_bits());
        println!("zero pair {a} {b} min={lo:x} max={hi:x}");
        if b.to_bits()==0 {
            let mut input=[0u8;28];
            input[12..16].copy_from_slice(&a.to_le_bytes());
            let mut dst=[0u8;64];
            let n=scene_k::ffi::scene_encode_shadow(&input,&mut dst).unwrap();
            let start=n as usize-16;
            assert_eq!(&dst[start..start+4],&hi.to_le_bytes());
        }
    }}
    println!("growth, zero ties and counter profile {} matched",std::env::args().nth(1).unwrap());
}
