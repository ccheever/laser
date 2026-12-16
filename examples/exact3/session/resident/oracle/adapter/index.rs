// The generated owner holds every key, its live rank, the reusable slot
// index and the pending ticket FIFO. A host payload can have a destructor.
// K returns the slot to fill or release and never retains a Rust address.
struct ResidentIndex(std::cell::RefCell<resident_k::tickets::host::Session>);

impl Default for ResidentIndex {
    fn default() -> Self {
        let mut owner = resident_k::tickets::host::Session::new(1).unwrap();
        owner.create(0).unwrap();
        Self(std::cell::RefCell::new(owner))
    }
}

impl ResidentIndex {
    fn len(&self) -> usize { self.0.borrow_mut().size(0).unwrap() as usize }
    fn is_empty(&self) -> bool { self.len() == 0 }
    fn contains(&self, ticket: &Ticket) -> bool { self.lookup(ticket).is_some() }
    fn lookup(&self, ticket: &Ticket) -> Option<usize> {
        self.0.borrow_mut().lookup(0, *ticket).unwrap().checked_sub(1).map(|i| i as usize)
    }
    fn insert(&mut self, ticket: Ticket) -> bool {
        let result = self.0.get_mut().put(0, ticket).unwrap();
        assert_ne!(result, 0);
        result >> 32 != 0
    }
    fn remove(&mut self, ticket: &Ticket) -> bool {
        self.0.get_mut().erase(0, *ticket).unwrap() != 0
    }
    fn clear(&mut self) { assert!(self.0.get_mut().clear(0).unwrap()); }
    fn iter(&self) -> impl Iterator<Item = Ticket> + '_ {
        (0..self.len() as u32).map(|i| self.0.borrow_mut().key(0, i).unwrap())
    }
    fn keys(&self) -> Vec<Ticket> {
        let mut dst = vec![0; self.len()];
        assert!(self.0.borrow_mut().keys(0, &mut dst).unwrap());
        dst
    }
    fn retain_keys(&mut self, keys: &[Ticket]) -> Vec<u32> {
        let mut dropped = vec![0; self.len()];
        let n = self.0.get_mut().retain(0, keys, &mut dropped).unwrap();
        assert!(n <= dropped.len() as u64);
        dropped.truncate(n as usize);
        dropped
    }
}

#[derive(Default)]
struct ResidentQueue(ResidentIndex);

impl ResidentQueue {
    fn append(&mut self, tickets: &[Ticket]) {
        assert!(self.0.0.get_mut().append(0, tickets).unwrap());
    }
    fn drain(&mut self) -> Vec<Ticket> {
        let queue = self.0.0.get_mut();
        let mut out = vec![0; queue.queued(0).unwrap() as usize];
        assert!(queue.drain(0, &mut out).unwrap());
        out
    }
    #[cfg(test)]
    fn is_empty(&self) -> bool { self.0.0.borrow_mut().queued(0).unwrap() == 0 }
}

struct ResidentPayloads<T> {
    index: ResidentIndex,
    payload: Vec<Option<T>>,
}

impl<T> Default for ResidentPayloads<T> {
    fn default() -> Self { Self { index: ResidentIndex::default(), payload: Vec::new() } }
}

impl<T> ResidentPayloads<T> {
    fn contains_key(&self, t: &Ticket) -> bool { self.index.contains(t) }
    fn get(&self, t: &Ticket) -> Option<&T> { self.payload[self.index.lookup(t)?].as_ref() }
    fn get_mut(&mut self, t: &Ticket) -> Option<&mut T> {
        let slot = self.index.lookup(t)?;
        self.payload[slot].as_mut()
    }
    fn insert(&mut self, t: Ticket, value: T) {
        let slot = self.index.0.get_mut().put(0, t).unwrap() as u32;
        assert_ne!(slot, 0);
        if slot as usize > self.payload.len() { self.payload.push(None); }
        self.payload[(slot-1) as usize] = Some(value);
    }
    fn remove(&mut self, t: &Ticket) -> Option<T> {
        let slot = self.index.0.get_mut().erase(0, *t).unwrap().checked_sub(1)?;
        self.payload[slot as usize].take()
    }
    fn retain_keys(&mut self, keys: &[Ticket]) {
        for slot in self.index.retain_keys(keys) {
            self.payload[(slot-1) as usize] = None;
        }
    }
}

impl<T> std::ops::Index<&Ticket> for ResidentPayloads<T> {
    type Output = T;
    fn index(&self, t: &Ticket) -> &Self::Output { self.get(t).expect("unreleased ticket") }
}

impl<C> ResidentPayloads<(C, Seen)> {
    fn iter(&self) -> impl Iterator<Item = (&Ticket, &(C, Seen))> {
        (0..self.index.len() as u32).map(move |i| {
            let slot = self.index.0.borrow_mut().slot(0, i).unwrap();
            let pair = self.payload[(slot-1) as usize].as_ref().unwrap();
            let key = self.index.0.borrow_mut().key(0, i).unwrap();
            // Rust readers borrow the key. Check the borrowed field against
            // K's authoritative key before letting the reference escape.
            assert_eq!(key, pair.1.capability.ticket, "held ticket differs from K index");
            (&pair.1.capability.ticket, pair)
        })
    }
    fn keys(&self) -> impl Iterator<Item = &Ticket> { self.iter().map(|(t, _)| t) }
    #[cfg(test)]
    fn values(&self) -> impl Iterator<Item = &(C, Seen)> { self.iter().map(|(_, v)| v) }
}
