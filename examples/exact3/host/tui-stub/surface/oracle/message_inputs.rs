fn check_message(i: usize, raw: &[u8], arity: u32, stock: &ArgAnswer) {
    use exact_plan::{Value as V, bytes::Reader};
    let [_, x, y, n] = stock.progress;
    let (decode, code, a, b, want) = match V::decode(&mut Reader::new(raw)) {
        Err(e) => (
            true,
            stock.code,
            x as u32,
            y as u32,
            format!("decode call args: {e:?}"),
        ),
        Ok(_) if stock.code == u32::MAX - 1 => (
            true,
            stock.code,
            arity,
            n as u32,
            format!("expected {arity} argument(s), got {n}"),
        ),
        Ok(V::List(items)) if items.is_empty() => (
            true,
            u32::MAX - 1,
            1,
            0,
            "expected 1 argument(s), got 0".into(),
        ),
        Ok(v) => {
            let mut queue: Vec<&V> = match &v {
                V::List(items) => items.iter().collect(),
                other => vec![other],
            };
            let index = i % stock.heads.len();
            for cursor in 0..index {
                match queue[cursor] {
                    V::List(items) | V::Record(items) => queue.extend(items.iter()),
                    V::Option(Some(inner)) => queue.push(inner),
                    _ => (),
                }
            }
            let kind = (i % 7) as u32;
            let name = [
                "Number", "Bool", "String", "Unit", "Option", "List", "Record",
            ][kind as usize];
            (
                false,
                15,
                kind,
                index as u32,
                format!(
                    "plan arg type mismatch: expected {name}, got {:?}",
                    queue[index]
                ),
            )
        }
    };
    let mut dst = vec![0; want.len()];
    let len = messages::ffi::tui_wire_message(decode, code, a, b, raw, &[], &mut dst).unwrap();
    assert_eq!(len as usize, want.len(), "message {i} {raw:?} {want}");
    assert_eq!(
        std::str::from_utf8(&dst).unwrap(),
        want,
        "message {i} {raw:?}"
    );
}
