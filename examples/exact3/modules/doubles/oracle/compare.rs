use exact_module_door::Binding;
use exact_module_doubles as port;
use exact_module_schema::*;
use serde_json::{Value, json};
fn main() {
    let schema = sample_schema();
    let mut seed = 0xa5cf8b11d021u64;
    let mut count = 0;
    for i in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let name = format!(
            "{}{}{}",
            (seed as u8) as char,
            ["\0", "'\\", "\"", "🦋", "}:\n[{}", "", "\r\n", "\t"][i % 8],
            seed
        );
        let mut s = schema.clone();
        s.package_id = name.clone();
        s.operations[0].name = name.clone();
        if i % 13 == 0 {
            s.operations.push(s.operations[0].clone());
            s.operations.last_mut().unwrap().result = TypeRef::Unit;
        }
        let mut a = port::L0Interpreter::new(s.clone());
        let mut b = rust_ref::L0Interpreter::new(s.clone());
        let mut v = json!({name.clone():[seed,false, null, {},[], -0.0]});
        for _ in 0..(if i % 99991 == 0 { 136 } else { i % 4 }) {
            v = Value::Array(vec![v]);
        }
        macro_rules! set { ($case:ident $(,$arg:expr)?) => {{
            a.set_override(&name,port::L0Outcome::$case $(($arg))?);
            b.set_override(&name,rust_ref::L0Outcome::$case $(($arg))?);
        }}}
        if i % 4 != 1 {
            set!(Value, v.clone());
        }
        if i % 4 == 2 {
            set!(Timeout);
        }
        let key = if i % 9 == 1 { "" } else { &name };
        assert_eq!(
            format!("{:?}", a.evaluate_operation(key)),
            format!("{:?}", b.evaluate_operation(key)),
            "seed={seed} key={key:?}"
        );
        assert_eq!(
            a.emit_web_l0_module(),
            b.emit_web_l0_module(),
            "seed={seed} key={name:?}"
        );
        let series = vec![(seed, v), (0, json!(name))];
        a.set_stream_series(key, series.clone());
        b.set_stream_series(key, series);
        assert_eq!(
            a.drain_stream_samples(key, 0, seed),
            b.drain_stream_samples(key, 0, seed),
            "seed={seed}"
        );
        let ty = match i % 4 {
            0 => TypeRef::Named { name: name.clone() },
            1 => TypeRef::Named {
                name: "Item".into(),
            },
            2 => TypeRef::Int {
                min: Some(seed as i64),
                max: None,
            },
            _ => TypeRef::Float {
                min: Some(f64::from_bits(seed)),
                max: None,
            },
        };
        assert_eq!(
            port::default_value_for_type(&s, &ty),
            rust_ref::default_value_for_type(&s, &ty),
            "seed={seed}, ty={ty:?}"
        );
        let binding = [Binding::Real, Binding::Double, Binding::Fixture][i % 3];
        let version = seed.to_string();
        assert_eq!(
            port::ProtocolAssumption {
                package_id: name.clone(),
                version: version.clone(),
                binding: binding.clone()
            }
            .receipt_line(),
            rust_ref::ProtocolAssumption {
                package_id: name.clone(),
                version,
                binding
            }
            .receipt_line(),
            "seed={seed}"
        );
        count += 1;
    }
    println!(
        "{}",
        json!({"default_value_for_type":count,"evaluate_operation":count,"emit_web_l0_module":count,"drain_stream_samples":count,"receipt_line":count})
    );
}
