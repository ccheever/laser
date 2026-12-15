// Link the pinned library and the independently named adapter into one
// process. Compare each observation before generating another input.
use adapted as port;
use exact_js_value as reference;
use exact_plan::{TypeKind, Value, builder::PlanBuilder};
use std::{cell::RefCell, fmt::Write, time::Instant};

const SEED: u64 = 0xa3d5_c982_82f1_1b67;
struct Rng(u64);
impl Rng {
    fn draw(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn choose(&mut self, n: usize) -> usize {
        (self.draw() % n as u64) as usize
    }
    fn json(&mut self, out: &mut String, depth: usize) {
        let k = self.choose(if depth == 0 { 7 } else { 10 });
        match k {
            0 => out.push_str(["true", "false", "null"][self.choose(3)]),
            1 => write!(out, "{}", self.draw()).unwrap(),
            2 => write!(
                out,
                "-{}.{}e{}",
                self.draw() % 1000,
                self.draw(),
                self.choose(700) as i32 - 350
            )
            .unwrap(),
            3 => out.push_str(
                [
                    "-0",
                    "0.01",
                    "5e-324",
                    "1e309",
                    "-9223372036854775809",
                    "18446744073709551616",
                    "1.7976931348623157e308",
                    "1e-100000",
                ][self.choose(8)],
            ),
            4 => out.push_str(
                [
                    r#""""#,
                    r#""\uD83C\uDF42""#,
                    r#""\u0000\t""#,
                    r#""x\\\/\"""#,
                ][self.choose(4)],
            ),
            5 => write!(out, "\"é€🍂{}\"", self.draw()).unwrap(),
            6 => write!(
                out,
                "\"{}\"",
                "a".repeat([0, 1, 39, 40, 41, 63, 64, 65, 127, 128, 255][self.choose(11)])
            )
            .unwrap(),
            _ => {
                out.push(if k == 7 { '[' } else { '{' });
                for i in 0..self.choose(4) {
                    if i > 0 {
                        out.push_str(", \n");
                    }
                    if k != 7 {
                        write!(
                            out,
                            "\"{}\":",
                            ["n", "n", "value", "a/b", "~", ""][self.choose(6)]
                        )
                        .unwrap();
                    }
                    self.json(out, depth - 1);
                }
                out.push(if k == 7 { ']' } else { '}' });
            }
        }
    }
}
fn canonical(v: Result<Value, String>) -> Result<Vec<u8>, String> {
    v.map(|v| v.to_bytes())
}
macro_rules! observation {
    ($api:ident, $shape:expr, $rows:expr, $text:expr, $raw:expr, $env:expr, $plan:expr, $id:expr) => {{
        use $api::{
            declared, from_json_text, json, reply_from_json_slice, reply_from_json_text,
            reply_reusing,
        };
        let syntax = |e: json::Error| (format!("{e:?}"), e.to_string());
        let parse = json::parse($raw)
            .map(|j| (format!("{j:?}"), j.text()))
            .map_err(syntax);
        let lean = json::reply($raw, $shape)
            .map(|r| (r.fields.text(), r.value.map(canonical)))
            .map_err(syntax);
        let answer = |r: $api::Reply| (r.fields.to_string(), canonical(r.value));
        let bytes = reply_from_json_slice($raw, $shape)
            .map(answer)
            .map_err(syntax);
        let reply = reply_from_json_text($env, $shape)
            .map(answer)
            .map_err(syntax);
        let reused = reply_reusing($env, $shape, $rows)
            .map(answer)
            .map_err(syntax);
        let val = canonical(from_json_text($text, $shape));
        let projection = declared::project($plan, &$plan.fetches[0], $id, $raw)
            .map(|v| v.to_bytes())
            .map_err(|e| match e {
                declared::Error::Shape(m) => (0, m, String::new()),
                declared::Error::Data(m, c) => (1, m, c),
                declared::Error::Unavailable(m) => (2, m, String::new()),
            });
        (
            parse,
            lean,
            bytes,
            reply,
            reused,
            $rows.borrow().len(),
            val,
            projection,
        )
    }};
}
// Compare generated native data and the raw numeric entry separately.
// A NaN's payload is platform-specific. Every other result keeps its bits.
macro_rules! conversions {
    ($api:ident, $v:expr, $ty:expr, $float:expr) => {{
        use $api::json::{self, Json, Number};
        let j = Json::from($v);
        let f = Json::Number(Number::Float($float));
        let bits = f.as_f64().map(|n| {
            if n.is_nan() {
                f64::NAN.to_bits()
            } else {
                n.to_bits()
            }
        });
        let item = Value::Number($float);
        (
            canonical($api::from_json($v, $ty)),
            canonical($api::project_json($v, $ty)),
            canonical(json::decode(&j, $ty)),
            $api::declared::graphql_error($v),
            json::encode(&item, $ty).map(|v| v.text()),
            $api::to_json(&item, $ty).map(|v| v.to_string()),
            f.text(),
            bits,
        )
    }};
}

macro_rules! layout {
    ($api:ident) => {{
        use $api::slab::{ColumnKind::*, SlabLayout};
        SlabLayout::from_fields(
            None,
            vec![
                ("text".into(), String, false),
                ("flag".into(), Bool, false),
                ("x".into(), F64, false),
            ],
        )
        .unwrap()
    }};
}
macro_rules! slab_results {
    ($api:ident, $b:expr, $layout:expr, $i:expr) => {{
        use $api::slab::{SlabView, decode_rows};
        let index = if $i % 23 == 0 { 1usize << 32 } else { 0 };
        let decoded = decode_rows($b, $layout)
            .map(|rows| rows.iter().map(Value::to_bytes).collect::<Vec<_>>());
        let view = SlabView::open($b, $layout).map(|v| {
            (
                v.len(),
                v.slab_id(),
                v.flags(),
                v.pool_utf16_len(),
                v.str_at(index, 0),
                v.bool_at(index, 1),
                v.f64_at(index, 2).map(|x| x.map(f64::to_bits)),
                v.is_null(index, 0),
                v.row_meta(index).map(|m| (m.key_hash, m.row_rev, m.flags)),
                canonical(v.decode_row(index)),
            )
        });
        (decoded, view)
    }};
}
fn calls(name: &str) -> usize {
    port::counts()
        .into_iter()
        .find(|(n, _)| *n == name)
        .unwrap()
        .1
}
macro_rules! scale {
    ($api:ident, $n:expr) => {{
        use $api::{Shape, json, slab::*};
        let mut object = json::Object::new();
        let mut values = Vec::new();
        let mut body = String::from("{\"value\":[");
        for i in 0..$n {
            let key = format!("{i:06}");
            object.insert(key.clone(), json::Json::from(i as u64));
            let s = format!("{key}🍂{}", "x".repeat(64));
            values.push(Value::record(vec![Value::str(&s)]));
            if i > 0 {
                body.push(',');
            }
            write!(body, "{{\"s\":\"{s}\"}}").unwrap();
        }
        body.push_str("]}");
        let ty = Shape::list(Shape::record(vec![("s".into(), Shape::String)]));
        let layout =
            SlabLayout::from_fields(None, vec![("s".into(), ColumnKind::String, false)]).unwrap();
        let b = encode_rows(&values, &layout, StringOffsetUnit::Utf16CodeUnits).unwrap();
        let view = SlabView::open(&b, &layout).unwrap();
        let opens = calls("jv_open_loan");
        let probes = calls("jv_member");
        let start = Instant::now();
        let keys: Vec<_> = (0..$n)
            .map(|i| object.get(&format!("{i:06}")).unwrap().as_u64().unwrap())
            .collect();
        let get = start.elapsed();
        let start = Instant::now();
        let strings: Vec<_> = (0..$n)
            .map(|i| view.str_at(i, 0).unwrap().unwrap().to_owned())
            .collect();
        let read = start.elapsed();
        assert_eq!(opens, calls("jv_open_loan"));
        let comparisons = calls("jv_member") - probes;
        assert!(comparisons <= $n * (usize::BITS - $n.leading_zeros()) as usize);
        let rows = RefCell::default();
        let start = Instant::now();
        let replies: Vec<_> = (0..2)
            .map(|_| {
                $api::reply_reusing(&body, &ty, &rows)
                    .unwrap()
                    .value
                    .unwrap()
                    .to_bytes()
            })
            .collect();
        let kept = rows.borrow().len();
        eprintln!(
            "{} n={} get={get:?} read={read:?} reuse={:?} probes={comparisons}",
            stringify!($api),
            $n,
            start.elapsed()
        );
        (keys, strings, kept, replies)
    }};
}

fn main() {
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    for n in [200usize, 800, 3200] {
        assert!(
            scale!(reference, n) == scale!(port, n),
            "scaling results differ at {n}"
        );
    }
    let mut rng = Rng(SEED);
    let mut builder = PlanBuilder::new(0, 0);
    let id = builder.primitive(TypeKind::Number);
    let source = builder.source("demo", &[], id);
    builder.fetch(source, "GET", "x", "x", &[], &[], "graphql", "", "/value");
    let plan = builder.plan();
    let tree = serde_json::json!({"a/b":[0,1,2],"~":{"":"ok"},"":[1],"errors":[{"message":"x"}]});
    let left = layout!(reference);
    let right = layout!(port);
    let rows_l = RefCell::default();
    let rows_r = RefCell::default();
    macro_rules! shapes {
        ($api:ident) => {{
            use $api::Shape::*;
            [
                $api::Shape::list($api::Shape::record(vec![("s".into(), String)])),
                Number,
                Bool,
                String,
                Unit,
                $api::Shape::option(Number),
                $api::Shape::list(Number),
            ]
        }};
    }
    let a = shapes!(reference);
    let b = shapes!(port);
    let mut completed = 0usize;
    let mut valid = 0usize;
    let mut slabs = 0usize;
    for i in 0..count {
        let mut text = String::new();
        rng.json(&mut text, 3);
        if i % 4096 < 4 {
            let n = [126, 127, 128, 129][i % 4];
            text = format!("{}{}{}", "[".repeat(n), i, "]".repeat(n));
        }
        let shape = rng.choose(a.len());
        let x = rng.draw();
        let mut env = match i % 8 {
            0 => format!("{{\"value\":[{{\"s\":\"{x}{}\"}}]}}", "x".repeat(64)),
            1 => format!("{{\"value\":null,\"value\":{text},\"n\":{x}}}"),
            2 => format!("{{\"value\":{text},\"errors\":[{{\"message\":\"{x}\"}}]}}"),
            _ => format!("{{\"t\":{i},\"value\":{text}}}"),
        };
        if i % 5 == 0 {
            let token = [
                "[",
                ":",
                ",",
                "\n",
                "\"\\uD800\"",
                "\"\\uDC00\"",
                "\"\\q\"",
                "1e+",
                "01",
                "\0",
                "\u{1f}",
                "}",
                "true false",
            ][rng.choose(13)];
            text.push_str(token);
            env.pop();
            env.push_str(token);
        }
        let mut raw = if i % 3 == 0 {
            text.as_bytes()
        } else {
            env.as_bytes()
        }
        .to_vec();
        if i % 4 == 0 {
            let pos = rng.choose(raw.len() + 1);
            raw.insert(pos, (i / 4 % 256) as u8);
        } else if i % 11 == 0 {
            raw.truncate(rng.choose(raw.len() + 1));
        }
        let expected = observation!(reference, &a[shape], &rows_l, &text, &raw, &env, plan, id);
        let actual = observation!(port, &b[shape], &rows_r, &text, &raw, &env, plan, id);
        assert_eq!(
            expected, actual,
            "seed {SEED:x} case {i} shape {shape} text={text:?} env={env:?} raw={raw:?}"
        );
        valid += usize::from(expected.0.is_ok());
        let token = match i % 9 {
            0 => format!("0{x}"),
            1 => format!("-{x}"),
            2 => format!("{x}0"),
            3 => format!("+{x}"),
            4 => format!("é{x}"),
            5 => format!("{}", x % 5),
            6 => String::new(),
            _ => x.to_string(),
        };
        assert_eq!(
            reference::declared::array_index(&token),
            port::declared::array_index(&token),
            "case {i} {token:?}"
        );
        let pointer = match i % 8 {
            0 => format!("/a~1b/{token}"),
            1 => "/~0/".into(),
            2 => format!("/{token}/~2"),
            3 => format!("//{token}"),
            4 => format!("/errors/{}/message", x % 3),
            5 => format!("/~01/{x}"),
            6 => format!("bad{x}"),
            _ => String::new(),
        };
        assert_eq!(
            reference::declared::pointer(&tree, &pointer),
            port::declared::pointer(&tree, &pointer),
            "case {i} {pointer:?}"
        );
        let native = match i % 5 {
            0 => serde_json::json!({"errors":[{"message":token,"extensions":{"code":pointer}}]}),
            1 => serde_json::json!([{"s":token}]),
            2 => serde_json::json!(x),
            3 => serde_json::json!(text),
            _ => serde_json::json!([x, 0, i]),
        };
        let float = match i % 2048 {
            0 => -0.0,
            1 => 0.0,
            2 => f64::NAN,
            3 => f64::INFINITY,
            4 => f64::NEG_INFINITY,
            _ => f64::from_bits(x),
        };
        assert_eq!(
            conversions!(reference, &native, &a[shape], float),
            conversions!(port, &native, &b[shape], float),
            "case {i} tree={native} shape={shape} bits={:x}",
            float.to_bits()
        );
        let item = Value::record(vec![
            Value::str(&format!("{x}{}", ["", "a", "β", "🍂", "a🍂x"][i % 5])),
            Value::Bool(x & 1 != 0),
            Value::Number((x as i64) as f64 / 64.),
        ]);
        let units = if i % 2 == 0 {
            reference::slab::StringOffsetUnit::Utf16CodeUnits
        } else {
            reference::slab::StringOffsetUnit::Utf8Bytes
        };
        let mut wire = reference::slab::encode_rows(&[item], &left, units).unwrap();
        match i % 6 {
            0 => {}
            1 => wire.truncate(rng.choose(wire.len() + 1)),
            2 => wire.push(x as u8),
            _ => {
                let pos = rng.choose(wire.len());
                wire[pos] = (i / 6 % 256) as u8;
            }
        }
        let expected = slab_results!(reference, &wire, &left, i);
        let actual = slab_results!(port, &wire, &right, i);
        assert_eq!(expected, actual, "seed {SEED:x} case {i} slab={wire:?}");
        slabs += usize::from(expected.1.is_ok());
        completed += 1;
    }
    assert!(valid > 0 && valid < count && slabs > 0 && slabs < count);
    println!(
        "{{\"seed\":\"{SEED:x}\",\"cases_per_entry\":{completed},\"valid_json\":{valid},\"opened_slabs\":{slabs}}}"
    );
}
