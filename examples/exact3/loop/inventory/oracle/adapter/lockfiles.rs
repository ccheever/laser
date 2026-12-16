use crate::inventory::lo_inventory_step;
use std::os::unix::ffi::OsStrExt;

pub(crate) fn check_runs(root: &Path, repetitions: usize) -> Result<serde_json::Value, String> {
    let mut state = [0u64; 40];
    let mut bytes = vec![];
    let input = (repetitions as u64).to_le_bytes();
    let mut reply = [0u64; 6];
    let mut action = 0;
    loop {
        let op = lo_inventory_step(action, 4, &input, &mut state, &mut bytes, &reply).unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        reply = [state[1], 0, 0, state[2], state[3], 0];
        let arg = &bytes[state[7] as usize..(state[7] + state[8]) as usize];
        let result = match op {
            1 => {
                bytes.resize(state[6] as usize, 0);
                continue;
            }
            3 => fs::read(root.join(std::ffi::OsStr::from_bytes(arg))),
            6 => {
                reply[1] = root.join(std::ffi::OsStr::from_bytes(arg)).is_file() as u64;
                continue;
            }
            12 => {
                let mut args = arg.split(|b| *b == 0);
                command(std::str::from_utf8(args.next().unwrap()).unwrap(), root)
                    .args(args.map(std::ffi::OsStr::from_bytes))
                    .output()
                    .map(|output| {
                        reply[1] = (!output.status.success()) as u64;
                        if state[4] == 41 {
                            output.stdout
                        } else {
                            output.stderr
                        }
                    })
            }
            32 => root
                .canonicalize()
                .map(|p| p.to_string_lossy().as_bytes().to_vec()),
            _ => panic!("op {op}"),
        };
        let data = result.unwrap_or_else(|e| {
            reply[2] = 1;
            e.to_string().into_bytes()
        });
        reply[5] = data.len() as u64;
        assert!(reply[5] <= state[10]);
        let at = state[9] as usize;
        bytes.resize(bytes.len().max(at + data.len()), 0);
        bytes[at..at + data.len()].copy_from_slice(&data);
    }
    if state[15] == 4 {
        panic!("at least one Cargo check")
    }
    if state[11] != 0 {
        return Err(String::from_utf8(
            bytes[state[9] as usize..(state[9] + state[10]) as usize].to_vec(),
        )
        .unwrap());
    }
    // Convert K's ordered, typed events to the public Value representation.
    use serde_json::Value;
    let mut c = [0; 5];
    let mut key = [0; 12];
    let mut stack = Vec::<(String, Value)>::new();
    loop {
        let tag = crate::inventory::lo_inventory_report(
            &state,
            &bytes,
            cfg!(any(test, debug_assertions)),
            &mut c,
            &mut key,
        )
        .unwrap();
        let name = std::str::from_utf8(&key[..c[4] as usize])
            .unwrap()
            .to_string();
        let (key, value) = match tag {
            1 => {
                stack.push((name, Value::Object(Default::default())));
                continue;
            }
            2 => {
                stack.push((name, Value::Array(vec![])));
                continue;
            }
            3 => (
                name,
                std::str::from_utf8(&bytes[c[2] as usize..(c[2] + c[3]) as usize])
                    .unwrap()
                    .into(),
            ),
            4 => (name, c[2].into()),
            5 => (name, (c[2] != 0).into()),
            6 => stack.pop().unwrap(),
            _ => panic!("invalid K report"),
        };
        match stack.last_mut() {
            Some((_, Value::Object(o))) => {
                o.insert(key, value);
            }
            Some((_, Value::Array(a))) => a.push(value),
            None => return Ok(value),
            _ => unreachable!(),
        }
    }
}
