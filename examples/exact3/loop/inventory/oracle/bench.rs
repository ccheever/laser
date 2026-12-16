mod inventory;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let paths = ["", "Cargo.toml", "Cargo.lock", "x/Cargo.toml", "p2/Cargo.lock",
        "leaf/src/lib.rs", "é/Cargo.toml", "cargo.lock", "libCargo.toml", "a/Cargo.lock/"];
    let mut seed = 37521u32;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut path = String::new();
        for j in 0..(seed%15) {
            path.push(['a', '.', '/', 'é'][(seed>>(j*2)&3) as usize]);
        }
        let d = path.clone();
        path.push_str(paths[i%paths.len()]);
        assert_eq!(input(&path),inventory::lo_inventory_input(path.as_bytes()).unwrap(),"{path:?}");
        assert_eq!(under(&path,&d),inventory::lo_inventory_under(path.as_bytes(),d.as_bytes()).unwrap(),"{path:?}");
        assert_eq!(validate_path(&path).is_ok(),inventory::lo_inventory_validate(path.as_bytes()).unwrap(),"{path:?}");
    }
    println!("compared={}",1_000_000);
    for pair in 0..6 {
        for k in [pair%2==0,pair%2!=0] {
            let start=Instant::now();
            let mut sum=0;
            for _ in 0..100_000 {
                for p in paths {
                    let p=black_box(p);
                    sum+=if k {inventory::lo_inventory_input(p.as_bytes()).unwrap()} else {input(p)} as usize;
                }
            }
            let ns=start.elapsed().as_nanos();
            assert_eq!(sum,500_000);
            println!("{pair},{},{ns},{sum}",if k {"k"} else {"rust"});
        }
    }
}
