// Compile the unchanged private serializer inside an oracle module so the
// harness can feed malformed data which real Publish values cannot carry.
#![allow(dead_code)]
use exact_game_host::Refusal;
fn refusal(s: &str) -> Refusal {
    Refusal(s.to_owned())
}
fn session_refusal(e: exact_game_session::Refusal) -> Refusal {
    Refusal(e.to_string())
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
mod reference {
    include!("../src/publications.rs");
    pub fn run() {
        use Shape::*;
        let shapes = [
            Bool,
            U8,
            U16,
            U32,
            U64,
            I8,
            I16,
            I32,
            I64,
            F32,
            F64,
            Str(exact_game_session::core::data::Cap(0)),
        ];
        for (i, shape) in shapes.iter().enumerate() {
            let width = [1, 1, 2, 4, 8, 1, 2, 4, 8, 4, 8, 4][i];
            let mut inputs = vec![
                vec![],
                vec![0; width],
                vec![255; width],
                vec![1; width],
                vec![0; width + 1],
                vec![0; width - 1],
            ];
            let mut high = vec![0; width];
            high[width - 1] = 128;
            inputs.push(high);
            if i == 9 {
                for v in [0.1f32, -3.0, f32::INFINITY, f32::MIN_POSITIVE] {
                    inputs.push(v.to_le_bytes().to_vec());
                }
            }
            if i == 10 {
                for v in [0.1f64, -3.0, f64::INFINITY, f64::MAX, f64::from_bits(1)] {
                    inputs.push(v.to_le_bytes().to_vec());
                }
            }
            if i == 11 {
                for s in [b"\"\\\0\r\t\x1f\x20".as_slice(), b"\xff", "Café".as_bytes()] {
                    let mut b = (s.len() as u32).to_le_bytes().to_vec();
                    b.extend(s);
                    inputs.push(b);
                }
            }
            for b in inputs {
                let mut r = Reader::new(&b);
                let mut text = Limited::default();
                let ok = plain(shape, &mut r, &mut text).is_ok() && r.finish().is_ok();
                println!(
                    "plain {i} {} {}",
                    crate::hex(&b),
                    if ok {
                        crate::hex(text.0.as_bytes())
                    } else {
                        "bad".into()
                    }
                );
            }
        }
        let p = Publications::new([Field("a", U8), Field("b", U8)]);
        for raw in [
            "{}",
            " { \"a\": [ 1, null ], \"b\":true } ",
            "{\"b\":1,\"a\":1.00,\"b\":2}",
            "{\"x\":{},\"\\u0061\":1e999}",
            "{\"a\":\"\\ud800\"}",
            "[]",
            "",
            "{",
            "{,}",
            "{\"a\":-}",
            "{\"a\":true,}",
            "{\"b\":1}x",
            "{\"a\":1 2}",
            "{\"a\":{\"nested\":[false]}}",
        ] {
            let result = p.read_snapshot(raw.as_bytes()).map(|values| {
                let mut s = String::new();
                object(&values, &mut s).unwrap();
                crate::hex(s.as_bytes())
            });
            println!(
                "json {} {}",
                crate::hex(raw.as_bytes()),
                result.unwrap_or_else(|_| "bad".into())
            );
        }
    }
}
fn main() {
    reference::run()
}
