// This follows the allocator and adapter declarations in bench.rs.
// Measure a single publication against a fresh, identical prior map.
fn main() {
    use adapter::files::{flat, unflat, Files};
    use std::hint::black_box;
    let prior: Files = (0..16)
        .map(|n| (format!("file-{n:02}"), vec![n; 128]))
        .collect();
    let wire = flat(&prior);
    let body = [0xf8; 256];
    let key = "file-07";
    let shipping = || {
        let mut rows = prior.clone();
        rows.insert(key.into(), body.to_vec());
        rows
    };
    let integrated = || {
        let mut rows = prior.clone();
        adapter::publication::publish(&mut rows, 0, key, &body);
        rows
    };
    let equivalent = || {
        let mut rows = unflat(&wire);
        rows.insert(key.into(), body.to_vec());
        flat(&rows)
    };
    let packed = || {
        let mut data = vec![0; wire.len() + key.len() + body.len() + 32];
        let n =
            adapter::k::web_modules_publish(&wire, 0, key.as_bytes(), &body, &mut data).unwrap();
        data.truncate(n.try_into().unwrap());
        data
    };
    assert_eq!(shipping(), integrated());
    assert_eq!(equivalent(), packed());
    assert_eq!(flat(&shipping()), packed());
    fn time<T>(f: &dyn Fn() -> T) -> (u128, usize) {
        let now = std::time::Instant::now();
        BYTES.store(0, Relaxed);
        for _ in 0..2000 {
            black_box(black_box(f)());
        }
        (now.elapsed().as_nanos(), BYTES.load(Relaxed))
    }
    fn pairs<T>(label: &str, rust: &dyn Fn() -> T, k: &dyn Fn() -> T) {
        for i in 0..7 {
            let (r, v) = if i % 2 == 0 {
                (time(rust), time(k))
            } else {
                let v = time(k);
                (time(rust), v)
            };
            let c = time(rust);
            println!(
                "{label},{i},{},{},{},{},{},{}",
                r.0, r.1, v.0, v.1, c.0, c.1
            );
        }
    }
    println!("workload,pair,rust_ns,rust_bytes,k_ns,k_bytes,rust_control_ns,rust_control_bytes");
    pairs("packed", &equivalent, &packed);
    pairs("integrated", &shipping, &integrated);
}
