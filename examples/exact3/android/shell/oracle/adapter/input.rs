// The host pins Arc children. K maintains the occupancy bitmap, requests
// backing sizes, orders traversal and decides when to unlink each level.
#[derive(Clone, Debug, Default)]
struct Branch<T> {
    live: [u64; 4],
    pins: Vec<Option<Arc<T>>>,
}
type Page = Vec<u64>;
type Directory = Branch<Branch<Branch<Page>>>;

impl<T: Clone + Default> Branch<T> {
    fn child(&mut self, i: usize) -> &mut T {
        let size =
            ash::ash_pad_link(&mut self.live, self.pins.len() as u32, i as u32, true).unwrap();
        self.pins.resize_with(size as usize, || None);
        Arc::make_mut(self.pins[i].get_or_insert_with(Arc::default))
    }
    fn unlink(&mut self, i: usize) -> bool {
        let size =
            ash::ash_pad_link(&mut self.live, self.pins.len() as u32, i as u32, false).unwrap();
        self.pins[i] = None;
        self.pins.truncate(size as usize);
        size == 0
    }
    fn iter(&self) -> impl Iterator<Item = &T> {
        let mut start = 0;
        std::iter::from_fn(move || {
            let i = ash::ash_pad_next(&self.live, start).unwrap();
            if i == 256 {
                return None;
            }
            start = i + 1;
            self.pins[i as usize].as_deref()
        })
    }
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
        self.root
            .iter()
            .flat_map(|level| level.iter())
            .flat_map(|level| level.iter())
            .flat_map(|page| page[2..].chunks_exact(2).take(page[0].try_into().unwrap()))
            .map(|row| i32::try_from(row[0]).unwrap())
    }
    fn request(&mut self, op: u32, device: i32, index: u32, value: u32, spare: usize) -> bool {
        let mut path = [0; 3];
        if !ash::ash_pad_path(device, &mut path).unwrap() {
            return false;
        }
        let [a, b, c] = path.map(|i| i as usize);
        let exists = self
            .root
            .pins
            .get(a)
            .and_then(Option::as_ref)
            .and_then(|level| level.pins.get(b))
            .and_then(Option::as_ref)
            .and_then(|level| level.pins.get(c))
            .is_some_and(Option::is_some);
        if !exists {
            let mut empty = [0, self.slots];
            match ash::ash_pad(&mut empty, op, device, index, value, spare as u64).unwrap() {
                0 => return false,
                2 => {}
                _ => unreachable!(),
            }
        }
        let root = Arc::make_mut(&mut self.root);
        let middle = root.child(a);
        let leaves = middle.child(b);
        let page = leaves.child(c);
        if page.is_empty() {
            page.resize(ash::ash_pad_words(0).unwrap() as usize, 0);
        }
        page[1] = self.slots;
        loop {
            match ash::ash_pad(page, op, device, index, value, spare as u64).unwrap() {
                0 => return false,
                1 => break,
                2 => page.resize(ash::ash_pad_words(page[0] as u32).unwrap() as usize, 0),
                3 => {
                    // A wrapped spare + freed leaves zero credits.
                    let _ = std::hint::black_box(usize::MAX) + 1;
                    return false;
                }
                _ => unreachable!(),
            }
        }
        self.slots = page[1];
        if page[0] == 0 && leaves.unlink(c) && middle.unlink(b) {
            root.unlink(a);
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
