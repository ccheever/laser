use std::hint::black_box;
use std::time::Instant;
mod expr_k { include!("adapter/lib.rs"); }
mod plan { pub struct Plan { pub resources: Vec<u8> } }
mod expr {
    pub enum Helper { Parsed }
    impl Helper {
        pub fn needed(&self, _: &crate::plan::Plan) -> bool { true }
    }
}
mod active { pub mod events { include!(env!("EVENT")); } }
#[path = "number_rows.rs"]
mod original;
fn main() {
    let s=include_str!("resource.js");
    let plan=plan::Plan{ resources:vec![0] };
    let call=|port:bool| {
        let input=black_box(s).to_owned();
        if port { expr_k::wire(3,&input) } else { original::wire(&plan,input,false) }.unwrap()
    };
    assert_eq!(call(true),call(false));
    let timed=|port| {
        let start=Instant::now();
        for _ in 0..500 { black_box(call(port)); }
        start.elapsed().as_nanos()
    };
    for i in 0..7 {
        let first=i%2==1;
        let a=timed(first);
        let b=timed(!first);
        println!("{} {} {}",if first {b} else {a},if first {a} else {b},timed(false));
    }
}
