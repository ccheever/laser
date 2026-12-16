use exact_module_door::Binding;
use exact_module_doubles as port;
use exact_module_schema::*;
use serde_json::{json, Value};
fn main() {
    for bound in [
        0,
        1,
        u32::MAX as usize,
        usize::MAX - 2,
        usize::MAX - 1,
        usize::MAX,
    ] {
        let input = [1, 2, 3, 4];
        assert_eq!(
            port::bounded_reorder_schedules(&input, bound),
            rust_ref::bounded_reorder_schedules(&input, bound),
            "bound={bound}"
        );
    }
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
                min: Some(match i {
                    3 => -0.0,
                    7 => 0.0,
                    11 => f64::INFINITY,
                    15 => f64::NEG_INFINITY,
                    19 => f64::NAN,
                    23 => f64::from_bits(1),
                    _ => f64::from_bits(seed),
                }),
                max: Some(match i {
                    3 => f64::NAN,
                    7 => f64::INFINITY,
                    11 => -0.0,
                    15 => f64::from_bits(1),
                    19 => f64::NEG_INFINITY,
                    23 => 0.0,
                    _ => f64::from_bits(seed.rotate_left(31)),
                }),
            },
        };
        let value = port::default_value_for_type(&s, &ty);
        let expected = rust_ref::default_value_for_type(&s, &ty);
        assert_eq!(value, expected, "seed={seed}, ty={ty:?}");
        if let TypeRef::Float { min: Some(x), .. } = ty {
            if x.is_finite() {
                assert_eq!(
                    value.as_f64().unwrap().to_bits(),
                    expected.as_f64().unwrap().to_bits(),
                    "seed={seed}"
                );
            } else {
                assert!(value.is_null(), "seed={seed}");
            }
        }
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
