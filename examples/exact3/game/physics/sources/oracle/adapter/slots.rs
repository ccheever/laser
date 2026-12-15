use super::*;
use exact_game_core::{Data, PagedMap};
use exact_game_physics_core::ManifoldKey;
use rigid::{Part, PartFeature, PartGeometry, Patch};

#[derive(Clone, Copy, PartialEq, Data)]
#[data(name = "exact.physics.obstacle_slot")]
struct Slot {
    index: u32,
    users: u64,
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Data)]
#[data(name = "exact.physics.obstacle_feature")]
struct FarFeature {
    block: [i64; 2],
    ordinal: u32,
}
#[derive(Clone, Copy, PartialEq, Data)]
#[data(name = "exact.physics.obstacle_contact_names")]
struct Contact {
    patch: Patch,
    far: [Option<FarFeature>; 4],
}
#[derive(Clone, Default, PartialEq, Data)]
#[data(name = "exact.physics.obstacle_slots")]
pub struct Slots {
    assigned: PagedMap<Patch, Slot>,
    far: PagedMap<FarFeature, Slot>,
    parts: PagedMap<ManifoldKey, Contact>,
}
trait Name: Data + Ord + Copy {
    fn key(self) -> [u64; 3];
}
impl Name for Patch {
    fn key(self) -> [u64; 3] {
        let [x, y] = self.words();
        [x, y, 0]
    }
}
impl Name for FarFeature {
    fn key(self) -> [u64; 3] {
        [
            self.block[0] as u64,
            self.block[1] as u64,
            self.ordinal.into(),
        ]
    }
}
fn rows<K: Name>(map: &PagedMap<K, Slot>) -> Vec<u64> {
    map.iter()
        .flat_map(|(name, s)| {
            let [x, y, z] = name.key();
            [x, y, z, s.index.into(), s.users]
        })
        .collect()
}
fn entity(e: Entity) -> u64 {
    u64::from(e.index) << 32 | u64::from(e.generation)
}
impl Slots {
    pub fn rows(&self) -> u64 {
        k::ps_rows(
            self.parts.len() as u64,
            self.assigned.len() as u64,
            self.far.len() as u64,
        )
        .unwrap()
    }
    pub fn get(&self, patch: Patch) -> Option<u32> {
        k::ps_get(&rows(&self.assigned), &patch.key())
            .unwrap()
            .try_into()
            .ok()
    }
    pub(crate) fn patches(g: &PartGeometry) -> [Option<Patch>; 6] {
        let all: Vec<_> = (0..g.pieces())
            .flat_map(|i| (0..6).filter_map(move |f| g.patch(i, f)))
            .collect();
        let words: Vec<_> = all.iter().flat_map(|p| p.words()).collect();
        let mut picks = [0; 6];
        let n = k::ps_patches(&words, &mut picks).unwrap() as usize;
        std::array::from_fn(|i| (i < n).then(|| all[picks[i] as usize]))
    }
    pub(crate) fn valid(&self, owner: Entity) -> bool {
        let mut parts = Vec::new();
        for (m, c) in self.parts.iter() {
            parts.extend([
                entity(m.low.to_entity()),
                entity(m.high.to_entity()),
                m.low_subshape.into(),
                m.high_subshape.into(),
            ]);
            parts.extend(c.patch.key());
            for f in c.far {
                parts.extend(f.map_or([0, 0, 1 << 32], Name::key));
            }
        }
        k::ps_valid(
            entity(owner),
            &rows(&self.assigned),
            &rows(&self.far),
            &parts,
        )
        .unwrap()
    }
    fn apply(&mut self, m: ManifoldKey, fresh: Option<Contact>, ids: [u32; 5]) -> bool {
        let old = self.parts.get(&m).copied();
        let words = |row: Option<Contact>| {
            let mut data = Vec::new();
            if let Some(c) = row {
                data.extend(c.patch.key());
                for f in c.far {
                    data.extend(f.map_or([0, 0, 1 << 32], Name::key));
                }
            }
            data
        };
        let mut ops = [0; 12];
        let n = k::ps_replace(&words(old), &words(fresh), &mut ops).unwrap();
        for &op in &ops[..n as usize] {
            match op as usize {
                0 => {
                    self.parts.remove(&m);
                }
                1 => update(&mut self.assigned, old.unwrap().patch, None),
                j @ 2..=5 => update(&mut self.far, old.unwrap().far[j - 2].unwrap(), None),
                6 => update(&mut self.assigned, fresh.unwrap().patch, Some(ids[0])),
                j @ 7..=10 => update(
                    &mut self.far,
                    fresh.unwrap().far[j - 7].unwrap(),
                    Some(ids[j - 6]),
                ),
                11 => {
                    self.parts.insert(m, fresh.unwrap());
                }
                _ => unreachable!(),
            }
        }
        n != 0
    }
    pub fn retire_contact(&mut self, m: ManifoldKey) -> bool {
        self.apply(m, None, [0; 5])
    }
    pub fn contact(
        &mut self,
        m: ManifoldKey,
        patch: Patch,
        names: &Names,
        features: &[[u32; 2]],
        end: usize,
    ) -> bool {
        let ids: Vec<_> = names.named.iter().map(|p| p.0).collect();
        let mut picks = [0; 4];
        let n =
            k::ps_contact(features.as_flattened(), &ids, end as u32, &mut picks).unwrap() as usize;
        let picked = &picks[..n];
        let c = Contact {
            patch,
            far: std::array::from_fn(|j| picked.get(j).map(|&i| names.named[i as usize].1)),
        };
        let mut numbers = [0; 5];
        numbers[0] = [m.low_subshape, m.high_subshape][end];
        for (dst, &i) in numbers[1..].iter_mut().zip(picked) {
            *dst = ids[i as usize];
        }
        self.apply(m, Some(c), numbers)
    }
}
fn update<K: Name>(map: &mut PagedMap<K, Slot>, key: K, index: Option<u32>) {
    let s = map.get(&key).copied();
    let users = k::ps_refs(s.map_or(0, |s| s.users), index.is_some()).unwrap();
    if users == 0 {
        map.remove(&key);
    } else {
        map.insert(
            key,
            Slot {
                index: index.unwrap_or_else(|| s.unwrap().index),
                users,
            },
        );
    }
}
struct Numbers {
    added: Vec<u64>,
    next: u64,
    high: u64,
    occupied: bool,
}
impl Numbers {
    fn new(first: u32) -> Self {
        Self {
            added: Vec::new(),
            next: first.into(),
            high: first.into(),
            occupied: false,
        }
    }
    fn assign<K: Name>(
        &mut self,
        live: &PagedMap<K, Slot>,
        key: K,
        last: u32,
        owner: Entity,
    ) -> Result<u32, Refusal> {
        let mut state = [self.next, self.high, 0];
        let id = k::ps_assign(
            &rows(live),
            &self.added,
            &key.key(),
            last.into(),
            &mut state,
        )
        .unwrap();
        [self.next, self.high, _] = state;
        self.occupied |= state[2] != 0 || id == 1u64 << 32;
        if state[2] != 0 {
            self.added.extend(key.key());
            self.added.extend([id, 0]);
        }
        id.try_into().map_err(|_| Refusal::local(4,owner,None,""))
    }
}
pub struct Names {
    patches: Numbers,
    features: Numbers,
    named: Vec<(u32, FarFeature)>,
}
impl Default for Names {
    fn default() -> Self {
        Self {
            patches: Numbers::new(0),
            features: Numbers::new(PartFeature::FACE + 1),
            named: Vec::new(),
        }
    }
}
impl Names {
    pub fn after_patches(&self, slots: &Slots) -> u32 {
        if self.patches.occupied {
            self.patches.high as u32
        } else {
            k::ps_after(&rows(&slots.assigned), 0).unwrap() as u32
        }
    }
    pub fn patch(&mut self, slots: &Slots, owner: Entity, p: Patch) -> Result<u32, Refusal> {
        self.patches.assign(&slots.assigned, p, u32::MAX - 2, owner)
    }
    pub fn feature(
        &mut self,
        slots: &Slots,
        owner: Entity,
        part: Part,
        f: &mut PartFeature,
    ) -> Result<(), Refusal> {
        let [x, y] = part.as_cell();
        let mut block = [0; 2];
        if k::ps_feature(x, y, f.ordinal, &mut block).unwrap() {
            let key = FarFeature {
                block: block.map(|v|v as i64),
                ordinal: f.ordinal,
            };
            let id = self.features.assign(&slots.far, key, u32::MAX, owner)?;
            let ids: Vec<_> = self.named.iter().map(|p| p.0).collect();
            if let Ok(i) = u32::try_from(k::ps_remember(&ids, id).unwrap()) {
                self.named.insert(i as usize, (id, key));
            }
            f.ordinal = id;
        }
        Ok(())
    }
}
#[cfg(test)]
#[path = "slots_tests.rs"]
mod tests;
