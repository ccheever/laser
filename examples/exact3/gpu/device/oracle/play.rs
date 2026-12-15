include!(concat!(env!("S"), "/abi/device.rs"));
fn main() {
    let v = std::fs::read(concat!(env!("S"), "/vectors")).unwrap();
    let mut w = vec![0; 2_000_000];
    let mut buf = vec![0; 512_000];
    let mut p = 0;
    let mut count = 0;
    let mut bad = 0;
    while p < v.len() {
        let u = |j| u32::from_le_bytes(v[p + j..p + j + 4].try_into().unwrap()) as usize;
        let end = p + 12 + u(4) + u(8);
        let x = ffi::gd_replay(&mut w, &mut buf, &v[p..end]);
        if x != Ok(0) {
            bad += 1;
            eprintln!(
                "vector {count} offset {p} kind {} result {x:?} state {:?} want {:?} got {:?}",
                u(0),
                &w[..46],
                String::from_utf8_lossy(&v[p + 12 + u(4)..end]),
                String::from_utf8_lossy(&buf[..125])
            );
            if bad >= 12 {
                break;
            }
        }
        count += 1;
        p = end;
    }
    println!("{count} vectors, {bad} mismatches");
    assert_eq!(bad, 0);
}
