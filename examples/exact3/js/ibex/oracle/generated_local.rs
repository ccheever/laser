use super::*;

// Compare the operation selector with the original Host, including its
// error precedence. JSON conversion belongs to Rust in both executions.
#[test]
fn generated_local_request() {
    let mut host = Host::default();
    let empty = Value::list(Vec::new()).to_bytes();
    let mut good = 0;
    let mut refused = 0;
    let mut seed = 0x9a25_91f1_8745_aa31u64;
    for i in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let op = match seed % 8 {
            0 => "poll".into(),
            1 => format!("poll{seed}"),
            2 => format!("local/m{seed}"),
            3 => format!("local/m#{seed}#x"),
            4 => "#".into(),
            5 => format!("é{seed}#\0"),
            _ => format!("local/m#{seed}"),
        };
        let options = seed & 0x80 != 0;
        let known = seed & 0x30 != 0;
        let text = if options { (seed % 1000).to_string() }
                   else if seed & 0x400 != 0 { "{}".into() }
                   else { format!("{{ {i} }}") };
        host.allowed.clear();
        host.pending.clear();
        host.requests.clear();
        host.response = Some("ready".into());
        if known {
            host.allowed.insert(op.clone(), (options.then_some(Shape::Number), Shape::Unit));
        }
        let expected = match host.request(&op, &text) {
            Ok(s) if s == "ready" => 1,
            Err(e) if e == format!("undeclared operation {op}") => 2,
            Err(e) if e == "invalid local operation" => 3,
            Err(e) if e == format!("{op} takes no arguments") => 4,
            Ok(_) if host.requests.last().unwrap().args == empty => 6,
            Ok(_) => 5,
            other => panic!("{i} {op:?} {text:?} {other:?}"),
        };
        let actual = crate::k::ibx_local_op(op.as_bytes(), text.as_bytes(), known, known && options).unwrap();
        assert_eq!(expected, actual, "local {i} {op:?} {text:?} {known} {options}");
        if matches!(expected, 2..=4) { refused += 1; } else { good += 1; }
    }
    assert!(good > 0 && refused > 0);
    println!("IBX_GENERATED local_op {good} {refused}");
}
