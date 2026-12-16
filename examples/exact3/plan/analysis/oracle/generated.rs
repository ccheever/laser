// Link the original crate and the release adapter in the same process.
// Each round generates a fresh instance of every input grammar.
use adapted as k;
use exact_js_value::Shape;
use exact_plan::*;
use exact_plan_analysis as a;
use serde_json::json;
use std::collections::BTreeMap;
use std::time::Instant;
#[allow(dead_code)]
#[path = "main.rs"]
mod fixture;
use fixture::{scans, values};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.next() as usize % choices.len()]
    }
    fn atom(&mut self) -> &'static str {
        self.pick(&[
            "null",
            "true",
            "false",
            "[]",
            "{}",
            "0",
            "-0.0",
            "1e309",
            "4.94e-324",
            "01",
            "-1E+6",
            "18446744073709551616",
            "\"\"",
            "\"a\nb\"",
            "\"a\0b\"",
            r#""a\"b""#,
            r#""\u00af""#,
            r#""\ud800""#,
            r#""\ud800\udc00""#,
            r#""\u00g0""#,
            r#""\u+041""#,
            "\"π🦀\"",
            "\"\\x\"",
            "\"oops",
            "",
        ])
    }
    fn vary(&mut self, mut s: String) -> String {
        match self.next() % 12 {
            0 => {
                let mut n = self.next() as usize % s.len();
                while !s.is_char_boundary(n) {
                    n -= 1
                }
                s.truncate(n)
            }
            1 => s.push_str(self.pick(&["}", "\n", "trailing", "\0"])),
            2 => s.insert_str(0, self.pick(&["\u{feff}", " \r\n", "\u{2003}", "\t"])),
            3 => s = s.replace("\":", "\"  :\n"),
            _ => {}
        }
        s
    }
    fn receipt(&mut self, i: usize) -> String {
        let trust = self.pick(&[
            r#""development""#,
            r#""developmentX""#,
            r#""devel\u006fpment""#,
            r#""production""#,
            if i % 2 == 0 { "null" } else { "true" },
        ]);
        let analysis = self.pick(&["true", "false", "null", "\"true\""]);
        let seq = if i % 3 == 0 {
            self.atom().to_owned()
        } else {
            self.next().to_string()
        };
        let id = self.atom();
        let store = self.atom();
        let exec = self.atom();
        let extra = self.pick(&[
            "",
            r#","trust":"development""#,
            r#","analysis":false"#,
            r#","version":"v","buildNumber":"b""#,
        ]);
        let key = self.pick(&["embedded", "embedded", r#"emb\u0065dded"#, "extra"]);
        let mut s = format!(
            r#"{{"{key}":{{"trust":{trust},"analysis":{analysis},"seq":{seq}{extra}}},"id":{id},"inputs":{{"store":{{"L":{store}}},"executors":["cpu",{exec}]}},"n":{i}}}"#
        );
        if i % 16 == 0 {
            s.insert_str(1, r#""embedded":{},"#)
        }
        if i % 127 == 0 {
            let n = i % 260;
            s.insert_str(1, &format!("\"more\":{}0{},", "[".repeat(n), "]".repeat(n)))
        }
        self.vary(s)
    }
    fn surface(&mut self, i: usize) -> String {
        let val = self.atom();
        let n = self.next() as i64;
        let s = match i % 10 {
            0 => format!(
                r#"{{"fps":{n},"idle":true,"quality":"{i}","items":[{i},-0.0],"presented":false}}"#
            ),
            1 => format!(
                r#"{{"fps":{n},"idle":true,"quality":"{i}","items":[{val}],"presented":false}}"#
            ),
            2 => format!(r#"{{"fps":{val},"f\u0070s":{n}}}"#),
            3 => {
                let d = i % 140;
                format!(r#"{{"z":{}{n}{}}}"#, "[".repeat(d), "]".repeat(d))
            }
            4 => format!(
                r#"{{"fps":{n}.{}e{},"quality":{val}}}"#,
                i,
                self.next() as i16 % 350
            ),
            5 => format!(r#"{{"items":[{val},[{{"a":{n}}}]],"idle":{val}}}"#),
            6 => format!(
                r#"{{"quality":"{i}\u{:04x}","idle":false}}"#,
                self.next() as u16
            ),
            7 => format!(r#"[{n},{val}]"#),
            8 => format!(r#"{{"z{i}":{val},"a":1,"d":0,"b":true,"c":1,"z{i}":0}}"#),
            _ => {
                format!(r#"{{"fps":{n},"idle":true,"quality":"{i}","items":[],"presented":{val}}}"#)
            }
        };
        self.vary(s)
    }
}

fn delivery(i: usize, r: &mut Rng, stock: &a::delivery::Delivery, adapted: &k::delivery::Delivery) {
    use a::delivery as x;
    use k::delivery as y;
    let s = r.receipt(i);
    assert_eq!(x::production(&s), y::production(&s), "production {i} {s:?}");
    assert_eq!(
        x::refuse_analysis(&s),
        y::refuse_analysis(&s),
        "analysis {i} {s:?}"
    );
    let (a, b) = (
        x::BuildAuthority::development_linked(),
        y::BuildAuthority::development_linked(),
    );
    assert_eq!(a.is_development(), b.is_development(), "linked {i}");
    let (a, b) = if i % 2 == 0 {
        (x::BuildAuthority::PRODUCTION, y::BuildAuthority::PRODUCTION)
    } else {
        (a, b)
    };
    assert_eq!(a.is_development(), b.is_development(), "selected {i}");
    assert_eq!(
        x::development_admitted(Some(&s), a),
        y::development_admitted(Some(&s), b),
        "authority {i} {s:?}"
    );
    assert_eq!(
        format!("{:?}", stock.with_compat(&s)),
        format!("{:?}", adapted.with_compat(&s)),
        "compat {i} {s:?}"
    );
}
fn device(i: usize, r: &mut Rng) {
    use a::device as x;
    use k::device as y;
    let mut s = String::new();
    let name = x::DEVICES[r.next() as usize % x::DEVICES.len()].name;
    if i % 5 == 0 {
        s = format!("device.{name} purpose.{i}\r\ndevice.{name} purpose.{i}\n");
    } else {
        for j in 0..=i % 3 {
            let which = if j == 0 || i % 4 == 0 {
                name
            } else {
                x::DEVICES[r.next() as usize % x::DEVICES.len()].name
            };
            s.push_str(r.pick(&["", "\t", "\u{2009}", "\r", " "]));
            s.push_str(r.pick(&[
                "device.",
                "device.",
                "device.",
                "device.device.",
                "other.",
                "device.unknown",
            ]));
            s.push_str(which);
            s.push_str(r.pick(&["", " purpose.", "\u{85}", "\"", "'", "\t", " a b ", "\0"]));
            if i % 3 != 0 || j == 0 {
                s.push_str(&i.to_string())
            }
            s.push_str(r.pick(&["\n", "\r\n", "\r\n", "\n", " "]));
        }
    }
    assert_eq!(
        x::is_device_line(&s),
        y::is_device_line(&s),
        "line {i} {s:?}"
    );
    assert_eq!(
        x::granted(&s, name),
        y::granted(&s, name),
        "granted {i} {s:?}"
    );
    assert_eq!(
        x::keeps_no_answers(&s),
        y::keeps_no_answers(&s),
        "keeps {i} {s:?}"
    );
    assert_eq!(
        x::permissions_policy(&s),
        y::permissions_policy(&s),
        "policy {i} {s:?}"
    );
    let a = x::device_grants(&s).map(|g| {
        g.into_iter()
            .map(|g| (g.device.name, g.purpose))
            .collect::<Vec<_>>()
    });
    let b = y::device_grants(&s).map(|g| {
        g.into_iter()
            .map(|g| (g.device.name, g.purpose))
            .collect::<Vec<_>>()
    });
    assert_eq!(a, b, "grants {i} {s:?}");
}
fn surface(i: usize, r: &mut Rng, p: &Plan) {
    use a::surface_record as x;
    use k::surface_record as y;
    let s = r.surface(i);
    let ty = TypesId(6);
    let bytes = |v: Value| v.to_bytes();
    assert_eq!(
        x::decode(p, ty, Some(&s)).map(bytes),
        y::decode(p, ty, Some(&s)).map(bytes),
        "decode {i} {s:?}"
    );
    assert_eq!(
        x::decode_published(p, ty, &s).map(bytes),
        y::decode_published(p, ty, &s).map(bytes),
        "published {i} {s:?}"
    );
    let map = BTreeMap::from([("surface".into(), s.clone())]);
    let err = |e| format!("{e:?}");
    assert_eq!(
        x::answer(p, &map, 0).map(bytes).map_err(err),
        y::answer(p, &map, 0).map(bytes).map_err(err),
        "answer {i} {s:?}"
    );
}
fn tools(i: usize, r: &mut Rng) {
    let n = r.next();
    let key = format!("{}{}", r.atom(), i);
    let mut v = match n % 10 {
        0 => json!(n),
        1 => json!(n as i64),
        2 => json!(n as f64 / 3.),
        3 => json!(r.atom()),
        4 => json!(null),
        5 => json!(true),
        6 => json!(f64::from_bits(n)),
        7 => json!(r.pick(&[-0.0, 1e21, 5e-324, f64::MAX])),
        8 => json!(u64::MAX),
        _ => json!({key.clone():[n,false,null]}),
    };
    let mut t = match r.next() % 4 {
        0 => Shape::Bool,
        1 => Shape::Number,
        2 => Shape::String,
        _ => Shape::Unit,
    };
    for _ in 0..i % 5 {
        match r.next() % 4 {
            0 => {
                t = Shape::list(t);
                v = json!([v])
            }
            1 => {
                t = Shape::record(vec![(key.clone(), t)]);
                v = json!({key.clone():v})
            }
            2 => t = Shape::option(t),
            _ => v = json!([v, n]),
        }
    }
    assert_eq!(
        a::tools::check(&v, &t, &key),
        k::tools::check(&v, &t, &key),
        "check {i} {v:?} {t:?} {key:?}"
    );
}
fn placeholder(i: usize, r: &mut Rng, p: &mut Plan) {
    let n = r.next();
    let mut b = match i % 10 {
        0 => vec![(i / 10) as u8],
        1 => [vec![0], n.to_le_bytes().to_vec()].concat(),
        2 => vec![1, n as u8],
        3 => [vec![2, 4, 0, 0, 0], (n as u32).to_le_bytes().to_vec()].concat(),
        4 => [vec![5; i % 73], vec![3]].concat(),
        5 => Value::str(&format!("{}{}", r.atom(), n)).to_bytes(),
        6 => Value::list(vec![Value::some(Value::Number(n as f64)), Value::str("λ")]).to_bytes(),
        7 => [vec![7, 1, 0, 0, 0], vec![n as u8, 4, 0, 0, 0, 255]].concat(),
        8 => Value::record(vec![Value::Bool(true), Value::NONE]).to_bytes(),
        _ => n.to_le_bytes().to_vec(),
    };
    if i % 7 == 0 {
        b.truncate(n as usize % (b.len() + 1))
    }
    if i % 13 == 0 {
        b.push(0)
    }
    p.data = b.into();
    let mut name = vec![if i % 3 == 0 { 2 } else { n as u8 }];
    name.extend(
        (if name[0] == 2 {
            (n % 12) as u32
        } else {
            n as u32
        })
        .to_le_bytes(),
    );
    name.push(if i % 4 == 0 { n as u8 } else { 40 });
    p.code.to_mut().clear();
    p.args[0].expr = scans::code(p, &name);
    assert_eq!(
        a::surface_record::surface_name(p, &p.resources[0]),
        k::surface_record::surface_name(p, &p.resources[0]),
        "name {i} {name:?}"
    );
    let row = &mut p.resources[0];
    row.placeholder_value = Bytes {
        offset: 0,
        len: p.data.len() as u32,
    };
    let row = &p.resources[0];
    let bytes = |v: Value| v.to_bytes();
    assert_eq!(
        a::resource_placeholder(p, row, &[], false).map(bytes),
        k::resource_placeholder(p, row, &[], false).map(bytes),
        "value {i} {:?}",
        p.data.as_ref()
    );
}
fn plan() -> Plan {
    let mut p = values::sample();
    p.resources[0].source = StrId(6);
    p.fields[0].name = StrId(7);
    p.arms.push(ArmsRow {
        region: RegionsId(0),
    });
    p.nodes.to_mut().push(NodesRow {
        bindings: BindingsRange { start: 0, len: 1 },
        ..scans::node(Some(ArmsId(0)))
    });
    p.regions.push(RegionsRow {
        kind: RegionKind::Each,
        parent: None,
        arm: None,
        order: 0,
        subject: Code::default(),
        key: Code::default(),
        arms: ArmsRange { start: 0, len: 1 },
    });
    p.bindings.to_mut().push(BindingsRow {
        expr: Code::default(),
        kind: BindingKind::Prop,
        id: 0,
        written: false,
    });
    p.actions.push(scans::action(Code::default()));
    p.tools.push(ToolsRow {
        name: StrId(0),
        consequence: StrId(0),
        additive: false,
        idempotent: false,
        closed: false,
        description: StrId(0),
        action: ActionsId(0),
        returns: None,
        fails: None,
        available: None,
        face: StrId(0),
    });
    p
}
fn code(p: &mut Plan, b: &[u8]) -> Code {
    p.code.to_mut().truncate(6);
    let code = scans::code(p, b);
    p.bindings.to_mut()[0].expr = code;
    p.regions[0].subject = code;
    p.actions[0].body = code;
    code
}
fn plans(i: usize, r: &mut Rng, p: &mut Plan) {
    let n = r.next();
    let mut b = vec![8, 0, 0, 0, 0, 12, 0, 0, 0];
    b.extend(((n as i64) as f64).to_le_bytes());
    b.push(21 + (i % 6) as u8);
    for _ in 0..i % 5 {
        b.push(r.pick(&[6, 8, 14, 6]));
        b.extend((r.next() as u32).to_le_bytes());
    }
    if i % 9 == 0 {
        b.extend([41, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
    }
    if i % 4 == 0 {
        b.extend([14, (i % 3) as u8, 0, 0, 0])
    }
    b.push(40);
    if i % 11 == 0 {
        b.truncate(n as usize % b.len())
    }
    if i % 13 == 0 {
        b.push((i / 13) as u8)
    }
    let c = code(p, &b);
    assert_eq!(
        a::tools::sends(p, 0),
        k::tools::sends(p, 0),
        "sends {i} {b:?}"
    );
    assert_eq!(
        a::rows::repeated(p, NodesId(0)),
        k::rows::repeated(p, NodesId(0)),
        "rows {i} {b:?}"
    );
    assert_eq!(
        format!("{:?}", a::row_deps::row_dependencies(p, RegionsId(0))),
        format!("{:?}", k::row_deps::row_dependencies(p, RegionsId(0))),
        "deps {i} {b:?}"
    );
    use a::viewport_reads::Reads as A;
    use k::viewport_reads::Reads as K;
    assert_eq!(
        format!("{:?}", A::of_codes(p, &[c], &[])),
        format!("{:?}", K::of_codes(p, &[c], &[])),
        "of_codes {i} {b:?}"
    );
    assert_eq!(
        format!("{:?}", A::of(p)),
        format!("{:?}", K::of(p)),
        "of {i} {b:?}"
    );
}
fn scale() {
    let mut p = plan();
    for n in [2000, 8000, 32000, 64000] {
        let keys = (0..n)
            .map(|i| format!(r#""k{i}":0"#))
            .collect::<Vec<_>>()
            .join(",");
        for suffix in ["", r#","k0":1"#] {
            let doc = format!("{{{keys}{suffix}}}");
            let t = Instant::now();
            let x = a::surface_record::decode(&p, TypesId(6), Some(&doc));
            let rust = t.elapsed();
            let t = Instant::now();
            let y = k::surface_record::decode(&p, TypesId(6), Some(&doc));
            let elapsed = t.elapsed();
            assert_eq!(x, y, "keys {n} {suffix}");
            println!(
                "keys {n} duplicate={} Rust {rust:?} K {elapsed:?}",
                !suffix.is_empty()
            );
        }
    }
    for n in [1000u32, 2000, 4000, 8000, 16000] {
        let mut b = vec![];
        for i in (0..n).rev() {
            b.push(6);
            b.extend(i.to_le_bytes())
        }
        b.push(40);
        code(&mut p, &b);
        let t = Instant::now();
        let x = a::row_deps::row_dependencies(&p, RegionsId(0));
        let rust = t.elapsed();
        let t = Instant::now();
        let y = k::row_deps::row_dependencies(&p, RegionsId(0));
        let elapsed = t.elapsed();
        assert_eq!(x.inputs.len(), n as usize);
        assert_eq!(format!("{x:?}"), format!("{y:?}"));
        println!("descending slots {n} Rust {rust:?} K {elapsed:?}");
    }
}
mod floats;
fn main() {
    floats::compare();
    let mut r = Rng(0x5eed12345678);
    println!("seed {:x}", r.0);
    scale();
    let mut scalars = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = format!("{ch}device.camera");
        assert_eq!(
            a::device::is_device_line(&s),
            k::device::is_device_line(&s),
            "white space {ch:?}"
        );
        scalars += 1;
    }
    println!("Unicode scalars {scalars}");
    let p = values::sample();
    let mut wire = values::sample();
    let mut scan = plan();
    let a = a::delivery::Delivery::default();
    let b = k::delivery::Delivery::default();
    let mut rounds = 0;
    for i in 0..1_000_000 {
        delivery(i, &mut r, &a, &b);
        device(i, &mut r);
        surface(i, &mut r, &p);
        tools(i, &mut r);
        placeholder(i, &mut r, &mut wire);
        plans(i, &mut r, &mut scan);
        let s = match i % 64 {
            0 => r.pick(&a::orientation::WORDS).to_owned(),
            1 => r.pick(&["continuous", "folded", "tent"]).to_owned(),
            _ => format!("{}{}", r.atom(), r.next()),
        };
        assert_eq!(
            a::orientation::types(&s),
            k::orientation::types(&s),
            "orientation {i} {s:?}"
        );
        assert_eq!(
            format!("{:?}", a::viewport::Posture::from_keyword(&s)),
            format!("{:?}", k::viewport::Posture::from_keyword(&s)),
            "posture {i} {s:?}"
        );
        rounds += 1;
    }
    println!("rounds {rounds}");
}
