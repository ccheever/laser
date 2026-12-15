use crate::{
    catalogue, k,
    record::{self, ReadSeed, Rect, Refused, Sampling},
    result,
};
#[derive(Default)]
struct Shelved {
    cat: Rc<Vec<u8>>,
    info: [u32; 7],
    state: [u64; 27],
}
impl Shelved {
    fn view(&self) -> Option<Catalogue<'_>> {
        (!self.cat.is_empty()).then(|| Catalogue::view(&self.cat, self.info, 0))
    }
}
impl Shelf {
    pub fn ready(&self) -> bool {
        k::ga_ready(&self.0.borrow().state).unwrap()
    }
    pub fn arrays(&self) -> Option<(u32, [u32; 2])> {
        let mut dims = [0; 3];
        k::ga_arrays(&self.0.borrow().cat, &mut dims)
            .unwrap()
            .then_some((dims[0], [dims[1], dims[2]]))
    }
    pub fn entry(&self, picture: u64) -> Option<Entry> {
        self.0.borrow().view()?.find(picture)
    }
    pub fn entries(&self) -> Vec<Entry> {
        let s = self.0.borrow();
        s.view().map_or_else(Vec::new, |c| {
            (0..c.len()).filter_map(|i| c.entry(i)).collect()
        })
    }
    pub fn keep(&self, handle: u64, size: [u32; 2]) -> &'static str {
        let s = &mut *self.0.borrow_mut();
        let slot = k::ga_keep(
            &s.cat,
            &mut s.state,
            handle,
            size[0],
            size[1],
            cfg!(debug_assertions),
        )
        .unwrap();
        match slot {
            832 | 838 => {
                let mut text = [0; 256];
                let n = k::ga_keep_error(&s.cat, &s.state, handle, slot, &mut text).unwrap();
                let message = std::str::from_utf8(&text[..n as usize]).unwrap();
                if slot == 838 {
                    static ERROR: std::sync::OnceLock<String> = std::sync::OnceLock::new();
                    std::panic::panic_any(ERROR.get_or_init(|| message.to_owned()).as_str());
                }
                panic!("{message}")
            }
            i => KEPT[i as usize],
        }
    }
    fn list(&self, id: u64, all: bool) -> Vec<Owned> {
        let s = self.0.borrow();
        let mut indices = [0; 8];
        let n = k::ga_owners(&s.state, id, all, false, &mut indices).unwrap();
        indices[..n as usize]
            .iter()
            .map(|&i| {
                let mut triple = [0; 3];
                assert!(k::ga_owned(&s.state, i, &mut triple).unwrap());
                Owned {
                    handle: triple[0],
                    name: KEPT[i as usize],
                    size: [triple[1] as _, triple[2] as _],
                }
            })
            .collect()
    }
    pub fn kept(&self) -> Vec<Owned> {
        self.list(0, true)
    }
    pub fn owners(&self, handle: u64) -> Vec<Owned> {
        self.list(handle, false)
    }
    pub fn seeded(&self, seed: ReadSeed) -> bool {
        k::ga_seeded(&self.0.borrow().state, seed as u32).unwrap()
    }
    #[cfg(debug_assertions)]
    pub fn seed(&self, seed: ReadSeed) {
        k::ga_set_seed(&mut self.0.borrow_mut().state, seed as u32).unwrap();
    }
    fn locate(&self, picture: u64, frame: u32, array: bool) -> Option<Found> {
        let s = self.0.borrow();
        let mut words = [0; 17];
        let mut rect = [0; 8];
        let code = k::ga_find(&s.cat, &s.state, picture, frame, array, &mut words, &mut rect).unwrap();
        match code {
            3 => panic!("attempt to multiply with overflow"),
            4 => panic!("attempt to add with overflow"),
            _ => (),
        }
        (code == 1).then(|| {
            let e = catalogue::value(words);
            Found {
                place: e.place,
                sampling: e.sampling,
                layer: e.layer,
                rect: record::rect_value(rect),
            }
        })
    }
    pub fn find(&self, picture: u64, frame: u32) -> Option<Found> {
        self.locate(picture, frame, false)
    }
    pub fn placed(&self, picture: u64, frame: u32) -> Option<Placed> {
        let f = self.locate(picture, frame, true)?;
        let r = f.rect;
        Some((f.sampling, f.layer, [r.x, r.y, r.w, r.h]))
    }
}
pub struct Arrival {
    shelf: Shelf,
    cat: Rc<Vec<u8>>,
    info: [u32; 7],
    s: [u64; 16],
    order: Vec<u32>,
    slots: Vec<u32>,
    transfers: Vec<u32>,
    buffers: Vec<Option<Vec<u8>>>,
    staging: Vec<u8>,
    above: Vec<u8>,
    pub rows: u64,
    pub visits: u64,
}
impl Arrival {
    pub fn begin(shelf: &Shelf, catalogue: Vec<u8>, bound: u32) -> Result<Self, Refused> {
        Self::open(shelf, catalogue, START, bound, false)
    }
    pub fn models(
        shelf: &Shelf,
        catalogue: Vec<u8>,
        group: u64,
        bound: u32,
    ) -> Result<Self, Refused> {
        Self::open(shelf, catalogue, group, bound, true)
    }
    fn open(
        shelf: &Shelf,
        catalogue: Vec<u8>,
        group: u64,
        bound: u32,
        models: bool,
    ) -> Result<Self, Refused> {
        crate::count(catalogue.len())?;
        let mut s = [0; 16];
        let mut sizes = [0; 4];
        let (mut order, mut slots) = (vec![], vec![]);
        let sh = &mut *shelf.0.borrow_mut();
        loop {
            let code = k::ga_begin(
                &catalogue,
                models,
                group,
                bound,
                &mut sh.state,
                &mut s,
                &mut order,
                &mut slots,
            )
            .unwrap();
            k::ga_storage(&s, &mut sizes).unwrap();
            if code != 1 {
                result(code)?;
                break;
            }
            order.resize(sizes[0] as usize, 0);
            slots.resize(sizes[1] as usize, 0);
        }
        sh.info = Catalogue::read(&catalogue)?.info;
        sh.cat = Rc::new(catalogue);
        Ok(Self {
            shelf: shelf.clone(),
            cat: sh.cat.clone(),
            info: sh.info,
            s,
            order,
            slots,
            transfers: vec![0; sizes[0] as usize],
            buffers: vec![None; sizes[0] as usize],
            staging: vec![0; sizes[2] as usize],
            above: vec![0; sizes[3] as usize],
            rows: 0,
            visits: 0,
        })
    }
    pub fn take_record(&mut self) -> Option<(Entry, Vec<u8>)> {
        let i = k::ga_take(&mut self.s, &self.order, &mut self.slots).unwrap() as usize;
        Some((
            Catalogue::view(&self.cat, self.info, 0).entry(i)?,
            self.buffers[i].take()?,
        ))
    }
    pub fn is_complete(&self) -> bool {
        k::ga_complete(&self.s).unwrap()
    }
    #[cfg(debug_assertions)]
    pub fn seed(&mut self, seed: ReadSeed) {
        let staging = if seed == ReadSeed::WrittenWhole { 1 } else { 2 };
        self.change(self.s[4] as _, seed as u32 + 1, staging)
    }
    pub fn bound(&mut self, bytes: u32) {
        self.change(bytes, self.s[8] as _, 0)
    }
    fn change(&mut self, bound: u32, seed: u32, staging: u32) {
        self.staging
            .resize(k::ga_bound(&mut self.s, bound, seed, staging).unwrap() as _, 0)
    }
    fn waiting(&self) -> impl Iterator<Item = [u64; 2]> + '_ {
        let mut cursor = 0;
        std::iter::from_fn(move || {
            let mut pair = [0; 2];
            cursor = k::ga_waiting(
                &self.cat,
                &self.s,
                &self.order,
                &self.slots,
                cursor,
                &mut pair,
            )
            .unwrap();
            (cursor != 0).then_some(pair)
        })
        .fuse()
    }
    pub fn wanted(&self) -> impl Iterator<Item = u64> + '_ {
        self.waiting().map(|p| p[1])
    }
    pub fn missing(&self) -> Option<u64> {
        self.waiting().next().map(|p| p[0])
    }
    pub fn record(&mut self, digest: u64, bytes: Vec<u8>) -> Result<(), Missed> {
        self.admit(digest, bytes, false)
    }
    pub fn animated_record(&mut self, digest: u64, bytes: Vec<u8>) -> Result<(), Missed> {
        self.admit(digest, bytes, true)
    }
    fn admit(&mut self, digest: u64, bytes: Vec<u8>, animated: bool) -> Result<(), Missed> {
        let code = k::ga_admit(
            &self.cat,
            &bytes,
            digest,
            animated,
            &mut self.s,
            &mut self.order,
            &mut self.slots,
            &mut self.transfers,
        )
        .unwrap();
        self.visits = self.s[7];
        result(code).map_err(|e| (e, self.s[15]))?;
        let mut input = Some(bytes);
        for i in 0.. {
            let mut ticket = [0];
            let op = k::ga_transfer(&self.s, &self.transfers, animated, i, &mut ticket).unwrap();
            let value = match op {
                0 => break,
                1 => input.clone(),
                2 => input.take(),
                _ => unreachable!(),
            };
            self.buffers[ticket[0] as usize] = value;
        }
        Ok(())
    }
    pub fn step(&mut self, write: Write<'_>) -> Result<bool, Missed> {
        let mut req = [0; 18];
        let mut begin = true;
        loop {
            let status = k::ga_request(
                &mut self.s,
                &mut self.shelf.0.borrow_mut().state,
                &self.order,
                &self.slots,
                begin,
                &mut req,
            )
            .unwrap();
            match status {
                0 => return Ok(false),
                1 => return Ok(true),
                2 => (),
                code => return Err((result(code).unwrap_err(), self.s[15])),
            }
            begin = false;
            let index = req[0] as usize;
            let code = k::ga_step(
                &self.cat,
                self.buffers[index].as_deref().unwrap(),
                &self.above,
                &self.slots,
                &mut self.s,
                &self.shelf.0.borrow().state,
                &mut self.staging,
                &mut req,
            )
            .unwrap();
            self.rows = self.s[6];
            self.visits = self.s[7];
            match code {
                0 => return Ok(false),
                2 => (),
                c => return Err((result(c).unwrap_err(), self.s[15])),
            }
            for i in 0.. {
                let mut ticket = [0; 2];
                let target = match k::ga_target(&req, i, &mut ticket).unwrap() {
                    0 => break,
                    1 => Target::Array(record::sampling(ticket[1]), ticket[0]),
                    2 => Target::Own(KEPT[ticket[0] as usize]),
                    _ => unreachable!(),
                };
                write(
                    target,
                    req[2..6].try_into().unwrap(),
                    &self.staging[..req[1] as usize],
                );
            }
            if k::ga_ack(
                &mut self.s,
                &mut self.slots,
                &req,
                &self.staging,
                &mut self.above,
            )
            .unwrap()
            {
                self.buffers[index] = None;
            }
        }
    }
}
impl Drop for Arrival {
    fn drop(&mut self) {
        let n = k::ga_cancel(&mut self.s, &mut self.slots, &mut self.transfers).unwrap();
        for &i in &self.transfers[..n as usize] {
            self.buffers[i as usize] = None
        }
    }
}
