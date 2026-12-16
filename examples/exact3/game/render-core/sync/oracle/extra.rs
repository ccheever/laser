// Source fragments compiled from the unmodified pose map in this target.
use exact_game_core::{Entity, Owner, ViewId};
type Scope = Option<ViewId>;
include!("pose_original.rs");
type PoseUser = (usize, Scope, Owner, PoseUse, u32);
#[derive(Default)]
struct Rows {
    extra: [Vec<Vec<PoseUser>>; 2],
    sub_count: usize,
    moved: Vec<(Scope, Owner)>,
}
fn main() {
    let mut rows = Rows::default();
    // Equal index with another generation, different scope and producer,
    // shorter and longer keys in reverse order, repeated claims.
    let keys = [&b""[..], b"ba", b"b", b"a", b"", b"\xff"];
    let mut seed = 3214567u32;
    let mut live = vec![];
    for i in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let (who, view, p, kind, item) = match i {
            0..=1 => (1, 1, 0, 0, 0),
            2 => (2, 1, 0, 0, 0),
            3 => (1, 0, 0, 0, 0),
            4 => (1, 1, 1, 0, 0),
            5 => (1, 1, 0, 1, 0),
            6 => (1, 1, 0, 3, 2),
            7 => (1, 1, 0, 3, 3),
            _ => (
                seed % 8,
                (seed >> 4) % 3,
                (seed >> 7) % 2,
                (seed >> 13) % 4,
                (seed >> 18) % 5,
            ),
        };
        let (hi, lo) = (7, if who == 7 { 2 } else { 1 });
        let owner = if who == 0 || who >= 6 {
            Owner::Entity(Entity {
                index: hi,
                generation: lo,
            })
        } else {
            Owner::Instance {
                scope: (hi, lo),
                key: keys[who as usize].into(),
            }
        };
        live.push((who, view, p, kind, if kind < 2 { 0 } else { item }, owner));
    }
    for added in [true, false] {
        for (who, view, p, kind, item, owner) in &live {
            let scope = (*view != 0).then_some(ViewId(*view));
            let record = match kind {
                0 => PoseUse::Sync,
                1 => PoseUse::Break,
                2 => PoseUse::Order(*item),
                _ => PoseUse::Bound(*item),
            };
            let before = rows.sub_count;
            rows.update(added, *p as usize, scope, owner.clone(), record);
            let code = match before.cmp(&rows.sub_count) {
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Less => 2,
                _ => 3,
            };
            if added && *p == 0 {
                rows.notify(scope, owner);
            }
            println!(
                "{who} {view} {p} {kind} {item} {} {code} {} {}",
                added as u32,
                rows.sub_count,
                rows.moved.len()
            );
        }
    }
    for (scope, owner) in rows.moved {
        let id = match owner {
            Owner::Entity(e) => {
                if e.generation == 2 {
                    7
                } else {
                    0
                }
            }
            Owner::Instance { key, .. } => keys.iter().rposition(|v| *v == key.as_ref()).unwrap(),
        };
        println!("{} {id}", scope.map_or(0, |v| v.0));
    }
}
