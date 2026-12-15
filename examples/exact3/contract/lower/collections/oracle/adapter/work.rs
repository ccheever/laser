// Alternate bindings for the unmodified Work test functions. K owns the
// fixture, schedule, refusal, repetition, site count and bound decisions.
// The bridge keeps typed dependency results live between requests.
use super::{work::Work, Origin};
use crate::{entry::lower_origin, tags, CaptureSites, LoweredPlan};
use cl_ffi as k;
use exact_plan::collection::{Admission, CollectionPlan};
use std::cell::OnceCell;

const SET_NAMED: u32 = 2;

fn source(n: u32) -> String {
    let mut dst = vec![0; 512];
    loop {
        let used = k::cl_col_fixture(n, &mut dst).unwrap();
        if used != u32::MAX {
            dst.truncate(used as usize);
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(dst.len().checked_mul(2).unwrap(), 0);
    }
}

type Output = (CollectionPlan, Vec<u8>);

fn drive(input: &str, mut job: [u32; 5]) -> (Work, Option<Output>) {
    let file = OnceCell::new();
    let checked = OnceCell::new();
    let mut counts = Work::default();
    let mut result: Option<Output> = None;
    let [mode, controls, passes, ..] = job;
    let mut timer = None;
    let mut finished = 0;
    let mut sites = 0;
    let mut ok = true;
    loop {
        let op = k::cl_col_trial(&mut job, finished, sites, ok).unwrap();
        finished = op;
        match op {
            1 => assert!(file.set(contract_syntax::parse(input).unwrap()).is_ok()),
            2 => assert!(checked
                .set(contract_types::check(file.get().unwrap(), tags::style).unwrap())
                .is_ok()),
            3 => {
                contract_analyze::check(checked.get().unwrap()).unwrap();
                if mode == 0 {
                    timer = Some(std::time::Instant::now());
                }
            }
            4 | 5 => {
                let mut origin = Origin::new(file.get().unwrap()).unwrap().unwrap();
                origin.state.work = counts;
                origin.state.rescan_seed = op == 5;
                let (lowered, _) = lower_origin(
                    checked.get().unwrap(),
                    None,
                    CaptureSites::None,
                    &mut origin,
                )
                .unwrap();
                if let LoweredPlan::Collection(plan, bytes) = lowered {
                    sites = plan.declaration().sites.len().try_into().unwrap();
                    result = Some((plan, bytes));
                    counts = origin.state.work;
                } else {
                    ok = false
                }
            }
            6 | 7 => {
                let (plan, bytes) = result.as_mut().unwrap();
                let decoded = CollectionPlan::decode_extended(bytes, Admission::Open).unwrap();
                if op == 6 {
                    ok = decoded == *plan
                } else {
                    *plan = decoded
                }
            }
            8 => {
                if let Some(start) = timer {
                    println!(
                        "controls={controls}, passes={passes}, {counts:?}, {:?}",
                        start.elapsed()
                    );
                }
                return (counts, result);
            }
            _ => panic!("Work request {op} failed with {job:?}"),
        }
    }
}

fn counted(n: u32, passes: u32, seed: bool) -> Work {
    drive(&source(n), [0, n, passes, 0, u32::from(seed)]).0
}
fn visits(n: u32, passes: u32) -> Work {
    counted(n, passes, false)
}
fn admitted(n: u32) -> CollectionPlan {
    drive(&source(n), [1, n, 1, 0, 0]).1.unwrap().0
}
fn compile_account_work(input: &str, _: usize) -> Output {
    drive(input, [2, 0, 1, 0, 0]).1.unwrap()
}
fn predicate(value: u32) -> bool {
    match value {
        0 => false,
        1 => true,
        5 => panic!("Work bound overflows u32"),
        _ => unreachable!(),
    }
}
pub(super) fn within_descriptor_bound(w: Work, n: u32) -> bool {
    let words = [
        w.declaration,
        w.schema_fields,
        w.bounded_sites,
        w.argument_fields,
        w.status_slots,
        w.status_reads,
        w.window,
        w.sites,
        w.encodes,
    ];
    predicate(k::cl_col_descriptor_bound(&words.map(u64::from), n).unwrap())
}
pub(super) fn within_admission_bound(visits: u32, n: u32) -> bool {
    predicate(k::cl_col_admission_bound(visits, n).unwrap())
}
fn seeded_filter_visits(plan: &CollectionPlan) -> u32 {
    let offsets: Vec<_> = plan
        .declaration()
        .sites
        .iter()
        .map(|s| s.argument.offset)
        .collect();
    k::cl_col_filter_visits(&offsets, &mut vec![0; offsets.len() * 2])
        .unwrap()
        .try_into()
        .unwrap()
}

#[path = "../../../tests/account_work.rs"]
mod account;
