#![allow(unexpected_cfgs)]
mod k {
    include!(env!("TILES_ABI"));
}
mod kept;
mod picture;
mod query;
use exact_game_core::{components, data, Data, PagedMap, PagedResource};
pub use kept::*;
pub use picture::*;
pub use query::*;
use std::rc::Rc;
pub const SOLID: u8 = 1;
pub const ONE_WAY: u8 = 2;
pub const FLIP_X: u8 = 4;
pub const FLIP_Y: u8 = 8;
pub const CHUNK: i32 = 8;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]
pub struct Cell {
    pub tile: u16,
    pub flags: u8,
}
impl Cell {
    pub const EMPTY: Self = Self { tile: 0, flags: 0 };
    fn pack(self) -> i32 {
        self.tile as i32 | (self.flags as i32) << 16
    }
    fn unpack(v: i32) -> Self {
        Self {
            tile: v as u16,
            flags: (v >> 16) as u8,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub min: [i32; 2],
    pub max: [i32; 2],
}
impl Rect {
    fn columns(self) -> u32 {
        let n = k::gt_rect(self.min[0], self.min[1], self.max[0], self.max[1]).unwrap();
        assert_ne!(n, u32::MAX, "E0401");
        n
    }
    fn cursor(self) -> [i32; 8] {
        let [x, y] = self.min;
        [x, y, self.max[0], self.max[1], x, y, 0, 0]
    }
    pub fn cells(self) -> impl Iterator<Item = [i32; 2]> {
        self.columns();
        let mut state = self.cursor();
        std::iter::from_fn(move || {
            k::gt_next(&mut state)
                .unwrap()
                .then_some([state[6], state[7]])
        })
    }
}

type Map = PagedMap<[i32; 2], [Cell; 64]>;
// Keep the engine's map for the public borrowed map and save format.
// K reads and edits only the sorted word buffer.
#[derive(Clone, Default)]
struct Store {
    wire: Map,
    rows: Rc<Vec<i32>>,
    seed: bool,
}
impl data::SavedField for Store {
    const INLINE: bool = false;
}
impl Data for Store {
    fn encode(&self, w: &mut data::Writer) {
        self.wire.encode(w)
    }
    fn decode(r: &mut data::Reader) -> Result<Self, data::DecodeError> {
        let wire = Map::decode(r)?;
        let mut rows = Vec::new();
        for (key, cells) in wire.iter() {
            rows.extend_from_slice(key);
            rows.extend(cells.iter().map(|c| c.pack()));
        }
        Ok(Self {
            wire,
            rows: Rc::new(rows),
            seed: false,
        })
    }
    fn shape() -> data::Shape {
        Map::shape()
    }
    fn skip(r: &mut data::Reader) -> Result<(), data::DecodeError> {
        Map::skip(r)
    }
    fn about() -> data::About {
        Map::about()
    }
}
impl PartialEq for Store {
    fn eq(&self, b: &Self) -> bool {
        k::gt_equal(
            &self.rows,
            &b.rows,
            self.seed,
            Rc::ptr_eq(&self.rows, &b.rows),
        )
        .unwrap()
    }
}
#[derive(Clone, Default, PartialEq, Data)]
pub struct Layer {
    chunks: Store,
}
components! { resources:[Layer], looks:[TileLayer], }
impl PagedResource for Layer {
    fn paged_difference(&self, other: &Self) -> Option<exact_game_core::PagedDifference> {
        self.chunk_map()
            .first_difference(other.chunk_map(), vec![0])
    }
    fn paged_hash(&self, cached: bool) -> u64 {
        self.digest(cached)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextError {
    Legend,
    Ragged,
    Unknown,
    Extent,
}
fn error(n: i64) -> TextError {
    match n {
        -1 => TextError::Legend,
        -2 => TextError::Ragged,
        -3 => TextError::Unknown,
        -4 => TextError::Extent,
        -401 => panic!("E0401"),
        _ => panic!("tile storage {n}"),
    }
}
fn book(legend: &[(char, Cell)]) -> Vec<u32> {
    legend
        .iter()
        .flat_map(|(c, v)| [*c as u32, v.pack() as u32])
        .collect()
}
impl Layer {
    fn rows(&self) -> &[i32] {
        &self.chunks.rows
    }
    pub fn chunk_map(&self) -> &Map {
        &self.chunks.wire
    }
    pub fn digest(&self, cached: bool) -> u64 {
        self.chunk_map().digest(cached)
    }
    pub fn chunks(&self) -> usize {
        k::gt_count(self.rows()).unwrap() as usize
    }
    #[cfg(debug_assertions)]
    pub fn seed_identity_equality(&mut self) {
        self.chunks.seed = true
    }
    pub fn changes(&self, b: &Self, mut visit: impl FnMut([i32; 2])) {
        // The engine charges page and row probes during this visit.
        self.chunk_map().changes(b.chunk_map(), |[x, y]| {
            if k::gt_changed(self.rows(), b.rows(), x, y).unwrap() {
                visit([x, y])
            }
        });
    }
    pub fn get(&self, [x, y]: [i32; 2]) -> Cell {
        Cell::unpack(k::gt_get(self.rows(), x, y).unwrap())
    }
    pub fn solid_at(&self, p: [i32; 2]) -> bool {
        k::gt_solid(self.get(p).pack()).unwrap()
    }
    pub fn platform_at(&self, p: [i32; 2]) -> bool {
        k::gt_platform(self.get(p).pack()).unwrap()
    }
    pub fn set(&mut self, [x, y]: [i32; 2], value: Cell) {
        let used = self.rows().len();
        let pos = k::gt_find(
            self.rows(),
            k::gt_chunk(x).unwrap(),
            k::gt_chunk(y).unwrap(),
        )
        .unwrap();
        let rows = Rc::make_mut(&mut self.chunks.rows);
        loop {
            match k::gt_set(rows, used.try_into().unwrap(), pos, x, y, value.pack()).unwrap() {
                0 => return,
                1 => rows.resize(used + 66, 0),
                2 | 3 => {
                    let row = &rows[pos as usize..];
                    self.chunks.wire.insert(
                        [row[0], row[1]],
                        std::array::from_fn(|i| Cell::unpack(row[2 + i])),
                    );
                    return;
                }
                402 => panic!("E0402"),
                code => panic!("invalid K edit {code}"),
            }
        }
    }
    pub fn fill(&mut self, r: Rect, c: Cell) {
        for at in r.cells() {
            self.set(at, c)
        }
    }
    fn read(&self, r: Rect, repeat: bool) -> impl Iterator<Item = ([i32; 2], Cell, u64)> + '_ {
        let mut state = r.cursor();
        let mut band = Vec::new();
        r.columns();
        std::iter::from_fn(move || {
            if !k::gt_next(&mut state).unwrap() {
                return None;
            }
            let at = [state[6], state[7]];
            let i = (k::gt_chunk(at[0]).unwrap() - k::gt_chunk(r.min[0]).unwrap()) as usize;
            if i == band.len() {
                band.push(0)
            }
            let word = k::gt_rectangle(self.rows(), &state, repeat, &mut band).unwrap();
            Some((at, Cell::unpack(word as i32), word >> 32))
        })
    }
    pub fn rectangle(&self, r: Rect) -> impl Iterator<Item = ([i32; 2], Cell)> + '_ {
        self.read(r, false).map(|(p, c, _)| (p, c))
    }
    #[cfg(debug_assertions)]
    pub fn rectangle_work(&self, r: Rect, repeat: bool) -> (Vec<([i32; 2], Cell)>, u64) {
        let mut n = 0;
        let cells = self
            .read(r, repeat)
            .map(|(p, c, w)| {
                n += w;
                (p, c)
            })
            .collect();
        (cells, n)
    }
    pub fn from_text(
        [x, y]: [i32; 2],
        text: &str,
        legend: &[(char, Cell)],
    ) -> Result<Self, TextError> {
        let mut writes = vec![0; text.len() * 3];
        let n = k::gt_parse(x, y, text.as_bytes(), &book(legend), &mut writes).unwrap();
        if n < 0 {
            return Err(error(n));
        }
        let mut result = Self::default();
        for w in writes[..n as usize].chunks_exact(3) {
            result.set([w[0], w[1]], Cell::unpack(w[2]))
        }
        Ok(result)
    }
    pub fn to_text(&self, r: Rect, legend: &[(char, Cell)]) -> Result<String, TextError> {
        let mut dst = vec![0; 128];
        loop {
            let n = k::gt_spell(
                self.rows(),
                r.min[0],
                r.min[1],
                r.max[0],
                r.max[1],
                &book(legend),
                &mut dst,
            )
            .unwrap();
            if n == -6 {
                dst.resize(dst.len() * 2, 0);
                continue;
            }
            if n < 0 {
                return Err(error(n));
            }
            dst.truncate(n as usize);
            return Ok(String::from_utf8(dst).unwrap());
        }
    }
}
