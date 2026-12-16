// K selects three radix indices. Only the addressed path is made writable.
// Each leaf holds at most 256 sorted device/mask pairs.
type Branch<T> = Vec<Option<Arc<T>>>;
type Page = Vec<u64>;
type Directory = Branch<Branch<Branch<Page>>>;

fn child<T: Clone + Default>(branch: &mut Branch<T>, index: usize) -> &mut T {
    if index >= branch.len() {
        branch.resize_with(index + 1, || None);
    }
    Arc::make_mut(branch[index].get_or_insert_with(Arc::default))
}

#[derive(Clone, Debug, Default)]
pub struct PadReservations {
    root: Arc<Directory>,
    slots: u64,
}
impl PadReservations {
    pub fn count(&self) -> usize {
        usize::try_from(self.slots).unwrap()
    }
    pub fn devices(&self) -> impl Iterator<Item = i32> + '_ {
        self.root.iter().flatten()
            .flat_map(|level| level.iter().flatten())
            .flat_map(|level| level.iter().flatten())
            .flat_map(|page| page[2..].chunks_exact(2).take(page[0].try_into().unwrap()))
            .map(|row| i32::try_from(row[0]).unwrap())
    }
    fn request(&mut self, op: u32, device: i32, index: u32, value: u32, spare: usize) -> bool {
        let mut path = [0; 3];
        if !ash::ash_pad_path(device, &mut path).unwrap() {
            return false;
        }
        let [a, b, c] = path.map(|i| i as usize);
        let exists = self.root.get(a).and_then(Option::as_ref)
            .and_then(|level| level.get(b)).and_then(Option::as_ref)
            .and_then(|level| level.get(c)).is_some_and(Option::is_some);
        if !exists {
            let mut empty = [0, self.slots];
            match ash::ash_pad(&mut empty, op, device, index, value, spare as u64).unwrap() {
                0 => return false,
                2 => {}
                _ => unreachable!(),
            }
        }
        let root = Arc::make_mut(&mut self.root);
        let middle = child(root, a);
        let leaves = child(middle, b);
        let page = child(leaves, c);
        if page.is_empty() {
            page.resize(4, 0);
        }
        page[1] = self.slots;
        loop {
            match ash::ash_pad(page, op, device, index, value, spare as u64).unwrap() {
                0 => return false,
                1 => break,
                2 => page.resize(page.len() + 2, 0),
                3 => {
                    // A wrapped spare + freed leaves zero credits.
                    let _ = std::hint::black_box(usize::MAX) + 1;
                    return false;
                }
                _ => unreachable!(),
            }
        }
        self.slots = page[1];
        if page[0] == 0 {
            leaves[c] = None;
            if leaves.iter().all(Option::is_none) {
                middle[b] = None;
                if middle.iter().all(Option::is_none) {
                    root[a] = None;
                }
            }
        }
        true
    }
    pub fn admit(&mut self, input: Input, spare: usize) -> bool {
        match input {
            Input::PadButton(s) => self.request(0, s.device, s.button.into(), s.down.into(), spare),
            Input::PadAxis(s) => self.request(1, s.device, s.axis.into(), s.value.to_bits(), spare),
            _ => false,
        }
    }
    pub fn remove(&mut self, device: i32) -> bool {
        self.request(2, device, 0, 0, 0)
    }
}
