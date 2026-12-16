use crate::gc::{GcKeyHead, GcKeyPart};
use std::cmp::Ordering;

// The public Owner holds an Rc. Borrow it for the complete operation.
// Keep short keys on the stack and lend longer keys one page at a time.
struct KeyLoan {
    head: GcKeyHead,
    first: (GcKeyPart, [u8; 64]),
    pages: Vec<(GcKeyPart, Vec<u8>)>,
}
impl KeyLoan {
    fn new((space, index): (u32, u32), key: &[u8]) -> Self {
        thread_local! { static ISSUED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
        let head = ISSUED.with(|counter| {
            let mut issued = counter.get();
            let head =
                crate::gc::gc_looks_capture(&mut issued, space, index, key.len() as u64).unwrap();
            assert_ne!(head.serial, 0);
            counter.set(issued);
            head
        });
        let mut loan = Self {
            head,
            first: (GcKeyPart::default(), [0; 64]),
            pages: Vec::new(),
        };
        let (first, rest) = key.split_at(key.len().min(64));
        if !first.is_empty() {
            loan.first.0 =
                crate::gc::gc_looks_page(&mut loan.head, first, &mut loan.first.1).unwrap();
            assert_ne!(loan.first.0.serial, 0);
        }
        for chunk in rest.chunks(4096) {
            let mut buf = vec![0; chunk.len()];
            let p = crate::gc::gc_looks_page(&mut loan.head, chunk, &mut buf).unwrap();
            assert_ne!(p.serial, 0);
            loan.pages.push((p, buf));
        }
        assert!(crate::gc::gc_looks_finish(&mut loan.head).unwrap());
        loan
    }
    fn page(&self, at: u64) -> (&GcKeyPart, &[u8]) {
        if at < 64 {
            return (&self.first.0, &self.first.1);
        }
        let (p, b) = &self.pages[(at as usize - 64) / 4096];
        (p, b)
    }
    fn close(mut self) {
        let serial = self.head.serial;
        assert_eq!(
            crate::gc::gc_looks_release(&mut self.head, serial).unwrap(),
            2
        );
    }
    fn ordinal(self, channel: &str) -> Option<u32> {
        let (mut at, mut ordinal) = (0, 0);
        let value = loop {
            let (part, page) = self.page(at);
            let r = crate::gc::gc_looks_paged_ordinal(
                &self.head,
                part,
                page,
                channel.as_bytes(),
                &mut at,
                &mut ordinal,
            )
            .unwrap();
            if r != 1 {
                break (r != 0).then_some(r as u32);
            }
        };
        self.close();
        value
    }
    fn order(self, other: Self) -> Ordering {
        let mut cursor = crate::gc::gc_looks_order(&self.head, &other.head).unwrap();
        let mut code = cursor.code;
        while code == 4 {
            let (a, x) = self.page(cursor.at);
            let (b, y) = other.page(cursor.at);
            code = crate::gc::gc_looks_compare(&mut cursor, &self.head, &other.head, a, b, x, y)
                .unwrap();
        }
        self.close();
        other.close();
        match code {
            1 => Ordering::Less,
            2 => Ordering::Equal,
            3 => Ordering::Greater,
            _ => unreachable!(),
        }
    }
}

impl Ord for Owner {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Entity(a), Self::Entity(b)) => a.cmp(b),
            (Self::Entity(_), _) => Ordering::Less,
            (_, Self::Entity(_)) => Ordering::Greater,
            (Self::Instance { scope: a, key: x }, Self::Instance { scope: b, key: y }) => {
                KeyLoan::new(*a, x).order(KeyLoan::new(*b, y))
            }
        }
    }
}
impl PartialOrd for Owner {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Owner {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Owner {}
