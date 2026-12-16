//! Rust oracle for AccountFrameWork, the development-only account-work
//! counters, against K's.
//!
//! usage: work FRAMES
//!
//! FRAMES is workgen.rs's output. Rust's lowering calls
//! from_plan_account once on a declaration with fresh write sites; the
//! counters it keeps are read with account_frame_work. Here Rust opens
//! each frame with decode_account and repeats that call on a fresh copy
//! of the declaration. K opens the same frame, gives its declaration a
//! fresh pair of work counters and wraps it again. Both report encodes,
//! blocks, site visits, frame site visits, payload bytes and frame
//! bytes. A frame decode_account refuses (notebook) must be refused by
//! both. Each frame runs twice: once as above, and once wrapping a clone
//! of the fresh declaration first, so the second wrap's write sites
//! already hold one encode and the clone's access. Prints {"cases",
//! "failed", "counts"}. Link exact_plan built with the account-work
//! feature.
include!(env!("WORK_BINDINGS"));
use exact_plan::collection::{AccountFrameWork, Admission, CollectionPlan, Declaration, WriteSite};

fn counters(w: &AccountFrameWork) -> [u64; 6] {
    [w.encodes, w.blocks, w.site_visits, w.frame_site_visits, w.payload_bytes, w.bytes].map(|n| n as u64)
}

fn take<'a>(data: &'a [u8], i: &mut usize) -> &'a [u8] {
    let n = u32::from_le_bytes(data[*i..*i + 4].try_into().unwrap()) as usize;
    *i += 4 + n;
    &data[*i - n..*i]
}

fn rust(frame: &[u8], rounds: u32) -> Option<[u64; 6]> {
    let (opened, partition) = CollectionPlan::decode_account(frame, Admission::Open, CollectionPlan::decode).ok()?;
    let rows: Vec<WriteSite> = opened.declaration().sites.iter().cloned().collect();
    let fresh = Declaration { sites: rows.into(), ..opened.declaration().clone() };
    if rounds == 2 {
        let (_, bytes) = CollectionPlan::from_plan_account(opened.plan().clone(), fresh.clone(), &partition).unwrap();
        assert_eq!(bytes, frame);
    }
    let (wrapped, bytes) = CollectionPlan::from_plan_account(opened.plan().clone(), fresh, &partition).unwrap();
    assert_eq!(bytes, frame);
    Some(counters(&wrapped.account_frame_work()))
}

fn main() {
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let (mut normalized, mut body) = (vec![0u8; 1 << 16], vec![0u8; 1 << 16]);
    let (mut scratch, mut map) = (vec![0u32; 1 << 14], vec![0u64; 1 << 13]);
    let (mut i, mut cases, mut failed, mut counts) = (0, 0, vec![], vec![]);
    while i < data.len() {
        let name = String::from_utf8(take(&data, &mut i).to_vec()).unwrap();
        let frame = take(&data, &mut i);
        for rounds in [1u32, 2] {
            let mut k = [0u64; 6];
            let code = ffi::plan_account_work_probe(frame, &mut normalized, &mut body, &mut scratch, &mut map, rounds, &mut k).unwrap();
            let expected = rust(frame, rounds);
            // 0: K wrapped the frame; 1: K's decode_account refused it.
            let same = match (code, expected) {
                (0, Some(r)) => k == r,
                (1, None) => true,
                _ => false,
            };
            if !same {
                failed.push(format!("{name}/{rounds}: code {code} K {k:?} Rust {expected:?}"));
            }
            counts.push(format!("{name}/{rounds}: {expected:?}"));
            cases += 1;
        }
    }
    println!("{{\"cases\": {cases}, \"failed\": {failed:?}, \"counts\": {counts:?}}}");
}
