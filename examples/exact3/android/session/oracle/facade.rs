// The executable links the reference crate. Include its private modules
// verbatim here to reach the same constructors used by its unit tests.
use exact_android_session::App;
#[path="../src/boot.rs"]
mod boot;
#[path="../src/handles.rs"]
mod handles;
mod signed {
    use jni::sys::jlong;
    include!("signed.inc");
}

fn facade_vectors() {
    use exact_engine_api::Platform;
    for (text,size,width) in [
        ("",12.,0.),("a",10.,3.),("aé日",10.,8.),("🦊",16.,8.),
        ("a\n\0",0.,100.),("a",3.,f32::INFINITY),("a",2.,0.),
        ("glyphs",0.5,1.),("tab\t",10.,f32::MIN_POSITIVE)
    ] {
        let m=boot::Measured.measure(text,size,width);
        println!("measure\t{}\t{}\t{}\t{}\t{}\t{}",hex(text.as_bytes()),size.to_bits(),
                 width.to_bits(),m.width.to_bits(),m.height.to_bits(),m.baseline.to_bits());
    }
    for n in [i64::MIN,-1,0,1,2,i64::MAX] {
        println!("signed\t{n}\t{}\t{}",signed::parse_nonneg_u64(n,"id").is_ok(),
                 signed::parse_positive_u64(n,"clock").is_ok());
    }
    use handles::{Kind,Shell};
    let s=Shell::new(Kind::App,7);
    let raw=std::ptr::from_ref(&*s) as i64;
    // SAFETY: the allocation remains live through all these lookups.
    for (address,want) in [(0,Kind::App),(raw,Kind::App),(raw,Kind::Session)] {
        let accept=unsafe{Shell::<i32>::at(address,want)}.is_ok();
        println!("kind\t{}\t{}\t{}\t{accept}",address!=0,Kind::App as u32,want as u32);
    }
    let guard=s.open().unwrap();
    println!("borrow\tfalse\ttrue\tfalse\t{}",s.open().is_ok());
    println!("borrow\tfalse\ttrue\ttrue\t{}",s.close().is_ok());
    drop(guard);
    println!("borrow\ttrue\ttrue\tfalse\t{}",s.open().is_ok());
    println!("borrow\ttrue\ttrue\ttrue\t{}",s.close().is_ok());
    println!("borrow\ttrue\tfalse\tfalse\t{}",s.open().is_ok());
    println!("borrow\ttrue\tfalse\ttrue\t{}",s.close().is_ok());
}
