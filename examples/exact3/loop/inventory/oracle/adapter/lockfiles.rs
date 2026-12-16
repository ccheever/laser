use crate::inventory::lo_inventory_step;
use std::os::unix::ffi::OsStrExt;

fn read_word(bytes: &[u8], offset: usize) -> usize {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize
}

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
    if state[15] == 2 {
        let code = state[36] >> 32;
        let pos = state[36] as u32;
        return Err(if code == 0 {
            format!("incomplete utf-8 byte sequence from index {pos}")
        } else {
            format!("invalid utf-8 sequence of {code} bytes from index {pos}")
        });
    }
    if state[11] != 0 {
        return Err(String::from_utf8(
            bytes[state[9] as usize..(state[9] + state[10]) as usize].to_vec(),
        )
        .unwrap());
    }
    let mut locks = Vec::new();
    let mut failures = Vec::new();
    let mut at = state[9] as usize;
    while at != 0 {
        let span = |off| {
            let start = read_word(&bytes, at + off);
            std::str::from_utf8(&bytes[start..start + read_word(&bytes, at + off + 4)]).unwrap()
        };
        locks.push(span(4));
        if read_word(&bytes, at + 24) != 0 {
            failures.push(serde_json::json!({"lock":span(4),"reason":span(12),"command":span(20),"fix":span(28)}));
        }
        at = read_word(&bytes, at);
    }
    let mut report = serde_json::json!({"passed":state[33]==0,"locks_found":state[34],"locks":locks,"failures":failures});
    #[cfg(any(test, debug_assertions))]
    {
        report["cargo_checks"] = state[35].into();
    }
    Ok(report)
}
