include!(env!("BINDINGS"));
use std::{hint::black_box, time::Instant};

fn measure(f: impl Fn(&str) -> bool) -> (u128, usize) {
    let keys = ["route_group", "user_email", "auth_token", "xPHONE", "id", "zip", "secret"];
    let t = Instant::now();
    let mut hits = 0;
    for _ in 0..20000 {
        for key in keys {
            hits += usize::from(f(black_box(key)));
        }
    }
    (t.elapsed().as_nanos(), hits)
}

fn main() {
    let rust = || measure(|s| exact_delivery::validate_telemetry_tag_key(s).is_ok());
    let k = || measure(|s| del_tag(s.as_bytes()).unwrap());
    assert_eq!(rust().1, k().1);
    println!("pair,rust_ns,k_ns,control_rust_ns,accepted");
    for i in 0..9 {
        let (a,b) = if i%2 == 0 { (rust(), k()) } else { let b = k(); (rust(), b) };
        let c = rust();
        assert_eq!((a.1,c.1), (b.1,b.1));
        println!("{i},{},{},{},{}",a.0,b.0,c.0,b.1);
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    println!("{}",status.lines().find(|line|line.starts_with("VmHWM")).unwrap());
}
