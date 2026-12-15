use exact_layout::*;
use std::hash::{Hash, Hasher};

#[derive(Default)]
pub struct Mixer(u64);
impl Hasher for Mixer {
    fn write(&mut self, bytes: &[u8]) {
        let mut a = [0u8; 8];
        a[..bytes.len()].copy_from_slice(bytes);
        self.0 = (self.0.rotate_left(5) ^ u64::from_le_bytes(a)).wrapping_mul(0x517cc1b727220a95);
    }
    fn finish(&self) -> u64 {
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}
pub fn hash(v: &impl Hash) -> u64 {
    let mut h = Mixer::default();
    v.hash(&mut h);
    h.finish()
}

pub fn intern() {
    let mut trace = Vec::<u32>::new();
    let mut spaces = SpaceInterner::default();
    for i in [3, 0, 3, 7, 0, 8, 7, 9] {
        let value = ConstraintSpace {
            env: EnvRevision(i),
            exclusions: Some(ExclusionSpaceId(i as u32)),
            incoming_break: Some(BreakTokenId(10 - i as u32)),
            ..Default::default()
        };
        let found = spaces.lookup_hashed(&value, 0).map_or(u32::MAX, |id| id.0);
        let id = spaces.intern_hashed(value, 0);
        trace.extend([
            1,
            i as u32,
            found,
            id.0,
            spaces.get(id).unwrap().env.0 as u32,
        ]);
    }
    trace.extend([2, 0, spaces.retain(SpaceId(0)).env.0 as u32, 0, 0]);
    for i in [1, 1, 2, 0, 2, 3, 0, 4, 0] {
        let (e, b) = spaces.release_edges(SpaceId(i));
        trace.extend([
            3,
            i,
            e.unwrap().0,
            b.unwrap().0,
            spaces.get(SpaceId(i)).is_some() as u32,
        ]);
    }
    for i in 0..4 {
        let id = spaces.intern(&ConstraintSpace::default(), &SubtreeDeps::default());
        trace.extend([4, i, id.0, spaces.release(id) as u32, 0]);
    }
    let mut ex = ExclusionSpaceInterner::default();
    for n in [0, 1, 2, 1, 8, 2] {
        let rects = (0..n)
            .map(|i| ExclusionRect {
                rect: LayoutRect {
                    x: LayoutUnit::from_raw(i),
                    ..Default::default()
                },
                side: FloatSide::Left,
            })
            .collect();
        let id = ex
            .intern(ExclusionSpace { rects })
            .map_or(u32::MAX, |id| id.0);
        trace.extend([5, n as u32, id, 0, 0]);
    }
    ex.retain(ExclusionSpaceId(0));
    for i in [0, 1, 0, 1, 2, 0] {
        let id = ExclusionSpaceId(i);
        trace.extend([
            6,
            i,
            ex.get(id).unwrap().rects.len() as u32,
            ex.release(id) as u32,
            0,
        ]);
    }
    let arena = FragmentArena::default();
    for n in [0, 1, 7, 8, 9, 16, 8, 0] {
        let id = arena.intern_break((0..n).collect());
        trace.extend([7, n as u32, id.0, 0, 0]);
    }
    std::fs::write(
        "intern",
        trace
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
