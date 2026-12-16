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
        let key = patch.key();
        let live = self.assigned.get(&patch)?;
        k::ps_get(
            &[key[0], key[1], key[2], live.index.into(), live.users],
            &key,
        )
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
            &mut vec![0; 2 * self.assigned.len().max(self.far.len()) as usize],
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
        let mut picks = [0; 4];
        let n =
            k::ps_reverse_picks(features.as_flattened(), &names.named, end as u32, &mut picks).unwrap() as usize;
        let picked = &picks[..n];
        let c = Contact {
            patch,
            far: std::array::from_fn(|j| picked.get(j).map(|&i| {
                let row=names.named[i as usize];
                FarFeature {block:[row.x as i64,row.y as i64],ordinal:row.ordinal}
            })),
        };
        let mut numbers = [0; 5];
        numbers[0] = [m.low_subshape, m.high_subshape][end];
        for (dst, &i) in numbers[1..].iter_mut().zip(picked) {
            *dst = names.named[i as usize].id;
        }
        self.apply(m, Some(c), numbers)
    }
}
fn update<K: Name>(map: &mut PagedMap<K, Slot>, key: K, index: Option<u32>) {
    let s = map.get(&key).copied();
    let mut slot = [0; 2];
    match k::ps_update(
        s.map_or(0, |s| s.users),
        s.map_or(0, |s| s.index),
        index.unwrap_or(0),
        index.is_some(),
        &mut slot,
    )
    .unwrap()
    {
        0 => {
            map.remove(&key);
        }
        1 => {
            map.insert(
                key,
                Slot {
                    index: slot[0] as u32,
                    users: slot[1],
                },
            );
        }
        _ => unreachable!(),
    }
}
struct Numbers {
    added: Vec<u64>,
    next: u64,
    state: [u64; 7],
    live: Option<Vec<u64>>,
    table: Vec<u32>,
}
impl Numbers {
    fn new(first: u32) -> Self {
        Self {
            next: first.into(),
            added: Vec::new(),
            state: [first.into(), first.into(), 0, 0, 0, 0, 0],
            live: None,
            table: Vec::new(),
        }
    }
    fn assign<K: Name>(
        &mut self,
        live: &PagedMap<K, Slot>,
        key: K,
        last: u32,
        owner: Entity,
    ) -> Result<u32, Refusal> {
        self.added.resize(self.state[4] as usize + 5, 0);
        self.state[0] = self.next;
        let packed = self.live.get_or_insert_with(|| rows(live));
        let n = packed.len() / 5;
        let need = n + (2 * (n + self.added.len() / 5)).next_power_of_two();
        if self.table.len() < need {
            self.table.resize(need, 0);
        }
        let id = k::ps_intern(
            packed,
            &key.key(),
            last.into(),
            &mut self.added,
            &mut self.state,
            &mut self.table,
        )
        .unwrap();
        self.next = self.state[0];
        id.try_into()
            .map_err(|_| Refusal::local(4, owner, None, ""))
    }
}
pub struct Names {
    patches: Numbers,
    features: Numbers,
    named: Vec<k::PsReverse>,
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
        let rows_fallback;
        let live = match &self.patches.live {
            Some(data) => data,
            None => {
                rows_fallback = rows(&slots.assigned);
                &rows_fallback
            }
        };
        k::ps_high(live, &self.patches.state).unwrap() as u32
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
                block: block.map(|v| v as i64),
                ordinal: f.ordinal,
            };
            let id = self.features.assign(&slots.far, key, u32::MAX, owner)?;

            self.named.push(k::PsReverse::default());
            let n=k::ps_reverse(id,&block,key.ordinal,&mut self.named).unwrap();
            self.named.truncate(n as usize);
            f.ordinal = id;
        }
        Ok(())
    }
}
#[cfg(test)]
#[path = "slots_tests.rs"]
mod tests;
