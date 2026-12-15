use exact_session::request_json::Body;
use serde_json::Value;

fn word(data: &mut Vec<u8>, n: usize) {
    data.extend(u32::try_from(n).unwrap().to_le_bytes())
}

fn text(data: &mut Vec<u8>, s: &str) {
    word(data, s.len());
    data.extend(s.as_bytes())
}

// Transport the fields of the typed answer without parsing, number
// conversion, key comparison or formatting in the oracle.
pub fn pack(value: &Body, data: &mut Vec<u8>) {
    match value {
        Body::Scalar(Value::Null) => data.push(0),
        Body::Scalar(Value::Bool(false)) => data.push(1),
        Body::Scalar(Value::Bool(true)) => data.push(2),
        Body::Scalar(Value::String(s)) => {
            data.push(3);
            text(data, s);
        }
        Body::Number(d, e) => {
            data.push(4);
            text(data, d);
            data.extend(e.to_le_bytes());
        }
        Body::Array(items) => {
            data.push(5);
            word(data, items.len());
            for item in items {
                pack(item, data);
            }
        }
        Body::Object(fields) => {
            data.push(6);
            word(data, fields.len());
            for (key, value) in fields {
                text(data, key);
                pack(value, data);
            }
        }
        _ => unreachable!("scalar is null, boolean or string"),
    }
}
