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
    pub(crate) fn orders(&self, bounds: (Bound<&[u8]>, Bound<&[u8]>)) -> Vec<Vec<u8>> {
        let (Bound::Included(lo), Bound::Excluded(hi)) = bounds else {
            unreachable!()
        };
        let mut k = self.session().borrow_mut();
        (k.lower(0, lo).unwrap()..k.lower(0, hi).unwrap())
            .filter_map(|i| {
                let (key, value) = Self::entry(&mut k, i, true);
                value.map(|_| key)
            })
            .collect()
    }
    pub(crate) fn rekey(self, rename: impl Fn(Vec<u8>) -> Vec<u8>) -> Result<Self, Refusal> {
        let mut k = self.session().borrow_mut();
        let mut result = Self::new(None);
        for i in 0..k.count(0).unwrap() {
            let (key, value) = Self::entry(&mut k, i, false);
            result.write(rename(key), value, false)?;
        }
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
        if light {
            let code = self.session().borrow_mut().check(0, 4096, true).unwrap();
            self.reply(code)?;
        }
        let mut k = self.session().borrow_mut();
        StoreBatch::new(
            (0..k.count(0).unwrap()).map(|i| match Self::entry(&mut k, i, false) {
                (key, Some(value)) => Operation::Put(key, value),
                (key, None) => Operation::Delete(key),
            }),
        )
        .map_err(store_refusal)
    }
}
