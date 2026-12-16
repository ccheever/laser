// Run the private publication join with field projections of the plan and
// compiler sites. The table reader, nodes_at, and the join body are Rust's.
use sha2::{Digest, Sha256};
include!("inspect.rs");

type Diagnostic = String;
struct Source {
    start: u32,
    end: u32,
}
struct Instance {
    source: Source,
    use_id: u32,
    file: Option<String>,
}
struct Site {
    declaration: Option<u32>,
    source: Source,
    contract_revision: Option<String>,
    instance: Option<Instance>,
}
struct Use {
    def: u32,
}
struct Plan {
    component_uses: Vec<Use>,
}
struct Map(Vec<Option<u32>>);
impl Map {
    fn node_component(&self, i: usize) -> Option<u32> {
        self.0.get(i).copied().flatten()
    }
}
fn failure(message: impl Into<String>) -> Diagnostic {
    message.into()
}
fn place(path: &str, range: [u32; 2], pos: [u32; 4]) -> (String, [u32; 6]) {
    (
        path.into(),
        [range[0], range[1], pos[0], pos[1], pos[2], pos[3]],
    )
}
include!("join.rs");

fn location(data: &[u8], row: &[u32]) -> (String, [u32; 6]) {
    let path = &data[row[0] as usize..][..row[1] as usize];
    (
        String::from_utf8(path.to_vec()).unwrap(),
        row[2..8].try_into().unwrap(),
    )
}
fn check(seed: u32, i: u32) {
    let x = seed;
    let mut data = b"XST\x01".to_vec();
    data.extend(Sha256::digest(b"abc"));
    let mut row = |tag: u8, id: u64, file: &[u8], fields: [u32; 6]| {
        data.push(tag);
        data.extend(id.to_le_bytes());
        data.extend((file.len() as u32).to_le_bytes());
        data.extend(file);
        for v in fields {
            data.extend(v.to_le_bytes());
        }
    };
    let path: &[u8] = match i % 43 {
        1 => b"",
        2 => b"..",
        3 => b"\xff",
        4 => b"a\x00",
        5 => b"exact:m/a",
        6 => b"./a",
        7 => b"a\n",
        8 => b"a\\b",
        _ => b"a",
    };
    let fields = [3, 7, 1, 1, 1, 9];
    if i % 17 != 0 {
        row(
            0,
            2,
            b"a",
            if x & 1 == 0 {
                fields
            } else {
                [1, 9, 1, 1, 2, 1]
            },
        );
        row(
            if i % 5 == 0 { (i / 5) as u8 } else { 0 },
            if i % 23 == 0 { 2 } else { 0 },
            path,
            fields,
        );
        row(8, 0, b"root", [7, 9, 2, 2, 2, 7]);
        if i % 19 == 0 {
            row(0, u64::MAX, b"a", [0, u32::MAX, 1, 1, u32::MAX, u32::MAX]);
        }
    }
    if x & 2 != 0 {
        data.push(9);
        data.extend([3; 32]);
    }
    if i % 11 == 0 {
        let j = x as usize % data.len();
        data[j] ^= (i as u8) | 1;
    }
    data.extend(Sha256::digest(&data));
    if i % 13 == 0 {
        data.truncate(x as usize % data.len());
    }
    let plan: &[u8] = if i % 31 == 0 { b"x" } else { b"abc" };
    let line = if x % 13 == 0 { 0 } else { 1 };
    let col = if i % 37 == 0 { u32::MAX } else { x % 11 };
    let mut index = [0; 12];
    let mut hits = [0; 12];
    let mut places = [0; 96];
    let n = ffi::ses_inspect_sites(
        &data,
        plan,
        b"a",
        line,
        col,
        &mut index,
        &mut hits,
        &mut places,
    )
    .unwrap();
    let mut req = ffi::SesInspectMount {
        start: 3,
        end: 7,
        declared: (x >> 3) & 1,
        ordinal: (x >> 4) % 3,
        instance: (x >> 6) & 1,
        use_id: (i % 41 == 0) as u32,
        named: (x >> 7) & 1,
        left: 7,
        right: if i % 47 == 0 { 8 } else { 9 },
        verify: (x >> 8) & 1,
        published: (x >> 9) & 1,
        component: 0,
    };
    if req.instance != 0 && req.use_id == 0 {
        req.component = 1;
    }
    let rev = if i % 29 == 0 {
        "wrong".into()
    } else {
        format!("contract:{}", "03".repeat(32))
    };
    let mut mounted = [0; 16];
    let caller = if i % 53 == 0 { "wrong" } else { "root" };
    let code = ffi::ses_inspect_mount(
        &data,
        plan,
        b"a",
        rev.as_bytes(),
        caller.as_bytes(),
        &req,
        &[1, 0, 2],
        &mut index,
        &mut mounted,
    )
    .unwrap();
    let table = match contract::SourceMap::read_development_table(&data, plan) {
        Ok(table) => table,
        Err(error) => {
            let mut dst = [0; 128];
            let len = ffi::cli_loc_error(n, &mut dst).unwrap();
            assert_eq!(error.as_bytes(), &dst[..len as usize], "case {i} {data:?}");
            assert_eq!(code, n, "case {i} {data:?}");
            return;
        }
    };
    let expected = table.nodes_at("a", line, col);
    assert_eq!(n, expected.len() as i64, "case {i} {data:?}");
    for (j, (id, at)) in expected.into_iter().enumerate() {
        assert_eq!(hits[j], id, "case {i}");
        assert_eq!(
            location(&data, &places[8 * j..]),
            place(&at.path, at.range, at.position),
            "case {i}"
        );
    }
    let site = Site {
        declaration: (req.declared != 0).then_some(req.ordinal),
        source: Source {
            start: req.start,
            end: req.end,
        },
        contract_revision: (req.published != 0).then_some(rev),
        instance: (req.instance != 0).then(|| Instance {
            source: Source {
                start: req.left,
                end: req.right,
            },
            file: (req.named != 0).then(|| caller.into()),
            use_id: req.use_id,
        }),
    };
    let actual = join(
        &table,
        &site,
        "a",
        req.verify != 0,
        &Plan {
            component_uses: vec![Use { def: 0 }],
        },
        &Map(vec![Some(0), None, Some(1)]),
    );
    match actual {
        Err(error) => {
            assert!(
                (-22..=-20).contains(&code),
                "case {i} {error} {code} {data:?}"
            );
            let mut dst = [0; 128];
            let n = ffi::ses_inspect_failure((-20 - code) as u32, b"a", &mut dst).unwrap();
            assert_eq!(error.as_bytes(), &dst[..n as usize], "case {i} {data:?}");
        }
        Ok((id, at, instance)) => {
            assert_eq!(id as i64, code, "case {i} {data:?}");
            assert_eq!(location(&data, &mounted), at, "case {i}");
            assert_eq!(
                site.instance.map(|_| location(&data, &mounted[8..])),
                instance,
                "case {i}"
            );
        }
    }
}
fn main() {
    let count = std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let mut x = 0xa7ea0029u32;
    let mut seen = 0;
    for i in 0..count {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        check(x, i);
        seen += 1;
    }
    println!("{seen}");
}
