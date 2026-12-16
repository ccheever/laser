// The native owner supplies a one-row window into the sorted route map.
// The shared API validates the registration and resolves duplicate owners.
pub(crate) struct SlotRoutes {
    header: crate::rc_native::RcSlotTable,
    routes: std::cell::RefCell<routes_host::host::Session>,
}
impl SlotRoutes {
    fn new(identity: u64) -> Self {
        let mut routes = routes_host::host::Session::new(1).unwrap();
        routes.create(0).unwrap();
        Self {
            header: crate::rc_native::rc_slots_new(identity).unwrap(),
            routes: std::cell::RefCell::new(routes),
        }
    }
    pub(crate) fn next(&self) -> u32 {
        self.header
            .slots
            .try_into()
            .expect("producer slots fit u32")
    }
    fn window(
        &self,
        id: u64,
    ) -> (
        u32,
        crate::rc_native::RcSlotTable,
        [crate::rc_native::RcSlotRoute; 2],
    ) {
        let mut row = [0u64; 2];
        let pos = self.routes.borrow_mut().window(0, id, &mut row).unwrap();
        let mut table = self.header;
        table.used = (pos >> 32) as u32;
        let mut rows = [crate::rc_native::RcSlotRoute::default(); 2];
        rows[0].look = row[0];
        rows[0].owner = row[1] as u32;
        (pos as u32, table, rows)
    }
    pub(crate) fn get(&self, id: u64) -> Option<u32> {
        let (_, table, rows) = self.window(id);
        crate::rc_native::rc_slot_find(&table, &rows, id)
            .unwrap()
            .try_into()
            .ok()
    }
    pub(crate) fn contains_key(&self, id: u64) -> bool {
        self.get(id).is_some()
    }
    fn bind(&mut self, producer: crate::rc_native::RcRegistrationState, id: u64) -> Option<u32> {
        let (at, mut table, mut rows) = self.window(id);
        match crate::rc_native::rc_slot_bind(&mut table, &mut rows, producer, id).unwrap() {
            0x100000000 => {
                assert!(self
                    .routes
                    .get_mut()
                    .insert(0, at, rows[0].look, rows[0].owner)
                    .unwrap());
                None
            }
            0x100000001 => panic!("foreign or stale producer"),
            owner => Some(owner.try_into().unwrap()),
        }
    }
}
