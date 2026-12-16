// A Kept record keeps this handle. Slot and cell views below are copies
// for the duration of a call into the existing keyed tree or evaluator.
struct Payload(core::cell::RefCell<payload_ffi::host::Session>);

impl Payload {
    fn new(reads: &BTreeSet<usize>, key: usize, own: bool, body: usize) -> Self {
        let mut s = payload_ffi::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        let cells: Vec<u32> = reads.iter().map(|&v| v.try_into().unwrap()).collect();
        assert!(s.receive(0, key as u64, body as u64, own, &cells).unwrap());
        Self(core::cell::RefCell::new(s))
    }
    fn attach(&mut self, slots: impl IntoIterator<Item=SlotId>) {
        let ids: Vec<_> = slots.into_iter()
            .map(|s| u64::from(s.generation)<<32 | u64::from(s.slot)).collect();
        assert!(self.0.get_mut().attach(0, &ids).unwrap());
    }
    fn reprice(&mut self, before: usize, after: usize) {
        assert!(self.0.get_mut().reprice(0, before as u64, after as u64).unwrap());
    }
    fn field(&self, n: u32) -> usize {
        self.0.borrow_mut().measure(0,n).unwrap().try_into().unwrap()
    }
    fn key_bytes(&self) -> usize { self.field(0) }
    fn bytes(&self) -> usize { self.field(1) }
    fn own(&self) -> bool { self.field(2)!=0 }
    fn len(&self) -> usize { self.field(4) }
    fn cells(&self) -> Vec<usize> {
        (0..self.field(3)).map(|i|
            self.0.borrow_mut().cell(0,i as u32).unwrap().checked_sub(1).unwrap() as usize
        ).collect()
    }
    fn slot(&self, i: usize) -> SlotId {
        let v = self.0.borrow_mut().slot(0,i as u32).unwrap();
        SlotId {slot: v as u32, generation: (v>>32) as u32}
    }
    fn slots(&self) -> Vec<SlotId> {
        (0..self.len()).map(|i| self.slot(i)).collect()
    }
}

// Cell zero of a private K reverse index is the dirty identity set.
struct Affected<'a>(&'a Rows,readers::Readers);
impl<'a> Affected<'a> {
    fn insert(&mut self, id:&str) {self.1.add(0,id);}
    fn extend(&mut self, ids:impl Iterator<Item=&'a str>) {
        for id in ids {self.insert(id);}
    }
    fn contains(&self,id:&str)->bool { self.1.member(id) }
    fn len(&self)->usize { self.1.count(0) }
    fn keys(&self)->Vec<&'a str> {
        self.1.ids(0).map(|id|self.0.kept[self.0.at.indexed(&id)].identity.as_str()).collect()
    }
}

fn visit_order<T>(items:Vec<T>, index:impl Fn(&T)->usize)->Vec<T> {
    let positions:Vec<_>=items.iter().map(|t|index(t) as u32).collect();
    let mut order=vec![0;positions.len()*3];
    assert!(abi::cp_rows_sequence(&positions,&mut order).unwrap());
    let mut loans:Vec<_>=items.into_iter().map(Some).collect();
    order.chunks_exact(3).map(|r|loans[r[1] as usize].take().unwrap()).collect()
}
