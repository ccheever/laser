// This is the typed host view of base_pull events. JSON grammar, strings,
// number conversion and output formatting are implemented by the K library.
fn unquote(input: &[u8], start: u32, end: u32) -> String {
    let mut buf = vec![0; (end - start) as usize];
    let mut next = [0];
    let n = ffi::base_unquote(input, start, &mut next, &mut buf).unwrap();
    assert_eq!(next[0], end);
    buf.truncate(usize::try_from(n).expect("K string token"));
    String::from_utf8(buf).unwrap()
}

pub fn message(bytes: &[u8], n: usize) -> String {
    let quoted = [b"\"".as_slice(), &bytes[..n], b"\""].concat();
    unquote(&quoted, 0, u32::try_from(quoted.len()).unwrap())
}

fn decode(input: &[u8]) -> Value {
    fn value(input: &[u8], state: &mut [u32], event: u32) -> Value {
        let bits = u64::from(state[5]) | (u64::from(state[6]) << 32);
        match event {
            1 => {
                let mut a = Vec::new();
                loop {
                    let child = ffi::base_pull(input, state).unwrap();
                    if child == 2 {
                        break;
                    }
                    a.push(value(input, state, child));
                }
                Value::Array(a)
            }
            3 => {
                let mut map = serde_json::Map::new();
                loop {
                    let key = ffi::base_pull(input, state).unwrap();
                    if key == 4 {
                        break;
                    }
                    assert_eq!(key, 5);
                    let name = unquote(input, state[3], state[4]);
                    let child = ffi::base_pull(input, state).unwrap();
                    map.insert(name, value(input, state, child));
                }
                Value::Object(map)
            }
            6 => Value::String(unquote(input, state[3], state[4])),
            7 => Value::Null,
            8 | 12 => Value::Bool(event == 8),
            9 => Value::from(bits),
            10 => Value::from(i64::from_ne_bytes(bits.to_ne_bytes())),
            11 => Value::from(f64::from_bits(bits)),
            _ => panic!("unexpected K transport event {event}"),
        }
    }
    let mut state = [0; 135];
    let event = ffi::base_pull(input, &mut state).unwrap();
    let result = value(input, &mut state, event);
    assert_eq!(ffi::base_pull(input, &mut state).unwrap(), 0);
    result
}

pub fn encode(v: &Value) -> String {
    fn string(tag: u64, s: &str, events: &mut Vec<u64>, text: &mut Vec<u8>) {
        events.extend([tag, u64::try_from(s.len()).unwrap()]);
        text.extend_from_slice(s.as_bytes());
    }
    fn visit(v: &Value, events: &mut Vec<u64>, text: &mut Vec<u8>) {
        match v {
            Value::Array(a) => {
                events.extend([1, 0]);
                for x in a {
                    visit(x, events, text);
                }
                events.extend([2, 0]);
            }
            Value::Object(o) => {
                events.extend([3, 0]);
                for (key, x) in o {
                    string(5, key, events, text);
                    visit(x, events, text);
                }
                events.extend([4, 0]);
            }
            Value::String(s) => string(6, s, events, text),
            Value::Null => events.extend([7, 0]),
            Value::Bool(b) => events.extend([if *b { 8 } else { 12 }, 0]),
            Value::Number(n) => {
                if let Some(u) = n.as_u64() {
                    events.extend([9, u]);
                } else if let Some(i) = n.as_i64() {
                    events.extend([10, u64::from_ne_bytes(i.to_ne_bytes())]);
                } else {
                    events.extend([11, n.as_f64().unwrap().to_bits()]);
                }
            }
        }
    }
    let (mut events, mut text) = (Vec::new(), Vec::new());
    visit(v, &mut events, &mut text);
    let mut bytes = vec![0; (text.len() + events.len()).max(32)];
    loop {
        let n = ffi::mcp_encode(&events, &text, &mut bytes).unwrap();
        if n != -1 {
            bytes.truncate(usize::try_from(n).expect("typed host events"));
            return String::from_utf8(bytes).unwrap();
        }
        let len = u32::try_from(bytes.len())
            .unwrap()
            .checked_mul(2)
            .expect("transport size");
        bytes.resize(len as usize, 0);
    }
}
