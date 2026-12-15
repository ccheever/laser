// Keep both validation passes and the entire row owner unmodified.
use exact_game_3d::{Lamp, Spot};
use exact_game_core::{math::cos, Owner, ViewId};
use exact_game_render_core::{Draw, FramePosePair};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Default)]
struct Lamps {
    rows: Vec<Option<(RowKey, RowVal)>>,
    by_key: Vec<(RowKey, usize)>,
    live: usize,
}
#[derive(Default)]
struct Changes<'a> {
    lamps: Vec<(&'a Owner, Option<&'a Lamp>)>,
    spots: Vec<(&'a Owner, Option<&'a Spot>)>,
}
trait Column: Sized {
    fn column<'a, 'b>(c: &'b Changes<'a>) -> &'b [(&'a Owner, Option<&'a Self>)];
}
impl Column for Lamp {
    fn column<'a, 'b>(c: &'b Changes<'a>) -> &'b [(&'a Owner, Option<&'a Self>)] {
        &c.lamps
    }
}
impl Column for Spot {
    fn column<'a, 'b>(c: &'b Changes<'a>) -> &'b [(&'a Owner, Option<&'a Self>)] {
        &c.spots
    }
}
impl<'a> Changes<'a> {
    fn of<T: Column + 'a>(&self) -> impl Iterator<Item = (&'a Owner, Option<&'a T>)> + '_ {
        T::column(self).iter().copied()
    }
}
struct Records<'a> {
    scope: Option<ViewId>,
    ops: &'a mut Vec<(Owner, u32, Option<Draw>)>,
}
impl Records<'_> {
    fn view(&self) -> Option<ViewId> {
        self.scope
    }
    fn set(&mut self, o: &Owner, p: u32, d: Draw) {
        self.ops.push((o.clone(), p, Some(d)));
    }
    fn remove(&mut self, o: &Owner, p: u32) {
        self.ops.push((o.clone(), p, None));
    }
}
include!("original_sync.rs");
fn observe(s: &mut Lamps, c: &Changes, r: &mut Records) -> u32 {
    match catch_unwind(AssertUnwindSafe(|| s.sync(c, r))) {
        Ok(()) => 0,
        Err(reason) => {
            let text = reason
                .downcast_ref::<&str>()
                .copied()
                .or_else(|| reason.downcast_ref::<String>().map(String::as_str))
                .unwrap();
            if text.starts_with("L-cone:") {
                2
            } else if text.starts_with("L-values:") {
                3
            } else {
                panic!("{text}")
            }
        }
    }
}
fn batch(out: &mut Vec<u32>, input: &[[u32; 8]]) {
    let mut owner = Vec::new();
    let mut vals = Vec::new();
    for (i, r) in input.iter().enumerate() {
        owner.push(Owner::Entity(exact_game_core::Entity {
            index: i as u32,
            generation: 2,
        }));
        let f = |j: usize| f32::from_bits(r[j]);
        vals.push(Spot::new([f(1), f(2), f(3)], f(4), f(5), f(6), f(7)));
    }
    let mut changes = Changes::default();
    for ((o, v), r) in owner.iter().zip(&vals).zip(input) {
        match r[0] {
            0 => changes.lamps.push((o, None)),
            1 => changes.lamps.push((o, Some(&v.lamp))),
            2 => changes.spots.push((o, Some(v))),
            _ => unreachable!(),
        }
    }
    let mut s = Lamps::default();
    let mut ops = vec![];
    let status = observe(
        &mut s,
        &changes,
        &mut Records {
            scope: None,
            ops: &mut ops,
        },
    );
    out.extend([input.len() as u32, status]);
    out.extend(input.iter().flatten());
    if status != 0 {
        assert!(s.rows.is_empty() && s.live == 0 && ops.is_empty());
        return;
    }
    for o in &owner {
        if let Some((_, (l, cone, _))) = s.rows.iter().flatten().find(|((_, id, _), _)| id == o) {
            out.extend(l.colour.map(f32::to_bits));
            out.extend([l.intensity, l.range, cone[0], cone[1]].map(f32::to_bits));
            let draw = ops
                .iter()
                .find(|(id, _, _)| id == o)
                .unwrap()
                .2
                .as_ref()
                .unwrap();
            assert_eq!(draw.sort, (CLASS << 56));
            out.push(draw.words[0]);
        } else {
            out.extend([0; 8]);
        }
    }
}
include!("index.rs");
include!("tiles.rs");
include!("manager.rs");
fn main() {
    index_cases();
    tiles();
    manager_data();
    std::panic::set_hook(Box::new(|_| {}));
    let list = exact_game_3d::lamp_list();
    assert_eq!(list.looks.len(), 2);
    let ids = [list.id.0, list.looks[0].id, list.looks[1].id];
    let mut out = Vec::new();
    let p = [
        1,
        0.1f32.to_bits(),
        0.5f32.to_bits(),
        2f32.to_bits(),
        16f32.to_bits(),
        4f32.to_bits(),
        0,
        0,
    ];
    let mut spot = p;
    spot[0] = 2;
    spot[6] = 0.3f32.to_bits();
    spot[7] = 0.7f32.to_bits();
    batch(&mut out, &[]);
    batch(&mut out, &[[0; 8], p, spot]);
    let mut cases = 2u32;
    for i in 1..=7 {
        for value in [
            0, 0x80000000, 1, 0x3e999999, 0x3e99999a, 0x3f333333, 0x3fc90fdb, 0x3fc90fdc,
            0x7f7fffff, 0x7f800000, 0x7fc01234, 0x80000001, 0xff800000,
        ] {
            let mut row = spot;
            row[i] = value;
            batch(&mut out, &[row]);
            cases += 1;
        }
    }
    let mut invalid = p;
    invalid[3] = 0xbf800000;
    let mut backwards = spot;
    backwards[6] = spot[7];
    batch(&mut out, &[invalid, backwards]);
    cases += 1;
    for k in 0..32 {
        let mut row = p;
        row[1] = ((k * 8) as f32 / 255.).to_bits();
        row[2] = (((k * 8) as f32 + 0.99) / 255.).to_bits();
        row[3] = (1. - k as f32 / 31.).to_bits();
        batch(&mut out, &[row]);
        cases += 1;
    }
    let mut bytes = ids
        .into_iter()
        .flat_map(u64::to_le_bytes)
        .collect::<Vec<_>>();
    bytes.extend(cases.to_le_bytes());
    bytes.extend(out.into_iter().flat_map(u32::to_le_bytes));
    std::fs::write("batch.bin", bytes).unwrap();
}
