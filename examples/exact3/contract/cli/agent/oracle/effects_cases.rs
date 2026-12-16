#![allow(dead_code)]
use exact_plan::*;
mod agent_transport;
#[path = "abi/effects.rs"]
mod effects;

fn body(p: &mut Plan, bytes: &[u8]) -> Code {
    let c = Code {
        offset: p.code.len() as u32,
        len: bytes.len() as u32,
    };
    p.code.to_mut().extend(bytes);
    c
}

fn main() {
    let mut p = Plan::default();
    p.actions.push(ActionsRow {
        name: StrId(0),
        params: Default::default(),
        writes: Default::default(),
        body: Code { offset: 0, len: 0 },
    });
    let send = [41, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 40];
    let load = [7, 0, 0, 0, 0, 40];
    let c = body(&mut p, &send);
    p.derives.push(DerivesRow {
        name: StrId(0),
        ty: TypesId(0),
        owner: None,
        unsettled: true,
        body: c,
    });
    for _ in 0..3 {
        p.tools.push(ToolsRow {
            name: StrId(0),
            consequence: StrId(0),
            additive: false,
            idempotent: false,
            closed: false,
            description: StrId(0),
            action: ActionsId(0),
            returns: None,
            fails: None,
            available: None,
            face: StrId(0),
        });
    }
    let mut seed = 0x1e334ed6u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u8
    };
    let mut total = 0;
    let mut positive = 0;
    let vectors = std::env::args().nth(1).is_some();
    for i in 0..if vectors { 34 } else { 1_000_000 } {
        let mut bytes = vec![];
        p.derives[0].unsettled = i % 16 != 7;
        // A complete load followed by a truncated or complete send.
        match if vectors && i >= 32 { i } else { i % 16 } {
            32 | 33 => {
                bytes.extend(&load[..5]);
                bytes.extend(&send[..if i == 32 { 10 } else { 11 }]);
            }
            0 => bytes.extend(send),
            1 => bytes.extend(&send[..next() as usize % 11]),
            2 => bytes.extend([255, 41]),
            3 => (),
            4 => bytes.extend([7, 41, 0, 0, 0, 40]),
            5 => bytes.extend([7, 1, 0, 0, 0, 40]),
            6 | 7 => bytes.extend(load),
            _ => {
                let n = next() % 48;
                bytes.push((i / 16) as u8);
                bytes.extend((0..n).map(|_| next()));
                if i % 2 == 0 {
                    bytes.extend(send);
                }
            }
        }
        let idx = i % p.tools.len();
        p.code.to_mut().truncate(send.len());
        p.actions[0].body = body(&mut p, &bytes);
        let expected = exact_plan_analysis::tools::sends(&p, idx);
        let mut scan = agent_transport::scan_columns(&p);
        let got = effects::cli_sends(idx as u32, &mut scan).unwrap();
        assert_eq!(i64::from(expected), got, "input {i} {bytes:?}");
        if vectors {
            scan[92..96].copy_from_slice(&u32::MAX.to_le_bytes());
            let data: String = scan.iter().map(|b| format!("{b:02x}")).collect();
            println!("{idx}\t{data}\t{}", u8::from(expected));
        }
        total += 1;
        positive += usize::from(expected);
    }
    if !vectors {
        println!("seed 1e334ed6 effects {total} sends {positive}");
    }
}
