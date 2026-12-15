// Scratch adapter. The compiled K owner retains all rectangle and tree data.
use super::geometry::*;
use core::cell::RefCell;
use exact_layout::*;

pub(super) struct Bands {
    session: RefCell<lb_native::host::Session>,
    #[cfg(test)]
    using_tree: bool,
}

impl Default for Bands {
    fn default() -> Self {
        let mut session = lb_native::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session: RefCell::new(session),
            #[cfg(test)]
            using_tree: false,
        }
    }
}

fn unpack(v: u64) -> (U, U) {
    (U::from_raw((v >> 32) as i32), U::from_raw(v as i32))
}

impl Bands {
    pub fn add(&mut self, e: ExclusionRect) {
        let r = e.rect;
        let session = self.session.get_mut();
        assert!(session
            .add(
                0,
                e.side as u32,
                r.x.raw(),
                r.y.raw(),
                r.width.raw(),
                r.height.raw()
            )
            .unwrap());
        #[cfg(test)]
        {
            self.using_tree = session.promoted(0).unwrap();
        }
    }

    pub fn next_bottom(&self, y: U) -> Option<U> {
        let v = self.session.borrow_mut().next_bottom(0, y.raw()).unwrap();
        match v {
            2147483648 => None,
            _ => Some(U::from_raw(v.try_into().unwrap())),
        }
    }

    pub fn edges(&self, top: U, bottom: U) -> [Option<U>; 2] {
        let word = self
            .session
            .borrow_mut()
            .edges(0, top.raw(), bottom.raw())
            .unwrap();
        let (l, r) = unpack(word);
        [(l != U::MIN).then_some(l), (r != U::MAX).then_some(r)]
    }

    pub fn free(
        &self,
        origin: LayoutPoint,
        top: U,
        bottom: U,
        width: U,
        direction: Direction,
    ) -> Vec<(U, U)> {
        let word = self
            .session
            .borrow_mut()
            .free(
                0,
                origin.x.raw(),
                origin.y.raw(),
                top.raw(),
                bottom.raw(),
                width.raw(),
                direction as u32,
            )
            .unwrap();
        vec![unpack(word)]
    }
}
