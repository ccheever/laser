#[test]
fn clean_tick() {
    use std::{hint::black_box,time::Instant};
    let mut host=boot();
    dispatch(&mut host, Expose, Ok).unwrap();
    for i in 0..8 {
        for k in [i%2==0,i%2==1] {
            let start=Instant::now();
            let mut n=0;
            for _ in 0..200000 {
                n+=if k {
                    exact_windows::dispatch(black_box(&mut host),black_box(Tick),Ok).unwrap()
                } else {
                    stock::dispatch(black_box(&mut host),black_box(stock::Input::Tick),Ok).unwrap()
                } as u32;
            }
            let ns=start.elapsed().as_nanos();
            assert_eq!(n,200000);
            println!("SAMPLE {i} {} {ns}",if k {"K"} else {"Rust"});
        }
    }
    let status=std::fs::read_to_string("/proc/self/status").unwrap();
    println!("SAMPLE {}",status.lines().find(|l|l.starts_with("VmHWM")).unwrap());
}
