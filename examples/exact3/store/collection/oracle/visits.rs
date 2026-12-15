use super::vector;
use exact_collection_api::{CollectionId, Refusal, SourceId};
use exact_store_api::{Bound, Range, Refusal as Failure, MAX_KEY_BYTES};
use std::cell::RefCell;
trait Store {
    fn range(
        &self,
        range: Range<'_>,
        visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), Failure>;
}
struct Log {
    request: RefCell<Vec<u8>>,
    bad: bool,
    busy: bool,
}
impl Store for Log {
    fn range(
        &self,
        range: Range<'_>,
        visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), Failure> {
        let (mode, lo) = match range.lo {
            Bound::Included(x) => (1, x),
            Bound::Excluded(x) => (2, x),
            _ => unreachable!(),
        };
        let Bound::Excluded(hi) = range.hi else {
            unreachable!()
        };
        let mut req = self.request.borrow_mut();
        req.extend([mode, lo.len() as u8]);
        req.extend(lo);
        req.extend(hi);
        let val = if self.bad { &b"x"[..] } else { &[] };
        visit(lo, val);
        if self.busy {
            Err(Failure::Busy)
        } else {
            Ok(())
        }
    }
}
/*storage*/
pub fn cases() {
    let mut log = Log {
        request: RefCell::new(vec![]),
        bad: false,
        busy: false,
    };
    for prefix in [&[][..], b"x", b"x\xff", b"\xff\xff"] {
        for after in [
            None,
            Some(&[][..]),
            Some(&b"x"[..]),
            Some(&b"x\xffy"[..]),
            Some(&b"\xff\xff"[..]),
        ] {
            let result = visit_records(&log, 7, prefix, after, 1, &mut |_, _| true);
            let mut req = log.request.take();
            if result.is_err() {
                req = vec![0, 0];
            }
            vector(
                "range",
                &[
                    &[
                        prefix.len() as u8,
                        after.is_some() as u8,
                        after.unwrap_or_default().len() as u8,
                    ],
                    prefix,
                    after.unwrap_or_default(),
                    &req,
                ],
            );
        }
    }
    for mask in 0..8u8 {
        log.bad = mask & 1 != 0;
        log.busy = mask & 2 != 0;
        let range = Range {
            lo: Bound::Included(b"a"),
            hi: Bound::Excluded(b"b"),
            limit: 1,
            reverse: false,
        };
        let code = match visit_order(&log, range, |_| {
            if mask & 4 != 0 {
                Err(Refusal::HostFailure)
            } else {
                Ok(())
            }
        }) {
            Ok(()) => 0,
            Err(Refusal::DamagedStore) => 1,
            Err(Refusal::Busy) => 2,
            Err(Refusal::HostFailure) => 3,
            _ => panic!(),
        };
        vector("visit", &[&[mask, code]]);
    }
    for len in 0..=10 {
        let data = vec![3; len];
        for found in [true, false] {
            let r = crate::original::read_head(found.then_some(data.clone()));
            vector(
                "head",
                &[
                    &[found as u8, r.is_ok() as u8],
                    &r.unwrap_or(0).to_be_bytes(),
                    &data,
                ],
            );
        }
    }
}
