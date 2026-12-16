pub(crate) fn view_id<S: DataSource>(r: &Runner<S>, test_id: &str) -> u32 {
    let result = original_view_id(r, test_id);
    let ids: Vec<_> = r
        .kernel()
        .find_by_test_id(test_id)
        .into_iter()
        .map(|key| r.kernel().node_by_key(key).unwrap().id)
        .collect();
    capture::write(serde_json::json!({"test":std::thread::current().name(),
        "op":"view_id", "key":test_id, "ids":ids, "answer":result}));
    result
}

pub(crate) fn text_of<S: DataSource>(r: &Runner<S>, test_id: &str) -> String {
    let result = original_text_of(r, test_id);
    let first = r.kernel().find_by_test_id(test_id)[0];
    let node = r.kernel().node_by_key(first).unwrap();
    let mut fields = vec![node.props.str(PropId::Text).map(str::to_owned)];
    for id in node.children() {
        fields.push(
            r.kernel()
                .node(id)
                .and_then(|n| n.props.str(PropId::Text).map(str::to_owned)),
        );
    }
    capture::write(serde_json::json!({"test":std::thread::current().name(),
        "op":"text_of","key":test_id,"fields":fields,"answer":result}));
    result
}

#[test]
fn vnext_source_probes() {
    for name in ["", "fetch", "a\0β", "🦀"] {
        let Err(DataError::Unavailable(answer)) = EmptySource.query(name, &[]) else {
            panic!()
        };
        capture::write(
            serde_json::json!({"test":"vnext_source_probes","op":"query","name":name,"answer":answer}),
        );
    }
    let mut seed = 1223u32;
    for n in 0..24 {
        let mut s = String::from("component App:\n  view:\n    text ");
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(
                [
                    "?", " ", "123px", "😀", "\r\n", "===", "/-", "`t`", "#abc", "\0", "(", ")",
                ][(seed >> 16) as usize % 12],
            );
        }
        let _ = capture::compile(&s);
    }
}
