//! The Rust reference has private Work state. Use measured() and spent()
//! to observe every charge, nested scope and refusal without reading it.
#![allow(dead_code)]
include!("inputs/diagnostic.rs");
include!("inputs/project.rs");
#[path = "../src/budget.rs"]
mod budget;
use serde_json::{json, Value};

fn write(row: &[u8]) {
    for b in row {
        print!("{b:02x}");
    }
    println!();
}
fn push(row: &mut Vec<u8>, n: u64) {
    row.extend_from_slice(&n.to_le_bytes());
}

fn op(kind: u8, amount: u64, value: Option<&Value>) {
    let mut data = vec![kind];
    push(&mut data, amount);
    let mut tape = Vec::new();
    if let Some(v) = value {
        project_json(v, 0, &mut tape);
    }
    data.push(tape.len() as u8);
    for cell in tape {
        push(&mut data, cell);
    }
    let result = || match kind {
        2 => budget::spend(amount),
        3 => budget::copy(value.unwrap()),
        4 => budget::members(value.unwrap().as_object().unwrap()),
        5 => budget::tree(value.unwrap().as_object().unwrap().clone())
            .map(|out| assert_eq!(out, *value.unwrap()))
            .map_err(|e| {
                assert_eq!((e[0].id, e[0].line, e[0].col), ("forma-export", 1, 1));
                e[0].message.clone()
            }),
        _ => Ok(()),
    };
    let (answer, used) = if (2..=5).contains(&kind) {
        budget::measured(0, result)
    } else {
        (result(), 0)
    };
    data.push(answer.is_err() as u8);
    push(&mut data, used);
    let msg = budget::spent().unwrap_or_default();
    if let Err(why) = answer {
        assert_eq!(why, msg);
    }
    data.push(msg.len() as u8);
    data.extend_from_slice(msg.as_bytes());
    write(&data);
}
fn scope(limit: u64, body: impl FnOnce()) {
    let ((), used) = budget::measured(limit, || {
        op(0, limit, None);
        body();
    });
    op(1, used, None);
}
fn main() {
    op(6, budget::IMPORT, None);
    op(7, budget::REIMPORT, None);
    assert!(budget::spend(u64::MAX).is_ok());
    op(8, u64::MAX, None);
    let inputs: [u64; 10] = include!("inputs/budget_cases.rs");
    let [a, b, c, d, e, f, g, h, i, j] = inputs;
    scope(a, || {
        op(2, b, None);
        op(2, c, None);
    });
    scope(d, || {
        op(2, e, None);
        scope(f, || op(2, g, None));
        op(2, h, None);
    });
    scope(i, || op(2, j, None));
    let mut seed = 0x1121u64;
    for limit in [0, 1, 2, 10, 25, 256, 1000, u64::MAX] {
        scope(limit, || {
            for _ in 0..4 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                op(2, seed % 17, None);
            }
            scope(u64::MAX, || {
                op(2, u64::MAX, None);
                op(2, 0, None);
            });
            op(2, 1, None);
        });
    }
    for value in [json!(null),json!(false),json!(0),json!("🟣"),json!([]),
        json!({}),json!({"ß":[1, "é", null, [], {}, true]}),
        json!({"k":{"x":["alpha",{"z":99}]}, "t": null})] {
        let cost = budget::size(&value);
        for kind in 3..=5 {
            if kind >= 4 && !value.is_object() {
                continue;
            }
            for limit in [0, cost-1, cost, cost+1] {
                scope(limit, || op(kind, cost, Some(&value)));
            }
        }
    }
}
