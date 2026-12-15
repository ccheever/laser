// Scratch-only transparent recorder. Buffer one ordered trace per index,
// including operations performed on an empty index before its first add.
use core::cell::RefCell;
use core::fmt::Write;

#[derive(Default)]
pub(super) struct Bands {
    stock: StockBands,
    events: RefCell<String>,
}

impl core::ops::Deref for Bands {
    type Target = StockBands;
    fn deref(&self) -> &StockBands {
        &self.stock
    }
}

impl Bands {
    pub fn add(&mut self, e: ExclusionRect) {
        self.stock.add(e);
        let r = e.rect;
        write!(
            self.events.get_mut(),
            "add {} {} {} {} {} {}|",
            e.side as u32,
            r.x.raw(),
            r.y.raw(),
            r.width.raw(),
            r.height.raw(),
            self.stock.using_tree as u8
        )
        .unwrap();
    }
    pub fn next_bottom(&self, y: U) -> Option<U> {
        let v = self.stock.next_bottom(y);
        write!(
            self.events.borrow_mut(),
            "next {} {} {}|",
            y.raw(),
            v.is_some() as u8,
            v.unwrap_or(Z).raw()
        )
        .unwrap();
        v
    }
    pub fn edges(&self, t: U, b: U) -> [Option<U>; 2] {
        let v = self.stock.edges(t, b);
        write!(
            self.events.borrow_mut(),
            "edge {} {} {} {}|",
            t.raw(),
            b.raw(),
            v[0].unwrap_or(U::MIN).raw(),
            v[1].unwrap_or(U::MAX).raw()
        )
        .unwrap();
        v
    }
    pub fn free(&self, o: LayoutPoint, t: U, b: U, w: U, dir: Direction) -> Vec<(U, U)> {
        let v = self.stock.free(o, t, b, w, dir);
        assert_eq!(v.len(), 1);
        write!(
            self.events.borrow_mut(),
            "free {} {} {} {} {} {} {} {}|",
            o.x.raw(),
            o.y.raw(),
            t.raw(),
            b.raw(),
            w.raw(),
            dir as u32,
            v[0].0.raw(),
            v[0].1.raw()
        )
        .unwrap();
        v
    }
}

impl Drop for Bands {
    fn drop(&mut self) {
        if !self.events.get_mut().is_empty() {
            eprintln!("lb-trace {}", self.events.get_mut());
        }
    }
}
