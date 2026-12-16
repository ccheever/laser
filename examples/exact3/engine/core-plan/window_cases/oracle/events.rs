// Rust retains the payload. This fingerprint binds a trace to ordered
// input values without allocating a second copy of a million-row list.
#[cfg(test)]
fn cp_window_cases_input(values: &[exact_plan::Value]) -> u64 {
    use exact_plan::Value;
    use std::hash::Hasher;

    fn add(h: &mut impl Hasher, v: &Value) {
        match v {
            Value::Number(x) => {
                h.write_u8(0);
                h.write_u64(x.to_bits());
            }
            Value::Bool(x) => h.write_u8(if *x { 1 } else { 2 }),
            Value::HeapStr(_) | Value::InlineStr(_) => {
                h.write_u8(3);
                let bytes = v.as_str().unwrap().as_bytes();
                h.write_u64(bytes.len() as u64);
                h.write(bytes);
            }
            Value::Unit => h.write_u8(4),
            Value::Option(None) => h.write_u8(5),
            Value::Option(Some(x)) => {
                h.write_u8(6);
                add(h, x);
            }
            Value::List(items) | Value::Record(items) => {
                h.write_u8(if matches!(v, Value::List(_)) { 7 } else { 8 });
                h.write_u64(items.len() as u64);
                for item in items.iter() {
                    add(h, item);
                }
            }
        }
    }

    let mut h = std::collections::hash_map::DefaultHasher::new();
    for value in values {
        add(&mut h, value);
    }
    h.finish()
}

#[cfg(test)]
fn cp_window_cases_event(args: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let thread = std::thread::current();
    if let Some(name) = thread.name().filter(|s| s.starts_with("state::list::")) {
        writeln!(std::io::stderr().lock(), "\nEVENT {name} {args}").unwrap();
    }
}
