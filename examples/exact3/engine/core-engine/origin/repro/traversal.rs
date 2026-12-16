include!(concat!(env!("TMPDIR"), "/abi/origin.rs"));
fn main() {
    let mut x = 0x9dc73b15_u64;
    let mut draw = |bound: u32| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        (x >> 32) as u32 % bound
    };
    let mut comparisons = 0;
    let mut repeated = 0;
    let mut most = 0;
    for i in 0..20000 {
        let n = draw(18);
        let mut edges = Vec::new();
        let mut rows = Vec::new();
        for pos in 0..n {
            let first = edges.len() as u32;
            let count = draw(7);
            for _ in 0..count {
                let key = pos + 1 + draw(n - pos + 1);
                edges.push(u64::from(key) | ((draw(7) == 0) as u64) << 32);
            }
            rows.push(CeOriginMount {
                key: u64::from(pos),
                first,
                count,
                kind: 2 + draw(4),
                number: draw(300000),
            });
        }
        let roots: Vec<u64> = (0..draw(24)).map(|_| u64::from(draw(n + 3))).collect();
        for image in [true, false] {
            let mut work: Vec<_> = roots.iter().copied().rev().collect();
            let mut want = Vec::new();
            while let Some(key) = work.pop() {
                if let Some(row) = rows.iter().find(|row| row.key == key) {
                    if (image && row.kind == 2) || (!image && (row.kind == 3 || row.kind == 4)) {
                        want.push(row.number);
                    }
                    work.extend(
                        edges[row.first as usize..(row.first + row.count) as usize]
                            .iter()
                            .copied()
                            .rev(),
                    );
                }
            }
            let mut got = vec![0; n as usize];
            if want.len() > got.len() {
                repeated += 1;
                assert_eq!(
                    ce_origin_preorder(&rows, &roots, &edges, image, &mut got).unwrap(),
                    1u64 << 32
                );
            }
            most = most.max(want.len());
            got.resize(want.len(), 0);
            let actual = ce_origin_preorder(&rows, &roots, &edges, image, &mut got).unwrap();
            assert_eq!(actual, want.len() as u64, "case {i} image={image}");
            assert_eq!(got, want, "case {i} image={image}");
            comparisons += 1;
        }
    }
    println!(
        "{comparisons} traversal comparisons, {repeated} outputs longer than mounted rows, max {most}"
    );
}
