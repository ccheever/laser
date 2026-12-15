// Observe private Glows with the original methods and a single element
// substituted for the Changes iterator. The public track and solid types,
// enum ordering, text transform, lookup and payload writes are stock.
use exact_game_3d::{Glow, MaterialId, ShapeId, Solid};
use exact_game_core::*;
include!("assertions.rs");
mod reference {
    use super::Glow;
    include!("private.rs");
    use super::*;
    pub(super) fn observe() {
        let mut g = Glows::default();
        let mut text = String::from("let x=1; var c = m[1].rgb + local;");
        g.text(&mut text);
        std::fs::write("text.bin", text).unwrap();
        std::fs::write("channel.txt", TEXT).unwrap();
        let mut b = vec![];
        let mut seed = 0x3fb43818u32;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let instance = |a, b, s: &[u8]| Owner::Instance {
            scope: (a, b),
            key: s.into(),
        };
        let entity = |index, generation| Owner::Entity(Entity { index, generation });
        let owners = [
            instance(1, 2, b"ball"),
            entity(256, 0),
            instance(1, 2, b"ba"),
            entity(1, 1),
            instance(1, 2, b"ball\0"),
            entity(1, 2),
            instance(2, 2, b"ball"),
            instance(1, 0, b""),
        ];
        let tracks = tracks();
        for i in 0..200 {
            let which = if i < 8 {
                i
            } else if i >= 184 {
                (i - 184) / 2
            } else {
                rnd() as usize % 8
            };
            let o = &owners[which];
            let field = if i < 8 {
                2
            } else if i >= 184 {
                1 + i % 2
            } else {
                1 + rnd() as usize % 2
            };
            let present = i < 8 || (i < 184 && rnd() % 3 != 0);
            let t = tracks[rnd() as usize % tracks.len()];
            let solid = Solid::new(ShapeId(i as u32), MaterialId(0));
            let k = key(o);
            let n = g.rows.len();
            let before = g.rows.binary_search_by(|r| r.0.cmp(o));
            let mut again = vec![];
            if field == 1 {
                let value = Glow::new(t);
                let (owner, glow) = (o, present.then_some(&value));
                include!("change.rs");
            } else {
                g.solid(o, present.then_some(&solid));
            }
            let mut payload = [0xa5; 128];
            g.write(o, &mut payload);
            let op = match g.rows.len().cmp(&n) {
                std::cmp::Ordering::Less => 3,
                std::cmp::Ordering::Greater => 2,
                std::cmp::Ordering::Equal => 1,
            };
            for word in [
                field as u32,
                present as u32,
                before.unwrap_or_else(|v| v) as u32,
                before.is_ok() as u32,
                op,
                again.len() as u32,
                g.rows.len() as u32,
                g.has(o) as u32,
                k.len() as u32,
            ] {
                b.extend(word.to_le_bytes());
            }
            b.extend(k);
            for w in input(&t) {
                b.extend(w.to_le_bytes());
            }
            b.extend(exact_game_core::data::fnv1a(&payload).to_le_bytes());
        }
        assert!(g.rows.is_empty());
        std::fs::write("owners.bin", b).unwrap();
    }
}
include!("original_tests.rs");
fn main() {
    reference::observe();
    let mut b = vec![];
    let list = exact_game_3d::glow_list();
    assert_eq!(list.looks.len(), 1);
    assert!(list.deadlines.is_some());
    b.extend(list.id.0.to_le_bytes());
    b.extend(list.looks[0].id.to_le_bytes());
    for start in [0, u32::MAX as u64, u64::MAX - 1, u64::MAX] {
        for phase in [0u16, 1, 65535] {
            for ticks in [0, 1, u32::MAX] {
                let mut t = tracks()[0];
                t.start = Tick(start);
                t.phase = Phase::from_bits(phase);
                t.ticks = ticks;
                let deadline = Glow::new(t).until();
                b.extend(start.to_le_bytes());
                b.extend(ticks.to_le_bytes());
                b.extend((phase as u32).to_le_bytes());
                b.extend((deadline.is_some() as u32).to_le_bytes());
                b.extend(deadline.map_or(0, |t| t.0).to_le_bytes());
            }
        }
    }
    std::fs::write("deadlines.bin", b).unwrap();
}
