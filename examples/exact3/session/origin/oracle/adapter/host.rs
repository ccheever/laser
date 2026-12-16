use serde_json::Value;

fn kind(value: &Value) -> u32 {
    match value {
        Value::String(_) => 1,
        Value::Null => 2,
        Value::Object(_) => 3,
        Value::Array(_) => 4,
        _ => 5,
    }
}

fn width(value: &Value) -> u64 {
    match value {
        Value::Array(a) => a.len() as u64,
        Value::Object(o) => o.len() as u64,
        _ => 0,
    }
}

fn host_tag(value: &Value) -> u32 {
    let (key, body) = value.as_object().and_then(|o| o.iter().next())
        .map_or(("", &Value::Null), |(k,v)| (k.as_str(),v));
    let mut row = ses_origin_record(width(value), key.as_bytes(), kind(body)).unwrap();
    if let Value::Object(fields) = body {
        for (name, child) in fields {
            if ses_origin_field(&mut row, name.as_bytes(), kind(child), width(child)).unwrap() {
                match child {
                    Value::Object(map) => for (k, v) in map {
                        assert!(ses_origin_range(&mut row, k.as_bytes(), 0, kind(v)).unwrap());
                    }
                    Value::Array(items) => for (i, v) in items.iter().enumerate() {
                        assert!(ses_origin_range(&mut row, &[], i as u64, kind(v)).unwrap());
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
    ses_origin_host(&row).unwrap()
}
