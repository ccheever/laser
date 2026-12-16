include!("bindings/registry.rs");
fn main() {
    let n: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut s = host::Session::new(1).unwrap();
    let mut seed = 738979u64;
    let mut rows = Vec::new();
    let mut reads = 0;
    let mut edits = 0;
    for i in 0..n {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let slot = i % 32;
        let id = u64::MAX - u64::from(i / 32);
        if slot == 0 {
            if i > 0 {
                s.destroy(0).unwrap();
            }
            s.create(0).unwrap();
            rows.clear();
        }
        let flags = (seed >> 32) as u32 & 31;
        let ordered = seed & 16 != 0;
        assert!(s.admit(0, id, slot, flags, ordered).unwrap(), "row {i}");
        rows.push((flags, ordered));
        edits += 1;
        let p = seed as usize % rows.len();
        let field = i % 5;
        assert_eq!(
            s.policy(0, id, p as u32, field).unwrap(),
            1 + ((rows[p].0 >> field) & 1),
            "row {i}"
        );
        let any = rows.iter().any(|(flags, order)| flags & 4 != 0 || *order);
        assert_eq!(
            s.policy(0, id, 0, 5).unwrap(),
            1 + u32::from(any),
            "row {i}"
        );
        let (debug, scan, eager) = (seed & 128 != 0, seed & 256 != 0, seed & 512 != 0);
        let (f, _) = rows[p];
        let mut request = 32 + ((f >> 4) & 1) + ((f >> 1) & 2);
        if debug {
            request += 4 + 8 * u32::from(scan) + 16 * u32::from(eager);
        }
        assert_eq!(
            s.observer(0, id, p as u32, debug, scan, eager).unwrap(),
            request,
            "row {i}"
        );
        reads += 3;
    }
    println!("{{\"edits\":{edits},\"reads\":{reads}}}");
}
