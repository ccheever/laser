use contract::{SourceMap, contract_revision};
use sha2::{Digest, Sha256};
use std::fmt::Write;

fn hex(data: &[u8]) -> String {
    let mut result = String::new();
    for byte in data {
        write!(&mut result, "{byte:02x}").unwrap();
    }
    result
}

fn row(kind: u8, id: u64, path: &[u8], numbers: [u32; 6]) -> Vec<u8> {
    let mut data = vec![kind];
    data.extend(id.to_le_bytes());
    data.extend((path.len() as u32).to_le_bytes());
    data.extend(path);
    for n in numbers {
        data.extend(n.to_le_bytes());
    }
    data
}

fn envelope(body: &[u8]) -> Vec<u8> {
    let mut data = b"XST\x01".to_vec();
    data.extend(Sha256::digest(b"abc"));
    data.extend(body);
    data.extend(Sha256::digest(&data));
    data
}

fn check(data: &[u8], plan: &[u8]) {
    let (status, hits) = match SourceMap::read_development_table(data, plan) {
        Err(e) if e.contains("digest") => (-4, vec![]),
        Err(e) if e.contains("corrupt") => (-2, vec![]),
        Err(e) => panic!("{e}"),
        Ok(t) => {
            assert_eq!(t.plan_digest()[..], Sha256::digest(plan)[..]);
            let mut p = 36;
            let mut n = 1;
            while p < data.len() - 32 {
                if data[p] == 9 {
                    assert_eq!(
                        t.contract_revision().unwrap(),
                        format!("contract:{}", hex(&data[p + 1..p + 33]))
                    );
                    break;
                }
                let id = u64::from_le_bytes(data[p + 1..p + 9].try_into().unwrap());
                let entry = t.get(data[p], id).unwrap();
                p += 37 + entry.path.len();
                n += 1;
            }
            (
                n,
                t.nodes_at("x", 2, 2)
                    .into_iter()
                    .map(|(id, _)| id)
                    .collect(),
            )
        }
    };
    let ids = hits
        .into_iter()
        .flat_map(u64::to_le_bytes)
        .collect::<Vec<_>>();
    println!(
        "table\t{}\t{}\t{status}\t{}",
        hex(data),
        hex(plan),
        if ids.is_empty() {
            "-".to_owned()
        } else {
            hex(&ids)
        }
    );
}

fn main() {
    let fixture = std::fs::read_to_string("contract/cli/src/map_tests.rs").unwrap();
    let mut inputs = vec![
        vec![],
        vec![("z", "last"), ("a", "first"), ("z", "new")],
        vec![("", ""), ("é", "中"), ("e", "\0")],
    ];
    let long = "a".repeat(150);
    for n in [0, 1, 38, 39, 40, 47, 48, 49, 55, 56, 63, 64, 119, 120, 149] {
        inputs.push(vec![("x", &long[..n])]);
    }
    for files in inputs {
        let mut raw = vec![];
        for (path, text) in &files {
            for v in [path, text] {
                raw.extend((v.len() as u32).to_le_bytes());
                raw.extend(v.as_bytes());
            }
        }
        println!(
            "revision\t{}\t{}",
            hex(&raw),
            hex(&contract_revision(files))
        );
    }
    let mut paths = vec![
        "",
        "exact:",
        "x",
        "..x",
        "x.",
        "~x",
        "x/",
        "é/β",
        "exact:",
        "exact:a/b",
        "exact:content",
        "@scope/site-kit/card.contract",
    ];
    paths.extend(
        fixture
            .split("for path in [")
            .nth(1)
            .unwrap()
            .split(']')
            .next()
            .unwrap()
            .lines()
            .filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\",")),
    );
    let pos = [1, 4, 1, 1, 3, 1];
    for path in paths {
        let path = path.replace("\\0", "\0").replace("\\\\", "\\");
        let data = envelope(&row(0, 0, path.as_bytes(), pos));
        println!(
            "path\t{}\t{}",
            hex(path.as_bytes()),
            SourceMap::read_development_table(&data, b"abc").is_ok()
        );
    }
    let a = row(0, 9, b"x", pos);
    let b = row(0, 3, b"x", [0, 3, 2, 2, 2, 3]);
    let c = row(0, 5, b"x", [0, 8, 1, 2, 2, 2]);
    let mut rev = vec![9];
    rev.extend(0..32);
    for body in [
        vec![],
        rev.clone(),
        [a.clone(), b.clone(), c.clone(), rev.clone()].concat(),
        [a.clone(), a.clone()].concat(),
        [a.clone(), rev.clone(), c].concat(),
        row(0, 1, &[255], pos),
        row(8, u64::MAX, b"x", pos),
        row(10, 0, b"x", pos),
        row(0, 1, b"x", [5, 4, 1, 1, 1, 1]),
        row(0, 1, b"x", [0, 0, 1, 2, 1, 1]),
        row(0, 2, b"x", [0, 9, 2, 2, 2, 2]),
        row(0, 1, b"x", [0, 0, 2, 1, 1, 9]),
        [
            row(1, u64::MAX, b"x", pos),
            a.clone(),
            row(1, 0, b"x", pos),
            b,
        ]
        .concat(),
    ] {
        check(&envelope(&body), b"abc");
    }
    for i in 2..6 {
        let mut p = pos;
        p[i] = 0;
        check(&envelope(&row(0, 1, b"x", p)), b"abc");
    }
    for n in [1, 12, 13, 36, 37] {
        check(&envelope(&a[..n]), b"abc");
    }
    for n in [1, 32] {
        check(&envelope(&rev[..n]), b"abc");
    }
    let good = envelope(&a);
    check(&good, b"another plan");
    for n in [0, 67, 68, 69, good.len() - 1] {
        check(&good[..n], b"abc");
    }
    for i in [0, 3, 4, 35, 36, good.len() - 1] {
        let mut bytes = good.clone();
        bytes[i] ^= 1;
        check(&bytes, b"abc");
    }
    let mut seed = 523u32;
    for i in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut body = a.clone();
        body[seed as usize % a.len()] ^= 1 << (i % 8);
        check(&envelope(&body), b"abc");
    }
}
