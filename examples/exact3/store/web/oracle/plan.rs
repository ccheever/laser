use super::*;
use web::parts::{Families, Keys, Limits, Part, Plan, Step};

struct Log(Vec<u8>);
impl Keys for Log {
    fn count(&self) -> usize {
        self.0.len()
    }
    fn key(&self, at: usize) -> &[u8] {
        &self.0[at..=at]
    }
}

fn run(i: usize, log: Vec<u8>, starts: Vec<u8>, inputs: Vec<Vec<(u8, u8)>>, fixed: Vec<u8>) {
    let family = Families::new(starts.iter().map(|n| vec![*n]).collect());
    let keys = Log(log);
    let mut base = vec![0];
    let mut wire = Vec::new();
    let mut n = 0u8;
    let parts: Vec<Vec<_>> = inputs
        .into_iter()
        .enumerate()
        .map(|(input, parts)| {
            let file = input as u8 + 1;
            let v = parts
                .into_iter()
                .map(|(first, last)| {
                    n += 1;
                    let deletes = n % 2;
                    let remain = u8::from(n % 3 == 0);
                    wire.extend([first, last, deletes, remain, file, n]);
                    Part {
                        first: vec![first],
                        last: vec![last],
                        file: file.into(),
                        offset: n.into(),
                        deletes: deletes.into(),
                        ..Default::default()
                    }
                })
                .collect();
            base.push(n);
            v
        })
        .collect();
    let loans: Vec<_> = parts.iter().map(|p| p.as_slice()).collect();
    let log = (!keys.0.is_empty()).then_some(&keys as &dyn Keys);
    let mut plan = Plan::new(log, &loans, &family);
    plan.fixed = fixed
        .chunks_exact(2)
        .map(|p| (p[0] as u32, p[1] as u64))
        .collect();
    let mut want = Vec::new();
    let mut callbacks = Vec::new();
    loop {
        let step = plan.next(|p| {
            callbacks.push(p.offset as u8);
            p.offset % 3 == 0
        });
        match step {
            Some(Step::Move(i, j)) => want.extend([1, i as u8, j as u8]),
            Some(Step::Rewrite { log, parts }) => {
                want.extend([2, log.start as u8, log.end as u8, parts.len() as u8]);
                for (i, j) in parts {
                    want.extend([i as u8, j as u8]);
                }
            }
            None => {
                want.push(0);
                break;
            }
        }
        plan = Plan::restore(log, &loans, &family, plan.suspend());
    }
    codecs::case("plan", i);
    println!("\treturn sw_test_plan(base: {}, parts: {}, log: {}, starts: {}, fixed: {}, expected: {}, callbacks: {})",literal(&base),literal(&wire),literal(&keys.0),literal(&starts),literal(&fixed),literal(&want),literal(&callbacks));
}

pub fn tests() {
    codecs::case("limits_default", 0);
    let limits = Limits::default();
    println!("\tvar v: FixedArray[u64, 2]=fixed_new()\n\treturn sw_limits(edit limits: v.as_mut_slice()) and v[0]=={} and v[1]=={}",limits.cap,limits.floor);
    let starts = [1, 2, 3, 6, 9, 10];
    let family = Families::new(starts.into_iter().map(|n| vec![n]).collect());
    for i in 0..=11 {
        codecs::case("family", i);
        println!(
            "\treturn sw_test_family(starts: {}, key: {})=={}",
            literal(&starts),
            literal(&[i as u8]),
            family.of(&[i as u8])
        );
    }
    run(0, vec![], vec![], vec![], vec![]);
    run(1, vec![2, 6, 7, 9, 12], vec![6, 9], vec![], vec![]);
    run(
        2,
        vec![],
        vec![],
        vec![vec![(0, 1), (3, 4), (8, 9), (16, 22)]],
        vec![1, 2, 1, 3],
    );
    run(3, vec![1, 5, 9], vec![], vec![vec![(2, 3), (7, 8)]], vec![]);
    run(
        4,
        vec![1, 4, 8],
        vec![],
        vec![vec![(1, 3), (7, 8)], vec![(3, 7)]],
        vec![],
    );
    run(
        5,
        vec![7],
        vec![],
        vec![vec![(2, 4), (5, 8)], vec![(4, 6), (8, 9)]],
        vec![],
    );
    run(
        6,
        vec![],
        vec![],
        vec![vec![(1, 2), (4, 5), (7, 8), (9, 10)]],
        vec![],
    );
    let data = random(1000);
    for i in 0..18 {
        let mut bytes = data[i * 45..].iter();
        let log = (0..8)
            .map(|j| j * 12 + bytes.next().unwrap() % 12)
            .collect();
        let parts = (0..3)
            .map(|_| {
                (0..5)
                    .map(|j| {
                        let first = j * 20 + bytes.next().unwrap() % 12;
                        (first, first + bytes.next().unwrap() % 9)
                    })
                    .collect()
            })
            .collect();
        run(7 + i, log, vec![12, 35, 80], parts, vec![1, 2, 3, 12]);
    }
}

pub fn stored() {
    let families: Vec<Vec<Vec<u8>>> = vec![
        vec![],
        vec![vec![]],
        vec![vec![0], vec![0, 0], vec![1], vec![255]],
        ["C7/01", "C7/02", "C7/03", "C7/06", "S3", "S4"]
            .into_iter()
            .map(|x| x.as_bytes().to_vec())
            .collect(),
    ];
    for (i, starts) in families.into_iter().enumerate() {
        let family = Families::new(starts.clone());
        codecs::case("stored", i);
        println!(
            "\tvar ends: FixedArray[u32, 6]=fixed_new()\n\tvar all: FixedArray[u8, 24]=fixed_new()"
        );
        let n = starts.len();
        let mut pos = 0;
        for (j, key) in starts.iter().enumerate() {
            let size = key.len();
            println!(
                "\tif sw_family_end(before: {pos}, bytes: {size})!={}: return false",
                pos + size
            );
            pos += size;
            println!("\tif not sw_family_store(edit ends: ends.as_mut_slice(), edit all: all.as_mut_slice(), i: {j}, key: {}, check: true) or ends[{j}]!={pos}: return false",literal(key));
            if j < 5 {
                println!("\tif sw_family_store(edit ends: ends.as_mut_slice(), edit all: all.as_mut_slice(), i: {}, key: {}, check: true): return false",j+1,literal(key));
            }
        }
        let bytes = starts.concat();
        println!(
            "\tif sa_compare(a: all.as_slice().take({pos}), b: {})!=0: return false",
            literal(&bytes)
        );
        for key in starts.iter().map(Vec::as_slice).chain([
            &b""[..],
            b"C7/04",
            b"S3/",
            b"S4",
            b"S5",
            b"\x00\x01",
            b"\xff",
        ]) {
            println!("\tif sw_family_of(ends: ends.as_slice().take({n}), all: all.as_slice().take({pos}), key: {})!={}: return false",literal(key),family.of(key));
        }
        println!("\treturn true");
    }
}
