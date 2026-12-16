use design as k;
use serde_json::{json, Value};
use std::collections::BTreeMap;
include!("table.rs");

// The separate Cargo runs use the edits group's real Shift producer.
// These are its typed field loans for a one-character deletion.
mod paint_ranges {
    pub struct Shift;
    impl Shift {
        pub fn design_fields(&self) -> (String, [i64; 24]) {
            (
                "filestartendlinecolumndeltaapp.forma".into(),
                [
                    0, 4, 0, 27, 4, 5, 1, 1, 9, 3, 1, 2, 12, 4, 1, 1, 16, 6, 1, 2, 22, 5, 2, -1,
                ],
            )
        }
    }
}

fn compare_bytes(doc: &[u8], i: usize) {
    let rust = serde_json::from_slice::<Value>(doc);
    let mut st = [0; 135];
    let mut out = vec![0; doc.len()];
    let end = loop {
        let t = k::web_design_event(doc, &mut st, &mut out).unwrap();
        if !(1..=12).contains(&t) {
            break t;
        }
    };
    assert_eq!(end == 0, rust.is_ok(), "read #{i}: {doc:?}, event {end}");
    if let Ok(value) = rust {
        assert_eq!(payload::value(doc), value, "read #{i}: {doc:?}");
    }
}

fn measure(mode: &str) {
    use std::hint::black_box;
    use std::time::Instant;
    let styles = BTreeMap::from([(7usize, "a\nb".to_owned()), (10, "µ".to_owned())]);
    let sites = vec![json!({"line":2,"path":"app.forma","state":[false,-1,0.5,null]})];
    let hash = "b".repeat(64);
    let sheet = "a{color:#123}".to_owned();
    let emit = |arm| {
        if arm == 1 {
            table(&styles, &sites, &hash, &[], Some(&sheet))
        } else {
            let mut result = json!({"styles":styles,"sites":sites,"inputs_sha256":hash});
            result["edit_css"] = json!(sheet);
            result
        }
    };
    let time = |arm| {
        let start = Instant::now();
        for _ in 0..4000 {
            black_box(emit(black_box(arm)));
        }
        start.elapsed().as_nanos()
    };
    if mode == "peak" {
        time(std::env::args().nth(2).unwrap().parse::<usize>().unwrap());
        return;
    }
    assert_eq!(mode, "timing");
    assert_eq!(emit(0), emit(1));
    for i in 0..13 {
        let mut ns = [0; 3];
        for arm in if i % 2 == 0 { [0, 1, 2] } else { [1, 0, 2] } {
            ns[arm] = time(arm);
        }
        println!("{ns:?}");
    }
}

fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        return measure(&mode);
    }
    let mut rng = 0x2cb34f764a71399du64;
    let mut next = || {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        rng
    };
    let words = [
        "", "s", "\"\n", "🦀", "µ", "\t\u{7f}", "\\", "\0", "\r", "a/b",
    ];
    for _ in 0..10000 {
        let n = f64::from_bits(next());
        if !n.is_finite() {
            continue;
        }
        let v = vec![json!(n)];
        let got = table(&BTreeMap::new(), &v, "", &[], None);
        assert_eq!(
            got["sites"][0].as_f64().unwrap().to_bits(),
            n.to_bits(),
            "float {n:?}"
        );
    }
    let mut deep = Value::Null;
    for _ in 0..150 {
        deep = Value::Array(vec![deep]);
    }
    let input = vec![deep];
    let got = table(&BTreeMap::new(), &input, "", &[], None);
    assert_eq!(got["sites"], Value::Array(input));
    let mut done = 0;
    for i in 0..1_000_000 {
        let x = next();
        let word = words[(x as usize) % words.len()];
        let mut styles = BTreeMap::new();
        styles.insert(x as usize, word.to_string());
        styles.insert(2, "\r".to_owned());
        styles.insert(10, "beta".to_owned());
        let css = if x & 1 == 0 {
            Some(word.to_string())
        } else {
            None
        };
        let pairs = [(usize::MAX, word), (x as usize, "φ")];
        let dials = &pairs[..(x % 3) as usize];
        let sites = vec![json!({word:[x,x as i64,0.25,-0.0,null,x&4==0,word]})];
        let mut expected = json!({"styles":styles,"sites":sites,"inputs_sha256":word});
        if !dials.is_empty() {
            expected["dial_sites"] = json!(dials);
        }
        if let Some(ref sheet) = css {
            expected["edit_css"] = json!(sheet);
        }
        let got = table(&styles, &sites, word, dials, css.as_ref());
        assert_eq!(got, expected, "write #{i}, seed {x}");
        let paged = table_bounded(&styles, &sites, word, dials, css.as_ref(), 4 + x as usize % 19);
        assert_eq!(paged, expected, "paged #{i}, seed {x}");
        let doc = match i % 9 {
            0 => vec![(i / 9) as u8],
            1 => format!("{{\"z\":{x},\"\\u007a\":true}}").into_bytes(),
            2 => format!("[{x}e{}]", (x % 800) as i32 - 400).into_bytes(),
            3 => format!("\"\\u{:04x}\"", x as u16).into_bytes(),
            4 => format!("[{x},]").into_bytes(),
            5 => format!("\"line{}end\"", char::from((x % 32) as u8)).into_bytes(),
            6 => vec![b'"', x as u8, (x >> 8) as u8, b'"'],
            7 => format!("{{\"\\n\": [{x},\ntrue,false,null]}}").into_bytes(),
            _ => serde_json::to_vec(&expected).unwrap(),
        };
        compare_bytes(&doc, i);
        done += 1;
    }
    let mut documents = done;
    for n in [0, 1, 126, 127, 128, 129, 200] {
        compare_bytes(
            format!("{}0{}", "[".repeat(n), "]".repeat(n)).as_bytes(),
            done,
        );
        documents += 1;
    }
    for byte in 0..=255 {
        documents += 2;
        compare_bytes(&[byte], done);
        compare_bytes(&[b'"', byte, b'"'], done);
    }
    let map = BTreeMap::new();
    assert_eq!(
        table(&map, &paint_ranges::Shift, "", &[], None)["sites"],
        json!({"file":"app.forma","start":1,"end":2,"line":1,"column":2,"delta":-1})
    );
    assert_eq!(
        payload::timing(4, &[3, 8, 5]),
        json!({"routes":3,"bytes":8,"stored":5})
    );
    assert_eq!(payload::timing(5, &[]), json!({"shifts":1,"sites":0}));
    println!("{}", json!({"tables":done,"paged_tables":done,"documents":documents}));
}
