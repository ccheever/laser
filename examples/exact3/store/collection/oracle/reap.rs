use crate::{
    fixture::*,
    jobs::{Change, Cursor, Job, Search},
    marks::{cut_prefix, split_version, Cover},
    original::{marker, order_prefix, primary_from_position},
    positions::catalog,
    store_refusal, vector, SpanKeys,
};
use exact_collection_api::{Collection, Refusal, DELETE_RECORD_BYTES, LOG_RECORD_HEADER};
use exact_store_api::{Bound, Range, Refusal as Failure, ENTRY_HEADER_BYTES};
use std::{cell::RefCell, collections::BTreeMap};
const SLICE_ENTRIES: usize = 1000;
trait Store {
    fn range(
        &self,
        r: Range<'_>,
        visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), Failure>;
}
#[derive(Default)]
struct Scan {
    kv: BTreeMap<Vec<u8>, Vec<u8>>,
    trace: RefCell<Vec<u8>>,
}
fn emit(v: &mut Vec<u8>, b: &[u8]) {
    v.extend((b.len() as u32).to_be_bytes());
    v.extend(b)
}
impl Store for Scan {
    fn range(
        &self,
        r: Range<'_>,
        visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), Failure> {
        let mut t = self.trace.borrow_mut();
        assert!(!r.reverse);
        let (mode, lo) = match r.lo {
            Bound::Included(k) => (1, k),
            Bound::Excluded(k) => (2, k),
            _ => panic!(),
        };
        let Bound::Excluded(hi) = r.hi else { panic!() };
        t.push(mode);
        t.extend((r.limit as u32).to_be_bytes());
        emit(&mut t, lo);
        emit(&mut t, hi);
        if r.has_entries()? {
            for (k, v) in self.kv.range::<[u8], _>((r.lo, r.hi)).take(r.limit) {
                emit(&mut t, k);
                emit(&mut t, v);
                let again = visit(k, v);
                t.push(again as u8);
                if !again {
                    break;
                }
            }
        }
        emit(&mut t, &[]);
        Ok(())
    }
}
fn save(t: &mut Vec<u8>, job: &Job, cursor: Cursor) {
    let mut copy = job.clone();
    copy.cursor = cursor;
    emit(t, &copy.encode().unwrap())
}
pub fn cases() {
    for (apart, schema) in [(false, &SCHEMA), (true, &APART_SCHEMA)] {
        let c = &schema.collections[0];
        let id = c.id;
        let prefix = c.prefix_key(&all().prefix).unwrap();
        let head = cut_prefix(id, &prefix);
        let pivot = c
            .cut_key(
                &all().prefix,
                &exact_collection_api::Cut::Before(c.position(&message("b", 2.)).unwrap()),
            )
            .unwrap();
        for case in 0..14 {
            let mut scan = Scan::default();
            let mut job = Job::new(
                SpanKeys {
                    prefix: prefix.clone(),
                    lo: vec![0],
                    hi: vec![2],
                },
                0,
            );
            job.pressured = case == 9;
            let key = |cut: &[u8], v: u64| [head.as_slice(), cut, &v.to_be_bytes()].concat();
            let order = |name: &str, n: f64, g| {
                [
                    order_prefix(id, &prefix, g),
                    c.position_key(&c.position(&message(name, n)).unwrap())
                        .unwrap(),
                ]
                .concat()
            };
            if case != 0 {
                scan.kv.insert(key(&[0], 4), vec![]);
                scan.kv.insert(key(&[2], 1), vec![]);
                scan.kv.insert(key(&[2], 4), vec![]);
            }
            if case >= 2 {
                scan.kv
                    .insert(key(&pivot, 2), vec![1, 0, 0, 0, 0, 0, 0, 0, 2]);
                scan.kv.insert(order("a", 1., 0), vec![]);
                scan.kv.insert(order("c", 3., 2), vec![]);
            }
            match case {
                3 => {
                    scan.kv.insert(key(&pivot, 2), vec![2]);
                }
                4 => {
                    scan.kv
                        .insert(key(&pivot, 2), vec![1, 0, 0, 0, 0, 0, 0, 0, 3]);
                }
                5 => {
                    scan.kv.insert(order("a", 1., 0), vec![1]);
                }
                6 => {
                    scan.kv.insert([head.as_slice(), &[1]].concat(), vec![]);
                }
                7 => {
                    scan.kv
                        .insert([order_prefix(id, &prefix, 0), vec![1]].concat(), vec![]);
                }
                8 | 9 => {
                    for i in 0..6 {
                        scan.kv
                            .insert(order(&format!("{}{}", "q".repeat(390), i), 1., 0), vec![]);
                    }
                }
                10 => job.cursor.search = Search::Right,
                11 => job.cursor.search = Search::Done,
                12 => {
                    job.cursor.position = Some(
                        c.position_key(&c.position(&message("a", 1.)).unwrap())
                            .unwrap(),
                    )
                }
                13 => {
                    scan.kv.insert(key(&pivot, 1), vec![0; 9]);
                }
                _ => (),
            }
            let words = catalog(std::slice::from_ref(c), &[]);
            let mut t = vec![words.len() as u8];
            for w in words {
                t.extend(w.to_be_bytes())
            }
            t.extend([id as u8, job.pressured as u8]);
            emit(&mut t, &job.encode().unwrap());
            let result = Slice::plan(&scan, c, 4, &job);
            t.extend(scan.trace.take());
            t.push(0);
            match result {
                Err(Refusal::DamagedStore) => t.push(8),
                Err(_) => panic!(),
                Ok(plan) => {
                    t.push(6);
                    t.push(plan.complete as u8);
                    t.extend((plan.visits as u32).to_be_bytes());
                    save(&mut t, &job, plan.cursor);
                    if let Some((count, cursor)) = plan.overflow {
                        t.extend((count as u32 + 1).to_be_bytes());
                        save(&mut t, &job, cursor)
                    } else {
                        t.extend([0; 4])
                    }
                    for key in plan.deletes {
                        emit(&mut t, &key)
                    }
                }
            }
            vector("reap", &[&t]);
            let _ = apart;
        }
    }
}
