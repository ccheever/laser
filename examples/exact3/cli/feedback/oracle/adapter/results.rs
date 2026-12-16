fn feedback_result(op: u32, a: &str, b: &str, c: &str) -> Outcome {
    let (data, text) = feedback_parts(op, a, b, c);
    match data {
        Some(v) => Outcome::new(v, text),
        None => malformed(text),
    }
}
fn feedback_parts(op: u32, a: &str, b: &str, c: &str) -> (Option<serde_json::Value>, String) {
    let mut cap = a.len() + b.len() + c.len() + 160;
    loop {
        let mut d = vec![0; cap];
        let mut display = vec![0; cap];
        let mut size = [0];
        let n = k::xcli_feedback_result(
            op,
            a.as_bytes(),
            b.as_bytes(),
            c.as_bytes(),
            &mut d,
            &mut display,
            &mut size,
        )
        .unwrap();
        if n == -1 {
            cap *= 2;
            continue;
        }
        display.truncate(size[0] as usize);
        let text = String::from_utf8(display).unwrap();
        if n == 0 {
            return (None, text);
        }
        return (
            Some(serde_json::from_slice(&d[..n.try_into().unwrap()]).unwrap()),
            text,
        );
    }
}
