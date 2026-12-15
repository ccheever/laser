pub fn schedule<E: Engine>(e: E, name: &str, n: usize) -> Run {
    let mut ops = [0; 16];
    let len = crate::k::cc_schedule(name.as_bytes(), &mut ops).unwrap();
    assert_ne!(len, u32::MAX, "no schedule {name}");
    let mut d = Driver::new(e);
    for &op in &ops[..len as usize] {
        match op {
            b'o' => d.open("/"),
            b'd' => d.open("/notes/1"),
            b'm' => d.open("/nowhere"),
            b'1' => d.press("row-1"),
            b'2' => d.press("row-2"),
            b'h' => d.press("not-found-home"),
            b's' => d.press("save"),
            b'b' => d.back(),
            b't' => d.type_into("title", "Note 1x"),
            b'T' => d.type_into("title", "Typed"),
            b'l' | b'x' | b'D' => d.reply("/notes", Answer::Ok(&list(n, op == b'x')), op == b'D'),
            b'?' => d.reply("/notes", Answer::Ok(br#"[{"id":1,"title":7}]"#), false),
            b'a' => d.reply("/notes/1", Answer::Ok(ONE), false),
            b'A' => d.reply("/notes/1", Answer::Ok(ONE_X), false),
            b'c' => d.reply(
                "/notes/2",
                Answer::Ok(br#"{"id":2,"title":"Note 2"}"#),
                false,
            ),
            b'f' => d.reply("/notes/1", Answer::Status(503), false),
            b'F' => d.reply("/notes/1", Answer::Status(500), false),
            b'E' => d.reply("/notes/1", Answer::Failed(FailureKind::Network), false),
            _ => panic!(),
        }
    }
    d.finish()
}
