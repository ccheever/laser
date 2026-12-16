// Independent check of the uninstrumented, joined native archive. Replay
// only stored inputs and answers. No Vulkan implementation is linked here.
use std::fs;

fn vectors(name: &str) -> String {
    fs::read_to_string(format!("adapter/oracle/{name}-vectors")).unwrap()
}

fn bytes(hex: &str) -> Vec<u8> {
    assert!(hex.len().is_multiple_of(2));
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

fn words(text: &str) -> Vec<u64> {
    text.split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect()
}

fn fields(text: &str) -> impl Iterator<Item = (usize, u64)> + '_ {
    text.split(',').filter(|s| !s.is_empty()).map(|pair| {
        let (i, v) = pair.split_once('=').unwrap();
        (i.parse().unwrap(), v.parse().unwrap())
    })
}

fn check(state: &[u64], result: u32, op: &str, expected: &str) {
    assert_eq!(result, op.parse::<u32>().unwrap());
    assert_eq!(state[0], u64::from(result));
    for (i, v) in fields(expected) {
        assert_eq!(state[i], v, "field {i} of operation {op}")
    }
}

fn native() -> usize {
    let mut count = 0;
    for line in vectors("native").lines() {
        let row: Vec<_> = line.strip_suffix('.').unwrap().split('\t').collect();
        let [kind, code, a, b, detail, lost, answer] = row.as_slice() else {
            panic!("invalid result vector")
        };
        let text = bytes(detail);
        let want = bytes(answer);
        let size = text.len().max(384);
        let mut dst = vec![0xd7; size + 1];
        let got = bridge::gv_native_render(
            kind.parse().unwrap(),
            code.parse().unwrap(),
            a.parse().unwrap(),
            b.parse().unwrap(),
            &text,
            &mut dst[..size],
        )
        .unwrap();
        assert_eq!(
            got,
            ((2 + lost.parse::<u64>().unwrap()) << 32) | want.len() as u64
        );
        assert_eq!(&dst[..want.len()], want);
        assert_eq!(dst[size], 0xd7);
        count += 1;
    }
    count
}

fn runtime() -> usize {
    let mut state = [0; 15];
    let mut dst = [0xa5; 129];
    let mut count = 0;
    for line in vectors("runtime").lines() {
        let (kind, text) = line.split_once(' ').unwrap();
        match kind {
            "start" => {
                dst.fill(0xa5);
                state.fill(0);
                for (i, v) in fields(text) {
                    state[i] = v
                }
            }
            "step" => {
                let row: Vec<_> = text.split('|').collect();
                let [bad, code, value, devices, detail, op, expected] = row.as_slice() else {
                    panic!("invalid request")
                };
                let result = bridge::gv_runtime(
                    &mut state,
                    bad.parse().unwrap(),
                    code.parse().unwrap(),
                    value.parse().unwrap(),
                    &words(devices),
                    &bytes(detail),
                    &mut dst[..128],
                )
                .unwrap();
                check(&state, result, op, expected);
                count += 1;
            }
            "end" => {
                let want = bytes(text.strip_suffix('.').unwrap());
                assert_eq!(state[12], want.len() as u64);
                assert_eq!(&dst[..want.len()], want);
                assert_eq!(dst[want.len()], 0xa5);
            }
            _ => panic!("unknown runtime step"),
        }
    }
    count
}

type Next = fn(&mut [u64], u32, i32) -> Result<u32, bridge::LaserError>;
fn replay(name: &str, next: Next) -> usize {
    let mut count = 0;
    let mut state = Vec::new();
    for line in vectors(name).lines() {
        let (kind, text) = line.split_once(' ').unwrap();
        if kind == "start" {
            state = words(text);
            state.push(0x5afeface51515151);
            continue;
        }
        assert_eq!(kind, "step");
        let row: Vec<_> = text.strip_suffix('.').unwrap().split('|').collect();
        assert!(matches!(row.len(), 4 | 5));
        if let Some(value) = row.get(4) {
            state[17] = value.parse().unwrap()
        }
        let len = state.len() - 1;
        let result = next(
            &mut state[..len],
            row[0].parse().unwrap(),
            row[1].parse().unwrap(),
        )
        .unwrap();
        check(&state[..len], result, row[2], row[3]);
        assert_eq!(state[len], 0x5afeface51515151);
        count += 1;
    }
    count
}

fn main() {
    println!("native {}", native());
    println!("runtime {}", runtime());
    for (name, next) in [
        ("submit", bridge::gv_submit_next as Next),
        ("rules", bridge::gv_rules_next),
        ("lifetime", bridge::gv_lifetime_next),
        ("probe", bridge::gv_probe_next),
        ("model", bridge::gv_model_next),
        ("audit", bridge::gv_audit_next),
        ("note", bridge::gv_note_next),
        ("device", bridge::gv_device_next),
        ("instance", bridge::gv_instance_next),
        ("bootstrap", bridge::gv_bootstrap_next),
        ("dispatch", bridge::gv_dispatch_next),
    ] {
        println!("{name} {}", replay(name, next));
    }
}
