#[derive(Clone, Copy, Debug)]
pub struct Catalogue<'a> {
    pub layer: u32,
    pub pools: [u32; 2],
    pub(crate) bytes: &'a [u8],
    pub(crate) info: [u32; 7],
    seed: u32,
}
use crate::{k, record, result};
fn fields(e: &Entry) -> [u64; 17] {
    let (form, a, b) = match e.cells {
        Cells::Grid([a, b]) => (0, a, b),
        Cells::Rects { first, count } => (1, first, count),
        Cells::Sound { rate } => (0, rate, 0),
    };
    [
        e.handle,
        e.digest,
        e.group,
        e.bytes.into(),
        e.kind as _,
        e.place as _,
        e.sampling as _,
        form,
        e.border.into(),
        e.keepers.into(),
        e.layer.into(),
        e.origin[0].into(),
        e.origin[1].into(),
        e.size[0].into(),
        e.size[1].into(),
        a.into(),
        b.into(),
    ]
}
pub(crate) fn value(e: [u64; 17]) -> Entry {
    let a = e[15] as u32;
    let b = e[16] as u32;
    let kind = match e[4] {
        1 => Kind::Picture,
        2 => Kind::Sound,
        5 => Kind::Model,
        6 => Kind::ModelPicture,
        _ => unreachable!(),
    };
    Entry {
        handle: e[0],
        digest: e[1],
        group: e[2],
        bytes: e[3] as _,
        kind,
        place: [Place::Nearest, Place::Linear, Place::Own, Place::Unplaced][e[5] as usize],
        sampling: record::sampling(e[6] as _),
        border: e[8] as _,
        keepers: e[9] as _,
        layer: e[10] as _,
        origin: [e[11] as _, e[12] as _],
        size: [e[13] as _, e[14] as _],
        cells: match (kind, e[7]) {
            (Kind::Sound, _) => Cells::Sound { rate: a },
            (_, 0) => Cells::Grid([a, b]),
            _ => Cells::Rects { first: a, count: b },
        },
    }
}
impl<'a> Catalogue<'a> {
    pub(crate) fn view(bytes: &'a [u8], info: [u32; 7], seed: u32) -> Self {
        Self {
            bytes,
            info,
            seed,
            layer: info[2],
            pools: [info[3], info[4]],
        }
    }
    fn open(bytes: &'a [u8], seed: u32) -> Result<Self, Refused> {
        crate::count(bytes.len())?;
        let mut info = [0; 7];
        result(k::ga_catalogue(bytes, seed, false, &mut info).unwrap())?;
        Ok(Self::view(bytes, info, seed))
    }
    pub fn read(bytes: &'a [u8]) -> Result<Self, Refused> {
        Self::open(bytes, 0)
    }
    #[cfg(debug_assertions)]
    pub fn read_seeded(bytes: &'a [u8], seed: ReadSeed) -> Result<Self, Refused> {
        Self::open(bytes, seed as u32 + 1)
    }
    pub fn len(&self) -> usize {
        k::ga_entry_count(self.bytes).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        k::ga_catalogue_empty(self.bytes).unwrap()
    }
    pub fn entry(&self, i: usize) -> Option<Entry> {
        let mut e = [0; 17];
        k::ga_entry(self.bytes, i.try_into().ok()?, &mut e)
            .unwrap()
            .then(|| value(e))
    }
    pub fn find(&self, id: u64) -> Option<Entry> {
        self.find_counted(id, &mut 0)
    }
    pub fn find_counted(&self, id: u64, cost: &mut u64) -> Option<Entry> {
        self.entry(
            k::ga_search(self.bytes, id, self.seed, std::slice::from_mut(cost)).unwrap() as usize,
        )
    }
    fn lookup(&self, e: &Entry, mode: u32, key: u64) -> Option<Rect> {
        let mut r = [0; 8];
        match k::ga_rect(
            self.bytes,
            self.info[5],
            self.info[1],
            &fields(e),
            mode,
            key,
            self.seed,
            &mut r,
        )
        .unwrap()
        {
            0 => None,
            1 => Some(record::rect_value(r)),
            // RectsUnchecked: Rust slices past its rectangle table.
            _ => {
                let at = (fields(e)[15] + key) * 32;
                panic!("range end index {} out of range for slice of length {}", at + 32, self.info[1] as u64 * 32)
            }
        }
    }
    pub fn rect(&self, e: &Entry, i: u32) -> Option<Rect> {
        self.lookup(e, 0, i.into())
    }
    pub fn named(&self, e: &Entry, name: u64) -> Option<Rect> {
        self.lookup(e, 1, name)
    }
    pub fn frame(&self, e: &Entry, frame: u32) -> Option<Rect> {
        self.lookup(e, 2, frame.into())
    }
    pub fn select_encoding(bytes: &[u8], supported: EncodingSet) -> Result<Vec<u8>, Refused> {
        crate::count(bytes.len())?;
        let mut dst = vec![0; bytes.len()];
        let mut n = [0];
        result(
            k::ga_variants(
                bytes,
                supported.bits().into(),
                false,
                &mut dst,
                &mut [],
                &mut n,
            )
            .unwrap(),
        )?;
        dst.truncate(n[0] as _);
        Ok(dst)
    }
}
pub fn digests(bytes: &[u8]) -> Result<Vec<u64>, Refused> {
    crate::count(bytes.len())?;
    let mut n = [0];
    let mut keys = Vec::new();
    loop {
        let code = k::ga_variants(bytes, 0, true, &mut [], &mut keys, &mut n).unwrap();
        keys.resize(n[0] as _, 0);
        if code != 838 {
            result(code)?;
            return Ok(keys);
        }
    }
}
pub fn write(layer: u32, pools: [u32; 2], entries: &[Entry], rects: &[Rect]) -> Vec<u8> {
    write_with_variants(layer, pools, entries, rects, &[])
}
pub fn write_with_variants(
    layer: u32,
    pools: [u32; 2],
    entries: &[Entry],
    rects: &[Rect],
    variants: &[Variant],
) -> Vec<u8> {
    let base = crate::capacity(entries.len(), 64, 28).expect("catalogue size");
    let end = crate::capacity(rects.len(), 32, base).expect("rectangle size");
    if !variants.is_empty() {
        let start = crate::capacity(1, 12, end).expect("variant header");
        crate::capacity(variants.len(), 24, start).expect("variant size");
    }
    let e = entries.iter().flat_map(fields).collect::<Vec<_>>();
    let r = rects
        .iter()
        .flat_map(record::rect_words)
        .collect::<Vec<_>>();
    let v = variants
        .iter()
        .flat_map(|v| [v.handle, v.digest, v.bytes.into(), v.encoding as _])
        .collect::<Vec<_>>();
    let write =
        |dst: &mut [u8]| k::ga_write_catalogue(layer, pools[0], pools[1], &e, &r, &v, dst).unwrap();
    let mut dst = vec![0; write(&mut []) as usize];
    write(&mut dst);
    if let Err(why) = Catalogue::read(&dst[..end as usize]) {
        panic!("a catalogue the reader refuses: {}", why.code());
    }
    if !variants.is_empty() {
        if let Err(why) = Catalogue::select_encoding(&dst, EncodingSet::ALL) {
            panic!(
                "a multi-variant catalogue the reader refuses: {}",
                why.code()
            );
        }
    }
    dst
}
