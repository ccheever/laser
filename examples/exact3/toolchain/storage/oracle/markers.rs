use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
include!("marker_reference.rs");
include!("marker.rs");

fn compare(s: &[u8], index: usize) -> Option<Vec<u8>> {
    let stock = serde_json::from_slice::<Complete>(s).ok();
    let expected = stock.as_ref().map(|v| serde_json::to_vec(v).unwrap());
    let actual = marker_decode(s);
    let got = actual.as_ref().map(|v| serde_json::to_vec(v).unwrap());
    if got != expected {
        std::fs::write("marker-mismatch.bin", s).unwrap();
        panic!(
            "marker mismatch {index}, input {s:?} {:?}, expected {:?}, got {:?}",
            String::from_utf8_lossy(s),
            expected.as_deref().map(String::from_utf8_lossy),
            got.as_deref().map(String::from_utf8_lossy)
        );
    }
    if let Some(value) = stock {
        let (_, table) = marker_table(s).unwrap();
        let (names, rows) = pack_table(&table);
        assert_eq!(encode_table(value.hash.as_bytes(), value.manifest_sha256.as_deref(), value.archive_bytes, &names, &rows),
            *expected.as_ref().unwrap(), "ordered marker {index}");
        assert_eq!(
            marker_encode(&value),
            expected.as_ref().unwrap().as_slice(),
            "encoder {index}: {s:?}"
        );
    }
    expected
}
const ROW: &str = r#"[1,493,[-1,2],[3,4],5,6]"#;
const FIELDS: &str = r#"{"bytes":42,"mode":0,"modified":[-9223372036854775808,9223372036854775807],"changed":[0,-1],"device":18446744073709551615,"inode":3}"#;
fn corpus() -> Vec<Vec<u8>> {
    let mut inputs = vec![
        r#"{"hash":"h","archive_bytes":3,"files":{}}"#.to_owned(),
        r#"["a",43,{}]"#.to_owned(),
        r#"["a",0,{},"#.to_owned() + r#"null]"#,
        r#"["",18446744073709551615,{},""]"#.to_owned(),
        r#"{"manifest_sha256":"λ\t","files":{},"hash":"\ud800\udc00","archive_bytes":1}"#
            .to_owned(),
        r#"{"hash":"","hash":"","files":{},"archive_bytes":2}"#.to_owned(),
        r#"{"hash":"","\u0068ash":"x","files":{},"archive_bytes":2}"#.to_owned(),
        r#"{"hash":"","archive_bytes":2,"files":{},"extra":{"ignored":[1e9999]}}"#.to_owned(),
        r#"{"hash":"","archive_bytes":-0,"files":{}}"#.to_owned(),
        r#"["x",1,{},false]"#.to_owned(),
        r#"["x",1,{},null,0]"#.to_owned(),
        r#"["x",1,{}] ! "#.to_owned(),
        r#"["x",1,[]]"#.to_owned(),
        "null".to_owned(),
        String::new(),
    ];
    for row in [
        ROW.to_owned(),
        FIELDS.to_owned(),
        FIELDS.replace("42", "0"),
        FIELDS.replace("42", "-1"),
        FIELDS.replace("0,\"modified", "4294967296,\"modified"),
        FIELDS.replace("9223372036854775807", "9223372036854775808"),
        FIELDS.replace("42", "1.0"),
        FIELDS.replace("42", "1,\"bytes\":5"),
        FIELDS.replace("42", "42,\"xyz\":[[{}]]"),
        ROW.replace("-1", "-0"),
        ROW.replace("1,2", "1,2,3"),
        ROW.replace(",6]", "]"),
        ROW.replace(",6]", ",6,7]"),
    ] {
        inputs.push(format!(
            r#"["abc",1,{{"z":{row},"a":{ROW},"\u007a":{FIELDS}}},"m"]"#
        ));
    }
    inputs.push(format!(
        r#"{{"hash":"x","archive_bytes":1,"files":{{"bin/x":{FIELDS},"a":{ROW}}}}}"#
    ));
    inputs.push(format!(
        r#"{{"hash":"x","archive_bytes":1,"files":{{}},"unknown":{}0{}}}"#,
        "[".repeat(200),
        "]".repeat(200)
    ));
    inputs.push(r#"{"hash":"","archive_bytes":0,"files":{},"":0}"#.to_owned());
    inputs.push(r#"["h",1,{"x":[0,0,[2,-5],[-3,-4],1,2]}]"#.to_owned());
    let mut corpus: Vec<_> = inputs.into_iter().map(String::into_bytes).collect();
    corpus.push(b"{\"hash\":\"a\",\"archive_bytes\":3,\"files\":{},\"unused\":\"\xff\"}".to_vec());
    corpus.push(b"{\"hash\":\"a\",\"archive_bytes\":3,\"files\":{},\"\xff\":true}".to_vec());
    corpus.push(b"{\"hash\":\"\xff\",\"archive_bytes\":3,\"files\":{}}".to_vec());
    corpus
}
pub fn emit() {
    for (i, s) in corpus().into_iter().enumerate() {
        let result = compare(&s, i);
        assert_eq!(cache_digest(&s), exact_toolchain::digest(&s));
        println!(
            "{}",
            json!(["marker", s, result, exact_toolchain::digest(&s)])
        );
    }
}
pub fn generated() {
    let pool = corpus();
    let seed = 0x6d61726b65725f31u64;
    let mut x = seed;
    let mut rand = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    let mut ok = 0;
    let mut rejected = 0;
    let trials = if std::env::args().nth(2).as_deref() == Some("focused") { 2048 } else { 1_000_000 };
    for i in 0..trials {
        let mut bytes = if i % 4 == 0 {
            let mut entries = Vec::new();
            for _ in 0..rand() % 7 {
                let key =
                    ["a", "\\u0061", "λ", "z", "\\u0000", "\\n", "\\\"", "中", ""][rand() % 9];
                let v = rand();
                entries.push(format!(
                    r#""{key}":[{v},{},[{},{}],[-1,0],1,0]"#,
                    v as u32,
                    v as i64,
                    rand() as i64
                ));
            }
            format!(
                r#"{{"files":{{{}}},"archive_bytes":{},"hash":"h","manifest_sha256":null}}"#,
                entries.join(","),
                rand()
            )
            .into_bytes()
        } else {
            pool[rand() % pool.len()].clone()
        };
        if !bytes.is_empty() {
            let p = rand() % bytes.len();
            match i % 8 {
                1 | 5 => bytes[p] = (i / 8) as u8,
                2 => bytes.truncate(p),
                3 => {
                    bytes.remove(p);
                }
                6 => bytes.insert(p, rand() as u8),
                7 => {
                    let n = rand() % (bytes.len() - p + 1);
                    bytes[p..p + n].fill(rand() as u8);
                }
                _ => {}
            }
        }
        if compare(&bytes, i).is_some() {
            ok += 1
        } else {
            rejected += 1
        }
    }
    println!(
        "{}",
        json!({"seed":seed,"entry":"marker","ok":ok,"refused":rejected})
    );
}

include!("walk_cases.rs");
include!("admission_cases.rs");
include!("admit_cases.rs");
include!("tree_cases.rs");

// Time both complete round trips, including ABI loans and map conversion.
pub fn bench(engine: &str) {
    let cases = corpus();
    let mut total = 0;
    let mut count = 0;
    let k = engine == "k";
    let start = std::time::Instant::now();
    for _ in 0..2000 {
        for input in &cases {
            let input = std::hint::black_box(input);
            let result = if k {
                marker_decode(input).map(|v| marker_encode(&v))
            } else {
                serde_json::from_slice::<Complete>(input)
                    .ok()
                    .map(|v| serde_json::to_vec(&v).unwrap())
            };
            if let Some(output) = std::hint::black_box(result) {
                total += output.len();
            }
            count += 1;
        }
    }
    let ns = start.elapsed().as_nanos();
    println!("{}", json!({"engine":engine,"ns":ns,"inputs":count,"bytes":total}));
}
