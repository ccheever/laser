// The host lends ordered arrays of child pointers. The K radix digit
// selects each child. Only paths with at least one lease survive unlock.
#[derive(Default)]
struct Directory {
    children: Vec<Option<Box<Self>>>,
    page: Option<Box<Registry>>,
}
impl Directory {
    fn lend(&mut self, sid: u64, depth: u32) -> &mut Registry {
        let i = k::ce_windows_digit(sid, depth).unwrap() as usize;
        if i == 64 {
            return self.page.get_or_insert_default();
        }
        if self.children.is_empty() {
            self.children.resize_with(64, || None)
        }
        self.children[i]
            .get_or_insert_default()
            .lend(sid, depth + 1)
    }
    fn release(&mut self, sid: u64, depth: u32) -> bool {
        let i = k::ce_windows_digit(sid, depth).unwrap() as usize;
        if i == 64 {
            let Some(page) = self.page.as_mut() else {
                return true;
            };
            page.trim();
            if page.leases.is_empty() {
                self.page = None
            }
            return self.page.is_none();
        }
        if self.children.is_empty() {
            return true;
        }
        if self.children[i]
            .as_mut()
            .is_some_and(|child| child.release(sid, depth + 1))
        {
            self.children[i] = None;
        }
        if self.children.iter().all(Option::is_none) {
            self.children = Vec::new()
        }
        self.children.is_empty()
    }
    fn visit(&self, f: &mut impl FnMut(&Registry)) {
        if let Some(page) = &self.page {
            f(page)
        }
        for child in self.children.iter().flatten() {
            child.visit(f)
        }
    }
}
impl Registry {
    fn external(&self, bytes: &[u8]) -> bool {
        k::ce_windows_external(self.rows.first().copied().unwrap_or(0), bytes.len() as u64).unwrap()
    }
    fn store(&mut self, slot: usize, external: bool, bytes: &[u8]) {
        if slot != 0 {
            if self.targets.len() < slot {
                self.targets.resize(slot, None)
            }
            self.targets[slot - 1] = external.then(|| bytes.to_owned());
        }
    }
    fn find(&self, bytes: &[u8], found: &mut [u64; 2]) {
        let flags = self.flags();
        let mut local = [0];
        if bytes.len() <= PAGE
            && k::ce_exact_app_find_window_by_target(
                &self.rows, &self.pool, &flags, bytes, &mut local,
            )
            .unwrap()
        {
            k::ce_windows_candidate(&self.rows, local[0], found, 0).unwrap();
        }
        for (i, t) in self.targets.iter().enumerate() {
            if let Some(target) = t {
                if target.len() == bytes.len()
                    && target
                        .chunks(PAGE)
                        .zip(bytes.chunks(PAGE))
                        .all(|(a, b)| k::ce_windows_same_chunk(a, b).unwrap())
                {
                    k::ce_windows_candidate(&self.rows, self.rows[1 + 3 * i], found, flags[i])
                        .unwrap();
                }
            }
        }
    }
}

// Borrow whole UTF-8 scalars and include a loan for the empty string.
fn parts(mut s: &str) -> impl Iterator<Item = &[u8]> {
    let mut done = false;
    std::iter::from_fn(move || {
        if done {
            return None;
        }
        let n = s.floor_char_boundary(65536);
        let (head, tail) = s.split_at(n);
        s = tail;
        done = s.is_empty();
        Some(head.as_bytes())
    })
}
