#![allow(dead_code, unused_imports)]
#[path = "store_probe/cache.rs"]
mod cache;
include!("../tests/comparison/shared.rs");
#[path = "../../collection/probe/rows.rs"]
mod rows;
mod output {
    include!("../../collection/probe/output.rs");
    include!("output_case.inc");
}
fn vector(name: &str, bytes: &[u8]) {
    print!("{name} ");
    for b in bytes {
        print!("{b:02x}")
    }
    println!();
}
mod store {
    include!("../../collection/probe/store.rs");
    struct Trial {
        log: Vec<u8>,
        replies: Vec<u8>,
        stop: u8,
    }
    impl Store for Trial {
        fn get(&self, _: &[u8]) -> Result<Option<Value>, Refusal> {
            unreachable!()
        }
        fn get_many(&self, _: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
            unreachable!()
        }
        fn range(
            &self,
            _: Range<'_>,
            _: &mut dyn FnMut(&[u8], &[u8]) -> bool,
        ) -> Result<(), Refusal> {
            unreachable!()
        }
        fn space(&self) -> Result<Space, Refusal> {
            unreachable!()
        }
        fn commit(&mut self, _: &Batch, _: Durability) -> Result<(), Refusal> {
            self.log.push(2);
            match self.replies.remove(0) {
                0 => Ok(()),
                1 => Err(Refusal::Busy),
                _ => Err(Refusal::Full),
            }
        }
        fn maintain(&mut self) -> Result<bool, Refusal> {
            Ok(false)
        }
    }
    fn before(
        s: &mut Trial,
        (bytes, entries): Request,
        _: &mut Maintain<'_, Trial>,
    ) -> Result<(), Refusal> {
        s.log.extend([bytes as u8, entries as u8, 1]);
        if s.stop == 1 {
            Err(Refusal::Busy)
        } else {
            Ok(())
        }
    }
    fn pending(
        s: &mut Trial,
        _: Request,
        maintain: &mut Maintain<'_, Trial>,
    ) -> Result<bool, Refusal> {
        s.log.push(3);
        if s.stop == 3 {
            Err(Refusal::Full)
        } else {
            maintain(s)
        }
    }
    fn io(x: u64) -> FileIo {
        FileIo {
            write_bytes: x,
            sync_calls: x + 1,
            directory_syncs: x + 2,
            read_calls: x + 3,
            read_bytes: x + 4,
            write_calls: x + 5,
            idle_log_bytes: x + 6,
            fill_log_bytes: x + 7,
            renames: x + 8,
            maintenance_slices: x + 9,
            ..Default::default()
        }
    }
    fn as_bytes(v: FileIo) -> [u8; 10] {
        [
            v.write_bytes,
            v.sync_calls,
            v.directory_syncs,
            v.read_calls,
            v.read_bytes,
            v.write_calls,
            v.idle_log_bytes,
            v.fill_log_bytes,
            v.renames,
            v.maintenance_slices,
        ]
        .map(|n| n as u8)
    }
    pub(super) fn trials() {
        use exact_store_api::Operation as Op;
        let batch = Batch::new([
            Op::Put(b"foo".to_vec(), vec![0; 11]),
            Op::Delete(b"bar".to_vec()),
        ])
        .unwrap();
        for stop in [0, 1, 3] {
            for replies in [
                vec![0],
                vec![2],
                vec![1, 0],
                vec![1, 1, 2],
                vec![1, 1, 1, 0],
            ] {
                let mut trial = Trial {
                    log: vec![],
                    stop,
                    replies: replies.clone(),
                };
                let mut t = Commit {
                    given: Given::default(),
                    prepare_io: io(2),
                    events: vec![],
                };
                let result = work(
                    &mut trial,
                    &batch,
                    Durability::Strict,
                    (before, pending),
                    &|_| io(3),
                    &|_| Activity::Other,
                    Some(&mut t),
                );
                let mut v = vec![stop, replies.len() as u8];
                v.extend(replies);
                v.extend(trial.log);
                v.extend([
                    4,
                    match result {
                        Ok(()) => 0,
                        Err(Refusal::Busy) => 1,
                        Err(Refusal::Full) => 2,
                        _ => panic!(),
                    },
                ]);
                let (offer, all) = t.totals();
                v.extend(as_bytes(offer));
                v.extend(as_bytes(all));
                crate::vector("worker", &v)
            }
        }
    }
}
mod drive {
    include!("../../collection/probe/drive.rs");
    include!("drive_case.inc");
}
fn main() {
    store::trials();
    output::samples();
    drive::trials();
}
