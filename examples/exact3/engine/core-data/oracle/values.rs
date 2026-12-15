use exact_core_data::projection::{length_index, resource_at};
use exact_core_data::{finite, Call, Failure, Question, Work};

fn kbytes(bytes: &[u8]) -> String {
    format!(
        "b\"{}\"",
        bytes
            .iter()
            .map(|x| format!("\\x{x:02x}"))
            .collect::<String>()
    )
}
fn values() {
    for (i, (code, message, reason)) in [
        ("shape", "bad", ""),
        ("data", "🦊", "denied"),
        ("error", "it failed", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let v = Failure::option(Some(&Failure::new(code, message, reason))).to_bytes();
        println!("pub fn test_cd_failure_{i}() -> bool:\n\tvar dst: FixedArray[u8, 128]=fixed_new()\n\tlet n=cd_failure_new(code: {}, message: {}, reason: {}, edit dst: dst.as_mut_slice())\n\treturn n=={} and dst.as_slice().eq_at(0, {})",kbytes(code.as_bytes()),kbytes(message.as_bytes()),kbytes(reason.as_bytes()),v.len()-1,kbytes(&v[1..]));
    }
    for (i, x) in [
        0.,
        f64::NAN,
        f64::INFINITY,
        f64::MAX,
        -0.,
        f64::NEG_INFINITY,
    ]
    .into_iter()
    .enumerate()
    {
        let v = Value::record(vec![
            Value::str("abc"),
            Value::list(vec![Value::Bool(true), Value::some(Value::Number(x))]),
        ]);
        println!(
            "pub fn test_cd_finite_{i}() -> bool:\n\treturn cd_finite({})=={}",
            kbytes(&v.to_bytes()),
            finite(&v)
        );
    }
    for (i, cell) in [0, 1, 2, 4, 5, 9, 20].into_iter().enumerate() {
        println!("pub fn test_cd_cell_{i}() -> bool:\n\treturn cd_resource_at(slots: 1, cell: {cell})=={} and cd_length_index(has_field: true, field: {cell})=={}",resource_at(1,cell).map_or(u64::MAX, |v|v as u64),length_index(Some(cell)));
    }
}
fn questions() {
    let work = Work::Call(Call {
        target: "t".into(),
        source: "s".into(),
        args: vec![],
    });
    for (tag, q) in [
        (0, Question::Sample(Value::NONE)),
        (
            1,
            Question::Baked {
                args: vec![],
                value: Value::NONE,
            },
        ),
        (4, Question::Close),
        (5, Question::Unmount(Value::NONE)),
        (6, Question::Reuse { args: vec![] }),
        (
            7,
            Question::Rejected {
                args: vec![],
                cause: Failure::unspecified(),
            },
        ),
        (8, Question::Ask { args: vec![], work }),
    ] {
        println!("pub fn test_cd_question_{tag}() -> bool:\n\treturn cd_question_pending(tag: {tag}, list: false)=={} and cd_question_failed(tag: {tag}, list: false)=={} and cd_question_changed(tag: {tag}, changed: false)=={}",q.pending(),q.failed(),q.list_changed());
    }
}
