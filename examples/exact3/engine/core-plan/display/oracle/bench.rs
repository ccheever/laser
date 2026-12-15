mod k { include!(concat!(env!("DISPLAY_ABI"),"/display.rs")); }

fn scan(f: impl Fn(u32)->bool) -> (u128, u32) {
    let now=std::time::Instant::now();
    let mut count=0;
    for id in 0..65536 {
        count+=u32::from(f(std::hint::black_box(id)));
    }
    (now.elapsed().as_nanos(), count)
}

fn main() {
    let rust=|| scan(exact_core_plan::tier2_carried_style);
    let laser=|| scan(|id| k::cp_tier2_carried_style(id).unwrap());
    println!("carried_65536 rust_ns k_ns count");
    for i in 0..12 {
        let (r,l)=if i%2==0 { (rust(),laser()) } else { let l=laser(); (rust(),l) };
        assert_eq!(r.1,l.1);
        if i!=0 { println!("{i} {} {} {}",r.0,l.0,l.1); }
    }
    let status=std::fs::read_to_string("/proc/self/status").unwrap();
    println!("{}",status.lines().find(|line|line.starts_with("VmHWM")).unwrap());
}
