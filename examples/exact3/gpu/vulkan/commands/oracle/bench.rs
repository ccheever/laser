use ash::vk;
use std::hint::black_box;
use std::time::Instant;
include!("viewport.rs");
mod k { include!("abi/unit.rs"); }

fn measure(arm: &str) -> (u128, u64) {
    let now = Instant::now();
    let mut check = 0;
    for i in 0..500_000 {
        let mut q = black_box([0.5, (i % 1024) as f32, 3., 2.25, 0., 1.].map(|v| v.to_bits() as u64));
        if arm == "rust" {
            let [x,y,w,h,a,b] = q.map(|v| f32::from_bits(v as u32));
            let v = viewport(x,y,w,h,a,b);
            q = [v.x,v.y,v.width,v.height,v.min_depth,v.max_depth].map(|v| v.to_bits() as u64);
        } else if arm == "k" {
            assert_eq!(k::gv_commands_viewport(&mut q).unwrap(), 0);
        }
        check += black_box(q)[1];
    }
    (now.elapsed().as_nanos(), check)
}
fn main() {
    if let Some(arm) = std::env::args().nth(1) {
        black_box(measure(&arm));
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        println!("{arm} {}", status.lines().find(|s|s.starts_with("VmHWM")).unwrap());
        return;
    }
    println!("viewport 500000 calls, nanoseconds, rust k control");
    for i in 0..11 {
        let (r,k) = if i%2==0 { (measure("rust"), measure("k")) }
                    else { let k = measure("k"); (measure("rust"),k) };
        assert_eq!(r.1,k.1);
        if i!=0 { println!("{} {} {}", r.0,k.0,measure("idle").0); }
    }
}
