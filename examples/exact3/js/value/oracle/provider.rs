// Link the downstream K consumer with unmodified exact-js-value.
use exact_js_value::{Shape, from_json_text, to_json};
use exact_plan::{TypeKind, TypesId, Value, builder::PlanBuilder};
use std::{env, fs, rc::Rc};
#[allow(dead_code)]
mod plan;

const SEED: u64 = 0x4f93_0ba1_f69d_5731;

#[derive(Default)]
struct Probe {
    sample: Vec<u8>,
    calls: [usize; 3],
    bad: [usize; 3],
    saved: usize,
}

impl Probe {
    fn check(
        &mut self,
        op: u32,
        root: u32,
        spec: &[u8],
        input: &[u8],
        expected: Result<Vec<u8>, String>,
        save: bool,
    ) {
        let (status, want) = match expected {
            Ok(bytes) => (0u64, bytes),
            Err(e) => (1, e.into_bytes()),
        };
        let code = (status << 32) | want.len() as u64;
        let mut out = vec![0x5a; want.len() + 1];
        let actual = k::jv_provider(op, root, spec, input, &mut out[..want.len()]).unwrap();
        let i = self.calls[op as usize];
        assert!(
            code == actual && out[..want.len()] == want && out[want.len()] == 0x5a,
            "seed {SEED:x} case {i} op {op} root {root} spec={spec:?} input={input:?} expected {code:x} {want:?} got {actual:x} {out:?}"
        );
        if save {
            if !want.is_empty() {
                out.fill(0x5a);
                let short =
                    k::jv_provider(op, root, spec, input, &mut out[..want.len() - 1]).unwrap();
                assert!(
                    short == code && out.iter().all(|&b| b == 0x5a),
                    "short case {i} op {op}"
                );
            }
            self.sample.push(op as u8);
            self.sample.extend(root.to_le_bytes());
            self.sample.extend(code.to_le_bytes());
            for part in [spec, input, &want] {
                self.sample
                    .extend(u32::try_from(part.len()).unwrap().to_le_bytes());
                self.sample.extend(part);
            }
            self.saved += 1;
        }
        self.calls[op as usize] += 1;
        self.bad[op as usize] += status as usize;
    }
    fn shape(&mut self, p: &exact_plan::Plan, id: TypesId) {
        self.check(
            0,
            id.0,
            &plan::table(p),
            &[],
            Shape::from_plan(p, id).map(|_| vec![]),
            true,
        );
    }
    fn read(&mut self, ty: &Shape, root: u32, spec: &[u8], body: &[u8], save: bool) {
        let result = std::str::from_utf8(body)
            .map_err(|e| e.to_string())
            .and_then(|s| from_json_text(s, ty))
            .map(|v| v.to_bytes());
        self.check(1, root, spec, body, result, save);
    }
    fn write(&mut self, ty: &Shape, root: u32, spec: &[u8], v: &Value, save: bool) {
        let result = to_json(v, ty).and_then(|j| serde_json::to_vec(&j).map_err(|e| e.to_string()));
        self.check(2, root, spec, &v.to_bytes(), result, save);
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let path = args.next().unwrap();
    let count: usize = args.next().unwrap().parse().unwrap();
    let mut test = Probe::default();
    let mut builder = PlanBuilder::new(0, 0);
    let num = builder.primitive(TypeKind::Number);
    let boolean = builder.primitive(TypeKind::Bool);
    let text = builder.primitive(TypeKind::String);
    let unit = builder.primitive(TypeKind::Unit);
    let opt = builder.option(text);
    let list = builder.list_with_maximum(num, std::num::NonZeroU32::new(2));
    let rec = builder.record("Request", &[("z", opt), ("a", list), ("ok", boolean)]);
    let nested = builder.record("Reply", &[("item", rec)]);
    let p = builder.plan();
    let spec = plan::table(p);
    let ids = [num, boolean, text, unit, opt, list, rec, nested];
    let shapes = ids.map(|id| Shape::from_plan(p, id).unwrap());
    for id in ids {
        test.shape(p, id)
    }
    test.shape(p, TypesId(u32::MAX));
    let mut unnamed = p.clone();
    unnamed.fields[p.type_(rec).fields.start as usize].name.0 = u32::MAX;
    test.shape(&unnamed, rec);
    let empty = PlanBuilder::new(0, 0);
    test.shape(empty.plan(), TypesId(0));
    test.write(
        &shapes[2],
        text.0,
        &spec,
        &Value::str("\u{0000}\u{001f}"),
        true,
    );
    let mut broken = p.clone();
    broken.types[opt.0 as usize].elem = None;
    test.shape(&broken, opt);
    broken.types[opt.0 as usize].elem = Some(nested);
    test.shape(&broken, opt);
    broken.types[opt.0 as usize].elem = Some(TypesId(u32::MAX));
    test.shape(&broken, opt);
    let mut depth = num;
    for _ in 0..64 {
        depth = builder.option(depth)
    }
    test.shape(builder.plan(), depth);
    depth = builder.option(depth);
    test.shape(builder.plan(), depth);
    let forward = b"\x04\x01\x00\x00\x00\x02";
    test.read(&shapes[5], 0, forward, b"[1,-0,5e-324]", true);
    test.write(
        &shapes[5],
        0,
        forward,
        &Value::list(vec![Value::Number(1e30)]),
        true,
    );
    for raw in [
        b"".as_slice(),
        b"trux",
        b"null false",
        b"[1,]",
        b"{\"x\":1,}",
        b"\"\\q\"",
        b"\"\\uD800\"",
        b"\"\\uDC00\"",
        b"\"\\uD800\\uDC00\"",
        b"\"\\uD800\\u0000\"",
        b"\xf0\x91",
        b"\x80",
        b"ab\xe2\x80.",
        b"1\xf1\x80\x80!",
        b"\xed\xa0\x80",
        b"1e",
        b"01",
        b"1e309",
        b"-0",
        b"-0.0",
        b"18446744073709551615",
        b"18446744073709551616",
        b"-9223372036854775808",
        b"-9223372036854775809",
        b"5e-324",
        b"1.7976931348623157e308",
        br#"{"item":{"a":[0],"z":"x","ok":1}}"#,
        br#"{"item":{"a":[],"ok":false,"z":null,"more":0}}"#,
    ] {
        for slot in [0, 2, 7] {
            test.read(&shapes[slot], ids[slot].0, &spec, raw, true)
        }
    }
    for n in [126, 127, 128, 129] {
        let body = format!("{}0{}", "[".repeat(n), "]".repeat(n));
        test.read(&shapes[0], num.0, &spec, body.as_bytes(), true);
    }
    for x in [
        0.,
        -0.,
        1e-6,
        1e-5,
        1e15,
        1e16,
        f64::MAX,
        f64::from_bits(1),
        f64::INFINITY,
        f64::NAN,
    ] {
        test.write(&shapes[0], num.0, &spec, &Value::Number(x), true);
    }
    test.write(&shapes[6], rec.0, &spec, &Value::record(vec![]), true);
    let mut x = SEED;
    for i in 0..count {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let n = f64::from_bits(x);
        let tag = format!("é🍂{x}\n\t\\\"");
        let q = serde_json::to_string(&tag).unwrap();
        let xs = || Value::list(vec![Value::Number(n), Value::Number(-0.)]);
        let option = || Value::Option((x & 1 != 0).then(|| Rc::new(Value::str(&tag))));
        let row = || Value::record(vec![option(), xs(), Value::Bool(x & 2 == 0)]);
        let slot = i % 8;
        let item = match slot {
            0 => Value::Number(n),
            1 => Value::Bool(x & 1 != 0),
            2 => Value::str(&tag),
            3 => Value::Unit,
            4 => option(),
            5 => xs(),
            6 => row(),
            _ => Value::record(vec![row()]),
        };
        let body = match slot {
            0 => format!("-{}.{}e{}", x % 100, x, (x % 670) as i64 - 340),
            1 => (x & 1 != 0).to_string(),
            2 => q,
            3 => "null".into(),
            4 => {
                if x & 1 == 0 {
                    "null".into()
                } else {
                    q
                }
            }
            5 => format!("[{x},-0,0.125]"),
            6 => format!(r#"{{"z":7,"a":[{x}],"ok":true,"z":{q}}}"#),
            _ => format!(r#"{{"item":{{"z":null,"a":[{x}],"ok":false}}}}"#),
        };
        let mut bytes = body.into_bytes();
        match i % 11 {
            1 => bytes.insert(x as usize % (bytes.len() + 1), (i / 11 % 256) as u8),
            2 => bytes.truncate(x as usize % bytes.len()),
            3 => bytes.extend(b" trailing"),
            _ => {}
        }
        let target = if i % 13 == 0 { (slot + 1) % 8 } else { slot };
        test.read(&shapes[target], ids[target].0, &spec, &bytes, i < 384);
        test.write(&shapes[target], ids[target].0, &spec, &item, i < 384);
    }
    fs::write(path, test.sample).unwrap();
    println!(
        "{}",
        serde_json::json!({"calls":test.calls,"errors":test.bad,"vectors":test.saved,
        "seed":format!("{SEED:x}"),"iterations":count})
    );
}
