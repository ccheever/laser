// Compile the actual adapter in isolation with instrumented generated
// bindings. Each bypass must fail its own comparison, even on a host
// where the unrelated stock census fails.
extern crate alloc;
use exact_core_plan::{
    self as stock, clipboard_identity, direct, vocab, DISPLAY_TOGGLE, GUARD_CALLS,
    OPTIONAL_DISPLAY, PAGINATED,
};
use exact_plan::*;
use std::sync::atomic::{AtomicU32, Ordering};
mod adapter;
mod entries;
mod support {
    include!(concat!(env!("OUT_DIR"), "/guards.rs"));
}
mod theme {
    include!(concat!(env!("OUT_DIR"), "/token.rs"));
}
mod code {
    // The pinned private readers refer to crate::code::Value. Keep
    // their module name and re-export the adapter plumbing for queries.
    pub(crate) use crate::adapter::{call, k, Tables};
    include!(concat!(env!("RUST_TREE"), "/engine/core-plan/src/code.rs"));
}
mod queries;

static CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static MODE: AtomicU32 = AtomicU32::new(0);
fn mode() -> u32 {
    MODE.load(Ordering::Relaxed)
}
fn enter(bit: u64) {
    CALLS.fetch_or(bit, Ordering::Relaxed);
}
fn main() {
    let mode: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    MODE.store(mode, Ordering::Relaxed);
    let mut p = Plan::default();
    p.strings.push("haptic");
    let bytes = [35, 0, 0, 0, 0, 1, 0, 40];
    p.code.to_mut().extend(bytes);
    p.actions.push(ActionsRow {
        name: StrId(0),
        params: ParamsRange::default(),
        writes: WritesRange::default(),
        body: Code {
            offset: 0,
            len: bytes.len() as u32,
        },
    });
    if mode == 256 {
        entries::compare(&p, &std::env::args().nth(2).unwrap_or_default());
        return;
    }
    if mode == 64 || mode == 128 {
        let t = adapter::Tables::new(&p);
        let mut w = vec![0; t.p.len() + p.code.len()];
        let size = w.len();
        let result = t.try_invoke(&p.code, 23, 0, 0, &mut w);
        let expected = if mode == 64 {
            "K bytecode capacity exhausted"
        } else {
            "K bytecode trap"
        };
        assert_eq!(result.err(), Some(expected));
        // One action body of eight bytes adds room for one store.
        assert_eq!(w.len(), size + usize::from(mode == 64));
        println!("refusal {mode} bounded");
        return;
    }
    if mode == 0 {
        let t = adapter::Tables::new(&p);
        let mut w = vec![0; t.p.len() - 1];
        assert!(t.try_invoke(&p.code, 23, 3, 0, &mut w).unwrap().0);
        assert!(w.len() >= t.p.len());
    }
    let mut scan = adapter::Scan::default();
    let mut output = Vec::new();
    scan.walk(&bytes, |ins| {
        output.push((ins.op as u8, ins.operand, ins.second))
    });
    assert_eq!(output, [(35, 0, 1), (40, 0, 0)], "bypassed cp_scan_walk");
    let literal = scan.literal(&[1, 1, 40]);
    assert!(
        matches!(literal, Ok(adapter::Value::Bool(true))),
        "bypassed cp_literal"
    );
    assert!(
        adapter::valid_guard_flow(&[33, 255, 40]),
        "bypassed cp_valid_guard_flow"
    );
    let b = BindingsRow {
        kind: BindingKind::Style,
        id: 31,
        expr: Code { offset: 0, len: 0 },
        written: false,
    };
    assert!(
        adapter::guard_call(&b, Opcode::Call, 278),
        "bypassed cp_guard_call"
    );
    assert_eq!(
        adapter::clipboard_command(&p, "copyText"),
        stock::clipboard_command(&p, "copyText"),
        "bypassed cp_bytecode"
    );
    let pred = |name: &str, n| name == "haptic" && n == 1;
    assert_eq!(
        queries::any_command(&p, pred),
        stock::any_command(&p, pred),
        "bypassed cp_command_replies"
    );
    assert_eq!(
        queries::haptic_commands_required(&p),
        stock::haptic_commands_required(&p)
    );
    assert_eq!(
        CALLS.load(Ordering::Relaxed) & 63,
        63,
        "an adapter bypassed K"
    );
    println!("all six K entries observed");
}
