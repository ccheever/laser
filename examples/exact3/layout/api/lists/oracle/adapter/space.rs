use crate::{list_wire::*, types::*};
use core::hash::{Hash, Hasher};
use exact_layout_unit::*;
use lists_k::*;

// VALUES

fn row(v: &ConstraintSpace) -> Vec<u64> {
    encode(v, &SubtreeDeps::default(), SubtreeHints::UNPROVEN)
}

impl ConstraintSpace {
    pub fn normalize(&self, d: &SubtreeDeps) -> Self {
        self.normalize_for(d, SubtreeHints::UNPROVEN)
    }
    pub fn normalize_for(&self, d: &SubtreeDeps, h: SubtreeHints) -> Self {
        let mut dst = [0; 37];
        assert_eq!(
            la_lists_normalize(&encode(self, d, h), &mut dst).unwrap(),
            37
        );
        unpack(&dst)
    }
}
impl PartialEq for ConstraintSpace {
    fn eq(&self, other: &Self) -> bool {
        la_lists_space_eq(&row(self), &row(other)).unwrap()
    }
}
impl Hash for ConstraintSpace {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let mut words = [0; 40];
        let n = la_lists_hash_stream(&row(self), &mut words).unwrap();
        for i in 0..n as usize {
            match words[i + 20] {
                0 => state.write_u64(words[i]),
                1 => state.write_i32(words[i] as i32),
                2 => state.write_isize(words[i] as isize),
                3 => state.write_u32(words[i] as u32),
                _ => unreachable!(),
            }
        }
    }
}
pub(crate) fn fast_hash(v: &ConstraintSpace) -> u64 {
    la_lists_hash(&row(v)).unwrap()
}

