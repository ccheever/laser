use ash::vk::{DescriptorSet, Handle};
use gv_bridge::slot::host::Session;
use std::{cell::RefCell, marker::PhantomData};

pub(super) trait Words: Copy {
    fn pack(self) -> [u64; 4];
    fn unpack(w: [u64; 4]) -> Self;
}
impl Words for [u64; 4] {
    fn pack(self) -> Self {
        self
    }
    fn unpack(w: Self) -> Self {
        w
    }
}
impl Words for (u32, u32) {
    fn pack(self) -> [u64; 4] {
        [self.0.into(), self.1.into(), 0, 0]
    }
    fn unpack(w: [u64; 4]) -> Self {
        (w[0] as u32, w[1] as u32)
    }
}
impl Words for (u32, u64, u64) {
    fn pack(self) -> [u64; 4] {
        [self.0.into(), self.1, self.2, 0]
    }
    fn unpack(w: [u64; 4]) -> Self {
        (w[0] as u32, w[1], w[2])
    }
}
impl Words for (u32, DescriptorSet, bool) {
    fn pack(self) -> [u64; 4] {
        [self.0.into(), self.1.as_raw(), self.2.into(), 0]
    }
    fn unpack(w: [u64; 4]) -> Self {
        (w[0] as u32, DescriptorSet::from_raw(w[1]), w[2] != 0)
    }
}

pub(super) struct Slots<T> {
    session: RefCell<Session>,
    marker: PhantomData<T>,
}
impl<T> Default for Slots<T> {
    fn default() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session: RefCell::new(session),
            marker: PhantomData,
        }
    }
}
impl<T: Words> Slots<T> {
    pub fn get(&self, slot: u32) -> Option<T> {
        let mut s = self.session.borrow_mut();
        let pos = s.find(0, slot).unwrap();
        if pos == u32::MAX {
            return None;
        }
        Some(T::unpack(std::array::from_fn(|i| {
            s.word(0, pos, i as u32).unwrap()
        })))
    }
    pub fn set(&mut self, slot: u32, value: T) -> bool {
        let [a, b, c, d] = value.pack();
        match self.session.get_mut().set(0, slot, a, b, c, d).unwrap() {
            0 => false,
            1 => true,
            _ => panic!("slot allocation failed"),
        }
    }
}
