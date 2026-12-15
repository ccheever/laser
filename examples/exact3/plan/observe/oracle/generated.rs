include!("pairs.rs");
#[path = "adapter/wire.rs"]
#[allow(dead_code)]
mod wire;
use exact_plan::{builder::PlanBuilder, Plan, TypeKind, TypesId, Value};
use exact_plan_observe as stock;
fn bits(v: Option<Value>) -> Option<(Vec<u32>, Vec<u8>)> {
    let mut rows = vec![];
    let mut text = vec![];
    wire::pack(&v?, &mut rows, &mut text).unwrap();
    for r in rows.chunks_exact_mut(3) {
        if r[0] == 0 && f64::from_bits((r[2] as u64) << 32 | r[1] as u64).is_nan() {
            r[1] = 0;
            r[2] = 0x7ff80000;
        }
    }
    Some((rows, text))
}
fn observed(
    p: &Plan,
    t: TypesId,
    s: &str,
    k: bool,
) -> (Option<(Vec<u32>, Vec<u8>)>, Option<usize>) {
    let mut at = None;
    let f = |i| at = Some(i);
    let v = if k {
        candidate::decode_observed(p, t, s, f)
    } else {
        stock::decode_observed(p, t, s, f)
    };
    (bits(v), at)
}
fn main() {
    let mut pairs = Pairs::default();
    let mut b = PlanBuilder::default();
    let n = b.primitive(TypeKind::Number);
    let flag = b.primitive(TypeKind::Bool);
    let text = b.primitive(TypeKind::String);
    let opt = b.option(n);
    let list = b.list_with_maximum(opt, std::num::NonZeroU32::new(2));
    let rec = b.record("Row", &[("name", text), ("values", list)]);
    let flags = b.list(flag);
    b.slot("root", rec, Default::default());
    let p = b.plan();
    pairs.pair("schema", (), stock::state_schema(p), || {
        candidate::state_schema(p)
    });
    for count in [65534, 65535, 65536, 65537] {
        let s = format!("[{}true]", "true,".repeat(count - 1));
        pairs.pair("limit", count, observed(p, flags, &s, false), || {
            observed(p, flags, &s, true)
        });
    }
    let mut g = Seed(781056);
    for i in 0..1_000_000 {
        let ws = ["", " ", "\t", "\n", "\r\n", "\x0c", "\x0b"];
        let parts = [
            "",
            "\\t",
            "\\n",
            "\\u+041",
            "\\u0000",
            "\\ud800",
            "\\udfff",
            "\\uD83D\\uDE00",
            "\\/",
            "\\\"",
            "\\\\",
            "\\x",
            "é",
            "🦀",
            "\n",
            "\0",
        ];
        let q = format!(
            "\"{}{}{}{}\"",
            g.one(&parts),
            char::from_u32((i % 256) as u32).unwrap(),
            g.pick(100000),
            g.one(&parts)
        );
        let num = if g.pick(4) == 0 {
            g.one(&[
                "\"NaN\"",
                "\"-Infinity\"",
                "\"Infinity\"",
                "1e",
                "-0",
                "01",
                "5e-324",
                "1.",
                "+1",
                ".2",
            ])
            .to_string()
        } else {
            format!(
                "{}{}.{}e{}{}",
                g.one(&["", "-", "+"]),
                g.pick(100000),
                g.pick(10000),
                g.one(&["", "+", "-"]),
                g.pick(380)
            )
        };
        let array = format!(
            "[{}{}{}{}]",
            g.one(&ws),
            num,
            g.one(&[",null", ",", ",2,3", ""]),
            g.one(&ws)
        );
        let (ty, value) = match g.pick(6) {
            0 => (n, num),
            1 => (opt, g.one(&["null", &num]).to_string()),
            2 => (
                flag,
                g.one(&["true", "false", "falsez", "null"]).to_string(),
            ),
            3 => (text, q.clone()),
            4 => (list, array),
            _ => (rec, format!("[{q},{array}]")),
        };
        let s = format!(
            "{}{}{}{}",
            g.one(&ws),
            value,
            g.one(&ws),
            g.one(&["", "", "", "x"])
        );
        let mut raw = s.as_bytes().to_vec();
        let mut string = q.as_bytes().to_vec();
        if i % 4 == 0 || i < 256 {
            for v in [&mut raw, &mut string] {
                let at = if i < 256 { 0 } else { g.pick(v.len()) };
                v[at] = if i < 256 { i as u8 } else { g.pick(256) as u8 };
            }
        }
        if i % 11 == 0 {
            raw.truncate(g.pick(raw.len() + 1));
            string.truncate(g.pick(string.len() + 1));
        }
        pairs.pair(
            "decode",
            (ty, &raw),
            bits(stock::decode(p, ty, &raw)),
            || bits(candidate::decode(p, ty, &raw)),
        );
        pairs.pair("observed", (ty, &s), observed(p, ty, &s, false), || {
            observed(p, ty, &s, true)
        });
        pairs.pair("string", &string, stock::decode_string(&string), || {
            candidate::decode_string(&string)
        });
        if i < 1000 {
            let mut out = String::new();
            stock::quote_json(&s, &mut out);
            pairs.pair("quote", &s, out, || {
                let mut out = String::new();
                candidate::quote_json(&s, &mut out);
                out
            });
            let v = Value::str(&s);
            let mut out = String::new();
            stock::encode(&v, &mut out);
            pairs.pair("encode", &s, out, || {
                let mut out = String::new();
                candidate::encode(&v, &mut out);
                out
            });
        }
    }
    pairs.report();
}
