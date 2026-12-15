include!(concat!(env!("S"), "/abi/model.rs"));
fn main() {
    let mut n = 0;
    for name in ["mutation", "restored", "waited", "cancelled"] {
        let s = std::fs::read(format!("{}/golden/{name}.schedule", env!("R"))).unwrap();
        for mode in [0, 7, 8, 9] {
            let mut words = vec![0; 16384];
            let mut out = vec![0; 16384];
            let ok = model_run(&mut words, &s, &mut out, mode, 100, 0).unwrap();
            assert_eq!(ok >> 32, 0);
            let limit = words[0] as usize;
            let mut dest = vec![127; ok as usize];
            for size in 0..limit {
                let r = model_run(&mut words[..size], &s, &mut dest, mode, 100, 0);
                assert_eq!(r, Ok(1 << 32), "{name} mode {mode} loan {size}/{limit}");
                assert!(dest.iter().all(|&x| x == 127));
                n += 1;
            }
            let retry = model_run(&mut words[..limit], &s, &mut dest, mode, 100, 0).unwrap();
            assert_eq!(retry, ok);
            assert_eq!(&dest, &out[..ok as usize]);
        }
    }
    println!("{n} refusals and 16 exact-capacity retries matched");
}
