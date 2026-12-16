use exact_game_store::Kind;

fn inspect<T>(kind: Kind, rows: usize, owned: bool, saved: bool, id: u64) {
    let width = std::mem::size_of::<T>();
    let alignment = std::mem::align_of::<T>();
    let drops = std::mem::needs_drop::<T>();
    println!(
        "registry,{rows},{width},{alignment},{},{},{},{},{},{},{},{},{},{}",
        id as u32, id >> 32, owned as u32, drops as u32, saved as u32,
        kind.id() as u32, kind.id() >> 32, kind.class() as u32,
        kind.page_bytes(), kind.shape().is_some() as u32,
    );
}

pub fn observe() {
    statlabels();
    for rows in [64, 512] {
        for id in [0, 17, 1 << 47, u64::MAX] {
            inspect::<u32>(Kind::saved::<u32>(id, "saved", rows), rows, false, true, id);
            inspect::<u32>(Kind::saved_owned::<u32>(id, "owned", rows), rows, true, true, id);
            inspect::<()>(Kind::derived::<()>(id, "empty", rows), rows, false, false, id);
            inspect::<Vec<u8>>(Kind::derived_owned::<Vec<u8>>(id, "bytes", rows), rows, true, false, id);
        }
    }
    for rows in [64,512] {
        lifecycle(rows,true);
        lifecycle(rows,false);
    }
}

use exact_game_store::{Class, Component, ListId, Listed, Store, Stored};
use std::{cell::RefCell, rc::Rc};

struct Observed(u32, Rc<RefCell<Vec<(u32,u32)>>>);
impl Component for Observed {
    const ID: u64 = 777;
    const LIST: ListId = ListId(13);
    const INDEX: u32 = 0;
    const CLASS: Class = Class::Derived;
    const LISTED: Listed = Listed::by_the_list_macro();
}
impl Stored for Observed {}
impl Clone for Observed {
    fn clone(&self) -> Self {
        self.1.borrow_mut().push((1,self.0));
        Self(self.0, self.1.clone())
    }
}
impl Drop for Observed {
    fn drop(&mut self) {
        self.1.borrow_mut().push((2,self.0));
    }
}

// Directly observe the callback order of the stock store. Reuse the
// capture, write, restore and release sequence from tests/store.rs.
fn lifecycle(rows: usize, sparse: bool) {
    let kind = Kind::derived_owned::<Observed>(Observed::ID,"Observed",rows);
    let mut s = Store::new(rows,vec![(Observed::LIST,vec![kind])]);
    let mut mask = [0u64;8];
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut first = None;
    for i in 0..rows {
        let e = s.spawn(());
        if !sparse || matches!(i%64, 0|2|63) && (i/64 != 2) {
            s.insert(e,Observed(i as u32,log.clone()));
            first.get_or_insert(e);
            mask[i/64] |= 1 << (i%64);
        }
    }
    let capture = s.capture();
    let mut guard = s.require_mut::<Observed>(first.unwrap());
    let _ = &mut *guard;
    drop(guard);
    s.restore(&capture);
    drop(capture);
    drop(s);
    let mut seen = [0u64;8];
    let mut previous = 0;
    for &(op,row) in log.borrow().iter() {
        let word = row as usize / 64;
        let full = mask[word];
        if op != previous || seen[word] == full {
            seen = [0;8];
            previous = op;
        }
        let done = seen[word];
        seen[word] |= 1 << (row%64);
        println!("lifecycle,{rows},{word},{op},{},{},{},{},{row}",full as u32,full>>32,done as u32,done>>32);
    }
}

fn statlabels() {
    let column = exact_game_store::ColumnStats {
        id: 93, name: "example", class: Class::Look, row_bytes: 32, page_rows: 512,
        live_rows: 0, allocated_pages: 0, page_slots: 0, pages_copied: 3,
        bytes_copied: 10, rows_written: 8, copied_subpages_64: 1,
    };
    let text = format!("{column:?}");
    let (name, fields) = text.split_once(" { ").unwrap();
    let mut labels = name.to_string();
    for field in fields.split(", ") {
        labels.push('|');
        labels.push_str(field.split_once(": ").unwrap().0);
    }
    print!("statlabels,{}",labels.len());
    for b in labels.as_bytes() {
        print!(",{b}");
    }
    println!();
}
