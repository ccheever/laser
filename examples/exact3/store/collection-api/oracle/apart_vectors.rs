use super::*;
pub fn run() {
    let a = APART.unwrap();
    let mut random = 12345678;
    for scalar in [Scalar::Text, Scalar::Bytes] {
        let c = Collection {
            id: 7,
            holding: Holding::Windowed,
            shape: 2,
            version: 3,
            fields: &[
                Field {
                    number: 1,
                    scalar: Scalar::Unsigned,
                    nullable: false,
                    apart: None,
                },
                Field {
                    number: 9,
                    scalar,
                    nullable: true,
                    apart: APART,
                },
            ],
            primary: &[1],
            order: &[],
            prefix_len: 0,
        };
        let key = b"C\x01\0\0\0\x07\x01key".to_vec();
        let d = Descriptor {
            sources: &[],
            collections: std::slice::from_ref(&c),
        };
        for n in [0, 1, 55, 56, 64, 65, 257] {
            let bytes: Vec<_> = (0..n).map(|_| (next(&mut random) % 128) as u8).collect();
            let v = if scalar == Scalar::Text {
                Value::Text(String::from_utf8(bytes.clone()).unwrap())
            } else {
                Value::Bytes(bytes.clone())
            };
            let row = Row {
                shape: 2,
                version: 3,
                fields: vec![Value::Unsigned(2), v],
            };
            let x = [spec(&d), wire(&key), wire(&row)].concat();
            let p = (a.stored)(&c, &key, &row, &[]).unwrap();
            let mut answer = wire(&p.writes[0].0);
            answer.extend(wire(&p.writes[0].1));
            let mut b = vec![];
            (a.encode)(&p.body, &p.summaries, &mut b).unwrap();
            answer.extend(wire(&b));
            let (mut body, sums) = (a.decode)(&mut &b[..]).unwrap();
            answer.extend(wire(&(a.position)(&c, &body, &sums).unwrap()));
            let held = (a.stored)(&c, &key, &row, &sums).unwrap();
            answer.push(held.writes.len() as u8);
            answer.push((a.same)(&body, &sums, &held.body, &held.summaries) as u8);
            let mut damaged = bytes.clone();
            if n == 0 {
                damaged.push(1)
            } else {
                damaged[0] ^= 1;
            }
            answer.push((a.fill)(scalar, &sums[0], damaged).is_some() as u8);
            answer.push((a.complete)(&c, &mut body.clone(), &sums, &[None], None).unwrap() as u8);
            answer.push(
                (a.complete)(&c, &mut body.clone(), &sums, &[None], Some((&row, &sums))).unwrap()
                    as u8,
            );
            answer.push((a.fill_row)(
                &c,
                Some((&mut body, &sums)),
                &mut vec![Some(bytes)].into_iter(),
            ) as u8);
            answer.extend(wire(&body));
            let mut cleared = row.clone();
            cleared.fields[1] = Value::Null;
            let deleted = (a.stored)(&c, &key, &cleared, &sums).unwrap();
            answer.extend(wire(&deleted.writes[0].1));
            emit(55, &x, 0, &answer);
        }
    }
}

use exact_store_api::{Operation, Range, Refusal as StoreError};
use std::cell::RefCell;
use std::ops::Bound::{Excluded, Included};
struct Host {
    mode: u8,
    stored: Option<Vec<u8>>,
    log: RefCell<Vec<u8>>,
}
impl Access for Host {
    fn read_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Vec<u8>>>, StoreError> {
        for key in keys {
            self.log.borrow_mut().extend(wire(&key.to_vec()));
        }
        match self.mode {
            1 => Err(StoreError::Busy),
            2 => Ok(vec![]),
            _ => Ok(vec![self.stored.clone()]),
        }
    }
    fn visit(
        &self,
        range: Range<'_>,
        visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), StoreError> {
        let (Included(lo), Excluded(hi)) = (range.lo, range.hi) else {
            panic!()
        };
        assert_eq!((range.limit, range.reverse), (1, false));
        self.log.borrow_mut().extend(wire(&lo.to_vec()));
        self.log.borrow_mut().extend(wire(&hi.to_vec()));
        if self.mode == 3 {
            return Err(StoreError::Busy);
        }
        if self.mode == 4 || (self.mode == 5 && lo.get(6) == Some(&6)) {
            assert!(!visit(lo, b""));
        }
        Ok(())
    }
}
pub fn layouts() {
    let key = |id: u32| [vec![67, 1], id.to_be_bytes().to_vec(), vec![7]].concat();
    let a = APART.unwrap();
    for local in [true, false] {
        for mark in [None, APART] {
            let c = Collection {
                id: 255,
                holding: Holding::Resident,
                shape: 2,
                version: 3,
                fields: &[
                    Field {
                        number: 1,
                        scalar: Scalar::Unsigned,
                        nullable: false,
                        apart: None,
                    },
                    Field {
                        number: 9,
                        scalar: Scalar::Text,
                        nullable: true,
                        apart: mark,
                    },
                ],
                primary: &[1],
                order: &[],
                prefix_len: 0,
            };
            let d = Descriptor {
                sources: &[],
                collections: std::slice::from_ref(&c),
            };
            for stored in [
                None,
                Some(vec![]),
                Some(vec![0]),
                Some(vec![1]),
                Some(vec![0; 54]),
                Some(vec![0, 0, 0, 9]),
                Some(vec![0, 0, 0, 8, 0]),
            ] {
                for mode in 0..6 {
                    let input = [spec(&d), vec![local as u8, mode], wire(&stored)].concat();
                    let host = Host {
                        mode,
                        stored: stored.clone(),
                        log: RefCell::new(vec![]),
                    };
                    let mut writes = vec![];
                    let result = (a.open)(&d, key, &host, local, &mut writes);
                    let mut answer = host.log.into_inner();
                    let error = match result {
                        Ok(change) => {
                            answer.push(change.is_some() as u8);
                            0
                        }
                        Err(DescriptorError::OwnershipChanged(255)) => 113,
                        Err(DescriptorError::PagedOwnershipChanged(255)) => 115,
                        Err(DescriptorError::OpenStore(id, why)) => {
                            answer.extend(wire(&id));
                            answer.extend(wire(&why));
                            114
                        }
                        _ => unreachable!(),
                    };
                    for op in writes {
                        let (name, value) = match op {
                            Operation::Delete(k) => (k, None),
                            Operation::Put(k, v) => (k, Some(v)),
                        };
                        answer.extend(wire(&name));
                        answer.extend(wire(&value));
                    }
                    emit(56, &input, error, &answer);
                }
            }
        }
    }
}
