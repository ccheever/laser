// The native binding borrows a page at a time. Only Rust APIs returning
// &[u8] need a contiguous projection. Ordering never materializes it.
const KEY_WIDTH: usize = 4096;
struct ViewsPages {
    head: std::cell::RefCell<crate::kv::GcKeyHead>,
    width: usize,
    parts: Vec<(crate::kv::GcKeyPart, Vec<u8>)>,
    projection: std::cell::OnceCell<Vec<u8>>,
}
pub struct ViewsKey(Rc<ViewsPages>);

impl ViewsKey {
    pub(crate) fn capture(scope: (u32, u32), bytes: &[u8]) -> Self {
        static ISSUED: std::sync::Mutex<u64> = std::sync::Mutex::new(0);
        let scope = (u64::from(scope.0) << 32) | u64::from(scope.1);
        let mut head =
            crate::kv::gc_pieces_begin(&mut ISSUED.lock().unwrap(), scope, bytes.len() as u64)
                .unwrap();
        assert_ne!(head.serial, 0);
        let mut parts = Vec::new();
        let width = KEY_WIDTH - (head.serial as usize & 1);
        for src in bytes.chunks(width) {
            let mut page = vec![0; src.len()];
            let part = crate::kv::gc_pieces_write(&mut head, src, &mut page).unwrap();
            assert_eq!(part.serial, head.serial);
            parts.push((part, page));
        }
        assert!(crate::kv::gc_pieces_seal(&mut head).unwrap());
        Self(Rc::new(ViewsPages {
            width,
            head: head.into(),
            parts,
            projection: Default::default(),
        }))
    }

    fn serial(&self) -> u64 {
        self.0.head.borrow().serial
    }
}
impl From<&[u8]> for ViewsKey {
    fn from(bytes: &[u8]) -> Self {
        Self::capture((0, 0), bytes)
    }
}
impl Clone for ViewsKey {
    fn clone(&self) -> Self {
        let serial = self.serial();
        assert!(crate::kv::gc_pieces_share(&mut self.0.head.borrow_mut(), serial).unwrap());
        Self(self.0.clone())
    }
}
impl Drop for ViewsKey {
    fn drop(&mut self) {
        let serial = self.serial();
        let code = crate::kv::gc_pieces_drop(&mut self.0.head.borrow_mut(), serial);
        if !std::thread::panicking() {
            assert_eq!(
                code.unwrap(),
                if Rc::strong_count(&self.0) == 1 { 2 } else { 1 }
            );
        }
    }
}
impl std::ops::Deref for ViewsKey {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.0.projection.get_or_init(|| {
            let head = self.0.head.borrow();
            let mut bytes = Vec::with_capacity(head.length as usize);
            for (part, page) in &self.0.parts {
                let start = bytes.len();
                bytes.resize(start + page.len(), 0);
                let n =
                    crate::kv::gc_pieces_read(&head, part, page, start as u64, &mut bytes[start..])
                        .unwrap();
                assert_eq!(n, part.count);
            }
            bytes
        })
    }
}
impl std::fmt::Debug for ViewsKey {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        (**self).fmt(f)
    }
}
impl PartialEq for ViewsKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for ViewsKey {}
impl PartialOrd for ViewsKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ViewsKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order(0, other, 0)
    }
}
impl ViewsKey {
    fn order(&self, left: u64, other: &Self, right: u64) -> std::cmp::Ordering {
        // Public callers can also construct Owner from an unscoped byte
        // slice. Include the enclosing Owner's namespace in either case.
        let mut a = *self.0.head.borrow();
        let mut b = *other.0.head.borrow();
        a.scope = left;
        b.scope = right;
        let mut cursor = crate::kv::gc_pieces_order(&a, &b).unwrap();
        let mut code = cursor.code;
        while code == 4 {
            let at = cursor.at as usize;
            let (x, left) = &self.0.parts[at / self.0.width];
            let (y, right) = &other.0.parts[at / other.0.width];
            code = crate::kv::gc_pieces_compare(&mut cursor, &a, &b, x, y, left, right).unwrap();
        }
        match code {
            1 => std::cmp::Ordering::Less,
            2 => std::cmp::Ordering::Equal,
            3 => std::cmp::Ordering::Greater,
            _ => panic!("invalid instance loan"),
        }
    }
}

impl PartialEq for Owner {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Owner {}
impl PartialOrd for Owner {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Owner {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        let scope = |(a, b): (u32, u32)| (u64::from(a) << 32) | u64::from(b);
        match (self, other) {
            (Self::Entity(a), Self::Entity(b)) => a.cmp(b),
            (Self::Entity(_), _) => Ordering::Less,
            (_, Self::Entity(_)) => Ordering::Greater,
            (Self::Instance { scope: a, key: x }, Self::Instance { scope: b, key: y }) => {
                x.order(scope(*a), y, scope(*b))
            }
        }
    }
}
