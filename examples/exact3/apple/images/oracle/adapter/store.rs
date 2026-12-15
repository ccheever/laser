pub(super) mod bindings {
    include!(env!("AIM_STORE"));
}
use super::Pending;
use bindings::host::Session;
use std::cell::RefCell;

pub(super) fn owner() -> RefCell<Session> {
    let mut store = Session::new(1).unwrap();
    store.create(0).unwrap();
    RefCell::new(store)
}

// K assigns and retires every slot. Only the opaque engine payload lives here.
pub(super) struct Queue {
    store: RefCell<Session>,
    values: Vec<Option<Pending>>,
}

impl Queue {
    pub fn new() -> Self {
        Self {
            store: owner(),
            values: Vec::new(),
        }
    }
    pub fn len(&self) -> usize {
        self.store.borrow_mut().pending(0).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn slot(&self, i: usize) -> usize {
        self.store
            .borrow_mut()
            .index(0, i.try_into().unwrap())
            .unwrap() as usize
    }
    pub fn push_back(&mut self, value: Pending) {
        let id = self.store.get_mut().append(0).unwrap();
        assert_ne!(id, u32::MAX);
        if id as usize == self.values.len() {
            self.values.push(None);
        }
        assert!(self.values[id as usize].replace(value).is_none());
    }
    pub fn extend(&mut self, values: impl Iterator<Item = Pending>) {
        for value in values {
            self.push_back(value);
        }
    }
    pub fn front(&self) -> Option<&Pending> {
        self.values.get(self.slot(0))?.as_ref()
    }
    pub fn pop_front(&mut self) -> Option<Pending> {
        let id = self.store.get_mut().pop(0).unwrap();
        self.values.get_mut(id as usize)?.take()
    }
    pub fn iter(&self) -> impl Iterator<Item = &Pending> {
        (0..self.len()).map(|i| self.values[self.slot(i)].as_ref().unwrap())
    }
    #[cfg(test)]
    pub fn swap(&mut self, a: usize, b: usize) {
        let (a, b) = (self.slot(a), self.slot(b));
        self.values.swap(a, b);
    }
    #[cfg(test)]
    pub fn back_mut(&mut self) -> Option<&mut Pending> {
        let id = self.slot(self.len().checked_sub(1)?);
        self.values[id].as_mut()
    }
}
