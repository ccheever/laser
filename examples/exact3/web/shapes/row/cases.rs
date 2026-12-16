use exact_plan::Value;
include!("field.rs");

fn push_record(data: &mut Vec<u8>, tag: u8, bytes: &[u8]) {
    data.push(tag);
    data.extend((bytes.len() as u32).to_le_bytes());
    data.extend(bytes);
}

fn expected(value: &Value, paths: &[u32], data: &mut Vec<u8>) -> Result<(), String> {
    let split = paths[0] as usize;
    let next = paths[1] as usize;
    let ids = paths.iter().map(|&x| x as usize).collect::<Vec<_>>();
    let Value::List(items) = field(value, &ids[2..split])? else {
        return Err("Row Markdown needs its declared list".into());
    };
    for item in items.iter() {
        let source = field(item, &ids[split..next])?
            .as_str()
            .ok_or("Row Markdown needs a text field")?;
        push_record(data, b'S', source.as_bytes());
        let mut key = String::new();
        exact_data_seam::encoding::value_json(field(item, &ids[next..])?, &mut key);
        push_record(data, b'K', key.as_bytes());
    }
    Ok(())
}

fn fixture(i: u32) -> (Vec<u32>, Value) {
    let row = Value::record;
    let list = Value::list;
    let s = Value::str;
    let key = match (i / 16) % 12 {
        0 => Value::Number(-0.0),
        1 => Value::some(Value::Number(f64::INFINITY)),
        2 => Value::Bool(true),
        3 => Value::Unit,
        4 => Value::Option(None),
        5 => s("x\0\t\n\r\u{8}\u{c}\"\\😀"),
        6 => row(vec![
            list(vec![Value::Number(-0.0), Value::Number(1.3e-30)]),
            s("r"),
        ]),
        7 => Value::Number(1e20),
        8 => Value::some(list(vec![])),
        9 => Value::Number(f64::NAN),
        10 => Value::Number(f64::from_bits(
            u64::from(i).wrapping_mul(0x9e3779b97f4a7c15),
        )),
        _ => Value::Bool(false),
    };
    let text = s(&format!("{}:x\0é", i));
    let pair = row(vec![text.clone(), key.clone()]);
    let direct = vec![2, 3, 0, 1];
    match i % 16 {
        0 => (direct, list(vec![])),
        1 => (direct, Value::Unit),
        2 => (vec![3, 4, 0, 0, 1], Value::Unit),
        3 => (vec![3, 4, 0, 0, 1], row(vec![])),
        4 => (direct, list(vec![Value::Unit])),
        5 => (direct, list(vec![row(vec![])])),
        6 => (direct, list(vec![row(vec![Value::Bool(false)])])),
        7 => (direct, list(vec![row(vec![text])])),
        8 => (vec![2, 3, 0, 0, 1], list(vec![pair])),
        9 => (direct, list(vec![pair, row(vec![s("# later")])])),
        10 => (
            vec![3, 4, 1, 0, 1],
            row(vec![Value::Unit, list(vec![pair])]),
        ),
        11 => (vec![2, 4, 0, 0, 0, 1], list(vec![row(vec![pair])])),
        12 => (direct, list(vec![row(vec![s(""), key])])),
        13 => (direct, list(vec![row(vec![s(&"🦀".repeat(73)), key])])),
        14 => (direct, list(vec![pair.clone(), pair])),
        _ => (vec![2, 2], list(vec![text])),
    }
}

fn main() {
    let total = std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    for i in 0..total {
        let (paths, value) = fixture(i);
        let bytes = value.to_bytes();
        let mut want = Vec::new();
        if let Err(error) = expected(&value, &paths, &mut want) {
            want.push(b'E');
            want.extend(error.as_bytes());
        }
        let got = project(&paths, &bytes);
        assert_eq!(got, want, "case {i} {value:?}");
        if i < 192 {
            let hex = |v: &[u8]| v.iter().map(|x| format!("{x:02x}")).collect::<String>();
            println!(
                "{}\t{}\t{}\t{}",
                paths
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
                hex(&bytes),
                hex(&want),
                want.len()
            );
        }
    }
}
