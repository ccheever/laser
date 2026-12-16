use crate::projection::host::Session;

pub(crate) struct Rows {
    session: RefCell<Session>,
    // Registration assigns equal static strings a stable dense ID.
    registration: Catalog,
    strings: Vec<&'static str>,
    names: Names,
    table: Vec<PublicationChange>,
    additions: Vec<PublicationChange>,
}

fn blank() -> Session {
    let mut session = Session::new(1).unwrap();
    session.create(0).unwrap();
    session
}

impl Clone for Rows {
    fn clone(&self) -> Self {
        let mut source = self.session.borrow_mut();
        let mut target = blank();
        let mut loan = [0; 9];
        assert!(source.snapshot(0, u32::MAX, &mut loan).unwrap());
        assert!(target.restore(0, u32::MAX, &loan).unwrap());
        for i in 0..u32::try_from(loan[5]).unwrap() {
            assert!(source.snapshot(0, i, &mut loan).unwrap());
            assert!(target.restore(0, i, &loan).unwrap());
        }
        Self {
            session: RefCell::new(target),
            registration: self.registration.clone(),
            strings: self.strings.clone(),
            names: self.names.clone(),
            table: self.table.clone(),
            additions: Vec::new(),
        }
    }
}

impl Rows {
    fn new(look: u64) -> Self {
        let mut session = blank();
        assert!(session.attach(0, look).unwrap());
        let mut rows = Self {
            session: RefCell::new(session),
            registration: Catalog::new(),
            strings: Vec::new(),
            names: Names::default(),
            table: Vec::new(),
            additions: Vec::new(),
        };
        rows.registration.freeze();
        rows.prepare();
        rows
    }
    pub(crate) fn prepare(&mut self) {
        assert!(self.session.get_mut().prepare(0).unwrap());
        self.additions.clear();
    }
    pub(crate) fn begin(&mut self, serial: u64) {
        assert!(self.session.get_mut().begin(0, serial).unwrap());
    }
    pub(crate) fn reserve(&mut self) {
        let n = self.session.get_mut().reserve(0).unwrap();
        assert_ne!(n, u64::MAX);
        self.names.reserve(n as usize);
        self.additions.reserve(n as usize);
    }
    pub(crate) fn record<'a>(
        &mut self,
        look: u64,
        slot: usize,
        withdrawal: bool,
        removed: impl FnOnce() -> &'a dyn std::any::Any,
    ) {
        let session = self.session.get_mut();
        let name = match session.route(0, look, withdrawal).unwrap() {
            1 => return,
            2 => u32::MAX,
            3 => {
                let name = removed().downcast_ref::<Published>().unwrap().0.name();
                self.registration.get(name).unwrap().try_into().unwrap()
            }
            _ => unreachable!(),
        };
        assert!(session.record(0, look, slot as u64, name).unwrap());
    }
}
