include!(env!("ROUTE_BINDINGS"));

fn main() {
    let mut wrong = 0;
    for line in include_str!("route_regressions.tsv").lines() {
        let (input, want) = line.split_once('\t').unwrap();
        let mut dst = vec![0; 16384];
        let mut work = vec![0; 16384];
        let n = route_run(input.as_bytes(), &mut dst, &mut work).unwrap();
        let got = std::str::from_utf8(&dst[..n as usize]).unwrap();
        if got != want {
            eprintln!("{input} expected {want}, got {got}");
            wrong += 1;
        }
    }
    assert_eq!(wrong, 0);
}
