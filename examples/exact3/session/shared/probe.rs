#[path = "consumer.rs"]
mod k;
fn main() {
    let mut rows = [k::SesSourcePath::default(); 4];
    assert_eq!(
        k::ses_probe_index_contract(&mut rows, 2),
        Err(k::LaserError::ContractViolation)
    );
    assert!(k::ses_probe_paths(&mut rows).unwrap());
    assert_eq!(
        rows.map(|r| (r.start, r.size)),
        [(0, 1), (1, 4), (5, 1), (6, 0)]
    );
    assert!(k::ses_probe_rank(&rows).unwrap());
    use std::path::Path;
    let corpus = (0..364)
        .map(|mut n| {
            let mut path = String::new();
            while n > 0 {
                n -= 1;
                path.push(['a', '/', '.'][n % 3]);
                n /= 3;
            }
            path
        })
        .collect::<Vec<_>>();
    for a in &corpus {
        for b in &corpus {
            assert_eq!(
                k::ses_probe_equal(a.as_bytes(), b.as_bytes()).unwrap(),
                Path::new(a) == Path::new(b),
                "{a:?} {b:?}"
            );
        }
    }
}
