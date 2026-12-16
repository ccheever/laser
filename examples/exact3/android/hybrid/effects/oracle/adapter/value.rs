// The K decoder publishes postorder events. This materializes the
// engine's own Value type without reading the original wire in Rust.
#[cfg(feature = "app-modules")]
fn sample(data: &[u8]) -> Option<exact_plan::Value> {
    use exact_plan::Value;
    let mut status = [0; 6];
    let mut events = Vec::new();
    loop {
        let n = crate::values_k::plan_values_decode_abi(
            data,
            u64::MAX,
            u64::MAX,
            true,
            &mut status,
            &mut events,
        )
        .unwrap();
        if status[1] != 0 {
            return None;
        }
        assert_ne!(n, u32::MAX);
        if events.len() == n as usize {
            break;
        }
        events.resize(n as usize, 0);
    }
    let mut src = events.as_slice();
    let mut stack = Vec::new();
    fn word<const N: usize>(src: &mut &[u8]) -> [u8; N] {
        let (bytes, rest) = src.split_at(N);
        *src = rest;
        bytes.try_into().unwrap()
    }
    while !src.is_empty() {
        let [tag] = word(&mut src);
        let id = match tag {
            2 | 5 | 6 | 7 => u64::from_le_bytes(word(&mut src)),
            _ => 0,
        };
        let v = match tag {
            0 => Value::Number(f64::from_le_bytes(word(&mut src))),
            1 => Value::Bool(word::<1>(&mut src)[0] != 0),
            2 | 3 => {
                let n = u32::from_le_bytes(word(&mut src)) as usize;
                let (s, rest) = src.split_at(n);
                src = rest;
                Value::str(std::str::from_utf8(s).unwrap())
            }
            4 => Value::Unit,
            5 if id == 0 => Value::NONE,
            5 => Value::some(stack.pop().unwrap()),
            6 | 7 => {
                let n = u32::from_le_bytes(word(&mut src)) as usize;
                let items = stack.split_off(stack.len() - n);
                if tag == 6 {
                    Value::list(items)
                } else {
                    Value::record(items)
                }
            }
            _ => unreachable!(),
        };
        stack.push(v);
    }
    assert_eq!(stack.len(), 1);
    stack.pop()
}
