// Extra fixture for tests that exercise the memory dependency in isolation.
extern crate self as exact_store_memory;
use exact_store_api::*;
use std::path::Path;
use std::rc::Rc;
mod k {
    include!(env!("SC_FIXTURE_ABI"));
}
mod answers {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/answers.rs"));
}
mod bridge {
    include!(env!("SC_REFERENCE_ADAPTER"));
    #[derive(Default)]
    pub struct Directories(Rc<Directory>);
    pub struct Memory(Rc<Directory>, u64);
    impl Directories {
        fn acquire(&self, dir: &Path, epoch: u64, next: bool) -> Result<(Memory, u64), Refusal> {
            let r = &self.0;
            let need = r.reg.borrow()[0] + 24 + dir.as_os_str().len() as u64;
            let need = u32::try_from(need).map_err(|_| Refusal::Full)? as usize;
            if r.db.borrow().len() < need {
                r.db.borrow_mut().resize(need, 0);
            }
            let mut answer = [0; 3];
            match k::sc_fixture_open(
                &mut *r.reg.borrow_mut(),
                &mut *r.leases.borrow_mut(),
                &mut r.db.borrow_mut(),
                dir.as_os_str().as_encoded_bytes(),
                epoch,
                next,
                &mut answer,
            )
            .unwrap()
            {
                0 => Ok((Memory(r.clone(), answer[0]), answer[1])),
                4 => Err(Refusal::Superseded {
                    requested: epoch,
                    recorded: answer[2],
                }),
                5 => Err(Refusal::Busy),
                13 => Err(Refusal::CannotRecover("the epoch cannot advance".into())),
                code => panic!("registry error {code}"),
            }
        }
    }
    impl StoreDirectory for Directories {
        type Handle = Memory;
        fn open(&self, dir: &Path, epoch: u64) -> Result<Memory, Refusal> {
            self.acquire(dir, epoch, false).map(|p| p.0)
        }
        fn open_next(&self, dir: &Path) -> Result<(Memory, u64), Refusal> {
            self.acquire(dir, 0, true)
        }
        fn open_next_when(
            &self,
            _: &Path,
            _: &mut Admission<'_>,
        ) -> Result<Option<(Memory, u64)>, Refusal> {
            unreachable!("no admission callbacks in these fixtures")
        }
        fn close(&self, h: Memory) -> Result<(), Refusal> {
            self.0.close(Handle(&h.0, h.1))
        }
        fn destroy(&self, dir: &Path) -> Result<(), Refusal> {
            let r = &self.0;
            match k::sc_fixture_destroy(
                &mut *r.reg.borrow_mut(),
                &*r.leases.borrow(),
                &mut r.db.borrow_mut(),
                dir.as_os_str().as_encoded_bytes(),
            )
            .unwrap()
            {
                0 => Ok(()),
                5 => Err(Refusal::Busy),
                code => panic!("destroy failed {code}"),
            }
        }
    }
    impl Store for Memory {
        fn get(&self, key: &[u8]) -> Result<Option<Value>, Refusal> {
            Handle(&self.0, self.1).get(key)
        }
        fn get_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
            Handle(&self.0, self.1).get_many(keys)
        }
        fn range(
            &self,
            range: Range<'_>,
            visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
        ) -> Result<(), Refusal> {
            Handle(&self.0, self.1).range(range, visit)
        }
        fn commit(&mut self, b: &Batch, d: Durability) -> Result<(), Refusal> {
            Handle(&self.0, self.1).commit(b, d)
        }
        fn maintain(&mut self) -> Result<bool, Refusal> {
            Handle(&self.0, self.1).maintain()
        }
        fn space(&self) -> Result<Space, Refusal> {
            Handle(&self.0, self.1).space()
        }
    }
}
pub use bridge::Directories;