// Rust references need a stable typed projection for the lifetime of &self.
// K alone selects the ID, slot, payload length and final-release transition.
#[derive(Default)]
pub(crate) struct Interner<T> {
    words: Vec<u64>,
    views: alloc::collections::BTreeMap<u32, core::cell::OnceCell<T>>,
}
trait Value: Sized {
    const DOMAIN: u32;
    fn encode(&self) -> Vec<u64>;
    fn read(data: &[u64]) -> Self;
}
impl Value for ConstraintSpace {
    const DOMAIN: u32 = 0;
    fn encode(&self) -> Vec<u64> {
        row(self)
    }
    fn read(data: &[u64]) -> Self {
        unpack(data)
    }
}
impl Value for Vec<u8> {
    const DOMAIN: u32 = 2;
    fn encode(&self) -> Vec<u64> {
        self.iter().copied().map(u64::from).collect()
    }
    fn read(data: &[u64]) -> Self {
        data.iter().map(|&x| x as u8).collect()
    }
}
impl Value for ExclusionSpace {
    const DOMAIN: u32 = 1;
    fn encode(&self) -> Vec<u64> {
        self.rects
            .iter()
            .flat_map(|x| {
                let r = x.rect;
                [
                    r.x.raw(),
                    r.y.raw(),
                    r.width.raw(),
                    r.height.raw(),
                    x.side as i32,
                ]
                .map(|v| v as u32 as u64)
            })
            .collect()
    }
    fn read(data: &[u64]) -> Self {
        use crate::style::FloatSide::*;
        Self {
            rects: data
                .chunks_exact(5)
                .map(|r| {
                    let u = |i: usize| LayoutUnit::from_raw(r[i] as i32);
                    ExclusionRect {
                        rect: LayoutRect {
                            x: u(0),
                            y: u(1),
                            width: u(2),
                            height: u(3),
                        },
                        side: [None, Left, Right, InlineStart, InlineEnd][r[4] as usize],
                    }
                })
                .collect(),
        }
    }
}
#[allow(private_bounds)]
impl<T: Value> Interner<T> {
    fn offer(&mut self, v: &T, hash: u64) -> Option<u32> {
        self.offer_row(T::DOMAIN, v.encode(), hash)
    }
    fn offer_row(&mut self, domain: u32, row: Vec<u64>, hash: u64) -> Option<u32> {
        let id = loop {
            let id = la_lists_offer(&mut self.words, domain, &row, hash).unwrap();
            match id >> 32 {
                0 => break u32::try_from(id).unwrap(),
                1 => (),
                2 => panic!("interner exhausted"),
                3 => panic!("interner reference count overflow"),
                5 => return None,
                _ => panic!("invalid interned value"),
            }
            let cap = lists_k::abi_trace::grow(self.words.len(), (self.words.len().max(256) * 2).min(u32::MAX as usize));
            assert!(cap > self.words.len() && cap <= u32::MAX as usize, "interner exhausted");
            self.words.resize(cap, 0);
        };
        self.views.entry(id).or_default();
        Some(id)
    }
    pub fn intern(&mut self, v: T) -> u32 {
        self.offer(&v, 0).unwrap()
    }
    pub fn get(&self, id: u32) -> Option<&T> {
        let p = la_lists_get(&self.words, T::DOMAIN, id).unwrap() as usize;
        if p == 0 {
            return None;
        }
        Some(
            self.views[&id]
                .get_or_init(|| T::read(&self.words[p..p + self.words[p - 1] as usize])),
        )
    }
    pub fn retain(&mut self, id: u32) -> &T {
        assert!(
            la_lists_hold(&mut self.words, T::DOMAIN, id).unwrap(),
            "{}",
            if T::DOMAIN == 0 {
                "unknown space"
            } else {
                "unknown interned value"
            }
        );
        self.get(id).unwrap()
    }
    fn drop_one(&mut self, id: u32, edges: &mut [u64; 4]) -> bool {
        match la_lists_release(&mut self.words, T::DOMAIN, id, edges).unwrap() {
            1 => false,
            2 => {
                self.views.remove(&id);
                true
            }
            _ if T::DOMAIN == 0 => panic!("unknown space"),
            _ => panic!("unknown interned value"),
        }
    }
    pub fn release(&mut self, id: u32) -> bool {
        self.drop_one(id, &mut [0; 4])
    }
}
#[derive(Default)]
pub struct SpaceInterner(Interner<ConstraintSpace>);
impl SpaceInterner {
    pub fn lookup_hashed(&self, v: &ConstraintSpace, h: u64) -> Option<SpaceId> {
        let id = la_lists_lookup(&self.0.words, &row(v), h).unwrap();
        (id != u32::MAX).then_some(SpaceId(id))
    }
    pub fn intern(&mut self, v: &ConstraintSpace, d: &SubtreeDeps) -> SpaceId {
        SpaceId(
            self.0
                .offer_row(3, encode(v, d, SubtreeHints::UNPROVEN), 0)
                .unwrap(),
        )
    }
    pub fn intern_for(&mut self, v: &ConstraintSpace, d: &SubtreeDeps, h: SubtreeHints) -> SpaceId {
        SpaceId(self.0.offer_row(4, encode(v, d, h), 0).unwrap())
    }
    pub fn intern_hashed(&mut self, v: ConstraintSpace, h: u64) -> SpaceId {
        SpaceId(self.0.offer(&v, h).unwrap())
    }
    pub fn get(&self, id: SpaceId) -> Option<&ConstraintSpace> {
        self.0.get(id.0)
    }
    pub fn retain(&mut self, id: SpaceId) -> &ConstraintSpace {
        self.0.retain(id.0)
    }
    pub fn release(&mut self, id: SpaceId) -> bool {
        self.0.release(id.0)
    }
    pub fn release_edges(
        &mut self,
        id: SpaceId,
    ) -> (Option<ExclusionSpaceId>, Option<BreakTokenId>) {
        let mut e = [0; 4];
        self.0.drop_one(id.0, &mut e);
        (
            (e[0] != 0).then_some(ExclusionSpaceId(e[1] as u32)),
            (e[2] != 0).then_some(BreakTokenId(e[3] as u32)),
        )
    }
}
#[derive(Default)]
pub struct ExclusionSpaceInterner(Interner<ExclusionSpace>);
impl ExclusionSpaceInterner {
    pub fn intern(&mut self, v: ExclusionSpace) -> Option<ExclusionSpaceId> {
        self.0.offer(&v, 0).map(ExclusionSpaceId)
    }
    pub fn get(&self, id: ExclusionSpaceId) -> Option<&ExclusionSpace> {
        self.0.get(id.0)
    }
    pub fn retain(&mut self, id: ExclusionSpaceId) {
        self.0.retain(id.0);
    }
    pub fn release(&mut self, id: ExclusionSpaceId) -> bool {
        self.0.release(id.0)
    }
}
