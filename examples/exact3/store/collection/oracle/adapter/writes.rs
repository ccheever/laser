use col_boundary::writes::host::Session;
use std::cell::{OnceCell, RefCell};
pub(crate) struct Writes(OnceCell<RefCell<Session>>, Option<usize>);
impl Writes {
    pub(crate) fn new(limit: Option<usize>) -> Self {
        Self(OnceCell::new(), limit)
    }
    fn session(&self) -> &RefCell<Session> {
        self.0.get_or_init(|| {
            let limit = self.1;
            let mut session = Session::new(1).unwrap();
            session.create(0).unwrap();
            assert!(session
                .begin(0, limit.is_some(), limit.unwrap_or_default() as u64)
                .unwrap());
            RefCell::new(session)
        })
    }
    fn reply(&self, code: u32) -> Result<(), Refusal> {
        match code {
            0 => Ok(()),
            1 => Err(Refusal::WrongKey),
            2 => {
                let mut k = self.session().borrow_mut();
                Err(Refusal::OversizeBatch(Size {
                    actual: k.actual(0).unwrap(),
                    limit: k.bound(0).unwrap(),
                }))
            }
            3 => Err(Refusal::Full),
            _ => unreachable!(),
        }
    }
    pub(crate) fn visit(&mut self) -> Result<(), Refusal> {
        if self.1.is_none() {
            return Ok(());
        }
        let code = self.session().borrow_mut().visit(0).unwrap();
        self.reply(code)
    }
    pub(crate) fn payload(&self, bytes: usize) -> Result<(), Refusal> {
        if self.1.is_none() {
            return Ok(());
        }
        let code = self
            .session()
            .borrow_mut()
            .payload(0, bytes as u64)
            .unwrap();
        self.reply(code)
    }
    pub(crate) fn forget_mark(&mut self, key: &[u8]) {
        self.session().borrow_mut().forget(0, key).unwrap();
    }
    fn write(
        &mut self,
        key: Vec<u8>,
        value: Option<Vec<u8>>,
        collapse: bool,
    ) -> Result<(), Refusal> {
        let code = self
            .session()
            .borrow_mut()
            .write(
                0,
                &key,
                value.as_deref().unwrap_or_default(),
                value.is_none(),
                collapse,
            )
            .unwrap();
        self.reply(code)
    }
    fn entry(k: &mut Session, i: u32, keys_only: bool) -> (Vec<u8>, Option<Vec<u8>>) {
        let mut sizes = [0; 2];
        let tag = k.lengths(0, i, &mut sizes).unwrap();
        assert_ne!(tag, 0);
        let mut key = vec![0; sizes[0] as usize];
        let mut value = vec![0; if keys_only { 0 } else { sizes[1] as usize }];
        assert!(k.fetch(0, i, &mut key, &mut value, keys_only).unwrap());
        (key, (tag == 2).then_some(value))
    }
    fn walk(
        k: &mut Session,
        mode: u32,
        first: u32,
        end: u32,
        mut emit: impl FnMut(u32, Vec<u8>, Option<Vec<u8>>) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let mut cursor = [first];
        let mut item = None;
        loop {
            let action = col_boundary::col_write_next(
                mode,
                &mut cursor,
                end,
                item.is_some(),
                matches!(&item, Some((_, None))),
            )
            .unwrap();
            match action {
                0 | 6 => return Ok(()),
                1 => item = Some(Self::entry(k, cursor[0], mode == 1)),
                2..=5 => {
                    let (key, v) = item.take().unwrap();
                    emit(action, key, v)?
                }
                _ => unreachable!(),
            }
        }
    }
    pub(crate) fn orders(&self, bounds: (Bound<&[u8]>, Bound<&[u8]>)) -> Vec<Vec<u8>> {
        let (Bound::Included(lo), Bound::Excluded(hi)) = bounds else {
            unreachable!()
        };
        let mut k = self.session().borrow_mut();
        let start = k.lower(0, lo).unwrap();
        let end = k.lower(0, hi).unwrap();
        let mut keys = vec![];
        Self::walk(&mut k, 1, start, end, |_, key, _| {
            keys.push(key);
            Ok(())
        })
        .unwrap();
        keys
    }
    pub(crate) fn rekey(self, rename: impl Fn(Vec<u8>) -> Vec<u8>) -> Result<Self, Refusal> {
        let mut k = self.session().borrow_mut();
        let mut result = Self::new(None);
        let end = k.count(0).unwrap();
        Self::walk(&mut k, 2, 0, end, |_, key, value| {
            result.write(rename(key), value, false)
        })?;
        assert!(result
            .session()
            .borrow_mut()
            .carry(0, k.debt(0).unwrap())
            .unwrap());
        Ok(result)
    }
    pub(crate) fn limit_submitted(&self, limit: usize) -> Result<(), Refusal> {
        let code = self
            .session()
            .borrow_mut()
            .check(0, limit as u64, false)
            .unwrap();
        self.reply(code)
    }
    pub(crate) fn finish(self, light: bool) -> Result<StoreBatch, Refusal> {
        let limit = col_boundary::col_write_limit(light).unwrap();
        let code = self.session().borrow_mut().check(0, limit, true).unwrap();
        self.reply(code)?;
        let mut k = self.session().borrow_mut();
        let end = k.count(0).unwrap();
        let mut ops = Vec::with_capacity(end as usize);
        Self::walk(&mut k, 3, 0, end, |tag, key, value| {
            ops.push(match tag {
                4 => Operation::Delete(key),
                5 => Operation::Put(key, value.unwrap()),
                _ => unreachable!(),
            });
            Ok(())
        })?;
        StoreBatch::new(ops).map_err(store_refusal)
    }
}
