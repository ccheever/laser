// The original sync and count functions drive recording render callbacks.
use crate::look::ModelLook;
use exact_game_3d::{MaterialId, ShapeId, Solid};
use exact_game_asset::model::{Node, NONE};
use exact_game_asset::{Catalogue, Cells, Entry, Model};
use exact_game_core::data::Replaced;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
type Pose = bool;
type PoseOrder = fn(u64, &Pose) -> u64;
#[derive(Clone)]
struct Entity {
    index: u32,
}
#[derive(Clone)]
enum Owner {
    Entity(Entity),
    Instance {},
}
type StandIns = Vec<(Owner, Option<Solid>, u64)>;
enum SolidsFault {
    StandInOnSpot,
    StoodWithoutStandIn,
    TurnsUncounted,
}
#[derive(Clone, Copy, PartialEq)]
struct Id(u32);
impl Id {
    fn index(self) -> u32 {
        self.0
    }
}
#[derive(Default, Clone, Copy)]
struct Draw {
    sort: u64,
    words: [u32; 2],
    payload: Option<Id>,
}
impl Draw {
    fn new(sort: u64) -> Self {
        Self {
            sort,
            ..Self::default()
        }
    }
    fn payload(mut self, id: Id) -> Self {
        self.payload = Some(id);
        self
    }
    fn words(mut self, v: [u32; 2]) -> Self {
        self.words = v;
        self
    }
    fn ordered_by_pose(self, _: bool) -> Self {
        self
    }
}
struct Held {
    nodes: Vec<Node>,
    entry: Entry,
    ready: bool,
    drawn: [[u32; 2]; 4],
    payloads: Vec<Id>,
    first: u32,
    stands: Vec<((u64, usize), u32)>,
}
struct State {
    models: Vec<Held>,
    culling: Option<()>,
    work: [Cell<u64>; 2],
}
struct Assets(Rc<RefCell<State>>);
struct Attached<M> {
    assets: Assets,
    mode: M,
    seed: bool,
}
impl Attached<()> {
    fn seeded(&self, f: SolidsFault) -> bool {
        self.seed && matches!(f, SolidsFault::StoodWithoutStandIn)
    }
}
struct Changes<'a> {
    owner: &'a Owner,
    turn: bool,
    look: Option<ModelLook>,
    moved: bool,
}
impl Changes<'_> {
    fn of<T>(&self) -> impl Iterator<Item = (&Owner, Option<&ModelLook>)> {
        (!self.moved)
            .then_some((self.owner, self.look.as_ref()))
            .into_iter()
    }
    fn changed_poses(&self) -> impl Iterator<Item = (&Owner, &Pose)> {
        self.moved.then_some((self.owner, &self.turn)).into_iter()
    }
    fn pose(&self, _: &Owner) -> Pose {
        self.turn
    }
}
#[derive(Default)]
struct Records<'a> {
    old: Option<Draw>,
    stand: bool,
    action: u32,
    draws: Vec<Draw>,
    init: &'a [u8],
}
impl Records<'_> {
    fn record(&self, _: &Owner, part: u32) -> Option<Draw> {
        match part {
            1 => self.old,
            STAND_PART if self.stand => Some(Draw::default()),
            _ => None,
        }
    }
    fn remove(&mut self, _: &Owner, _: u32) {
        self.action |= 4;
    }
    fn payload(&mut self, _: &[u8]) -> Id {
        self.action |= 8;
        Id(999)
    }
    fn update_payload(&mut self, _: Id, _: &[u8]) {
        self.action |= 16;
    }
    fn free_payload(&mut self, _: Id) {
        self.action |= 32;
    }
    fn set(&mut self, _: &Owner, _: u32, draw: Draw) {
        self.draws.push(draw);
    }
}
trait ShapeOrder {
    fn put(
        &self,
        out: &mut Records<'_>,
        at: (&Owner, u32),
        index: u32,
        pose: Pose,
        draw: Draw,
        old: Option<Draw>,
    );
}
impl ShapeOrder for () {
    fn put(
        &self,
        out: &mut Records<'_>,
        at: (&Owner, u32),
        _: u32,
        _: Pose,
        draw: Draw,
        _: Option<Draw>,
    ) {
        assert_eq!(at.1 as usize, out.draws.len() + 1);
        out.action |= 64;
        out.draws.push(draw);
    }
}
include!("rigid.rs");
fn order(s: u64, p: &Pose) -> u64 {
    (s & !(MIRRORED << 56)) | ((MIRRORED * u64::from(*p)) << 56)
}
fn make(e: Entry, ready: bool, first: u32) -> Held {
    Held {
        nodes: vec![],
        entry: e,
        ready,
        first,
        payloads: vec![Id(41), Id(42)],
        stands: Vec::new(),
        drawn: Default::default(),
    }
}
pub fn harvest() {
    let cat = std::fs::read("scene.bin").unwrap();
    let e = Catalogue::read(&cat).unwrap().entry(0).unwrap();
    let mut rows = Vec::new();
    let mut held = make(e, true, 0);
    let mut socket = Vec::new();
    for (i, name) in ["root", "arm", "joint"].iter().enumerate() {
        let node = Node {
            name: exact_game_core::data::fnv1a(name.as_bytes()),
            parent: if i == 0 { NONE } else { i as u32 - 1 },
            mesh: NONE,
            matrix: std::array::from_fn(|j| ((i * 13 + j * 5) % 17) as f32 * 0.125 - 0.75),
        };
        socket.extend(node.name.to_le_bytes());
        socket.extend(node.parent.to_le_bytes());
        socket.extend(node.mesh.to_le_bytes());
        for f in node.matrix {
            socket.extend(f.to_le_bytes());
        }
        held.nodes.push(node);
    }
    let assets = Assets(Rc::new(RefCell::new(State {
        models: vec![held],
        culling: None,
        work: Default::default(),
    })));
    assert!(assets.socket(Model(7), "unknown").is_none());
    for f in assets.socket(Model(7), "joint").unwrap() {
        socket.extend(f.to_le_bytes());
    }
    std::fs::write("socket.bin", socket).unwrap();
    let mut rng = 1357u32;
    for i in 0..384 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let bit = |j: u32| rng & (1u32 << j) != 0;
        let ready = bit(1);
        let a = Attached {
            assets: Assets(Rc::new(RefCell::new(State {
                models: vec![make(e, ready, 0), make(Entry { handle: 11, ..e }, ready, 9)],
                culling: None,
                work: Default::default(),
            }))),
            mode: (),
            seed: bit(9),
        };
        let owner = if bit(0) {
            Owner::Entity(Entity { index: 77 })
        } else {
            Owner::Instance {}
        };
        let previous = if bit(2) { u32::from(bit(3)) } else { u32::MAX };
        let next = if bit(4) { u32::from(bit(5)) } else { u32::MAX };
        let mut look = ModelLook::of(Model(if next == 1 { 11 } else { 7 })).cast_shadows(!bit(6));
        if bit(7) {
            look = look.stand_in(Solid::new(ShapeId(255), MaterialId(6)));
        }
        if bit(8) {
            look = look.metallic(0.1);
        }
        let own = previous != u32::MAX && bit(10);
        let old = (previous != u32::MAX).then(|| {
            Draw::new(64 << 56)
                .payload(Id(147))
                .words([41, previous | if own { OWN } else { 0 }])
        });
        let mut out = Records {
            old,
            stand: bit(11),
            ..Default::default()
        };
        let c = Changes {
            owner: &owner,
            turn: bit(12),
            look: (next != u32::MAX).then_some(look),
            moved: false,
        };
        let mut stand = Vec::new();
        sync_parts(&a, &c, &mut out, order, &mut stand);
        let mut action = out.action;
        let mut bits = 0;
        if let Some((_, solid, key)) = stand.first() {
            action |= if solid.is_some() { 1 } else { 2 };
            bits = *key;
        }
        for v in [rng, previous, next, action] {
            rows.extend(v.to_le_bytes());
        }
        rows.extend(bits.to_le_bytes());
        for j in 0..2 {
            let d = out.draws.get(j).copied().unwrap_or_default();
            rows.extend(d.sort.to_le_bytes());
            for w in d.words {
                rows.extend(w.to_le_bytes());
            }
        }
        if let Some(&d) = out.draws.first() {
            let state = a.assets.0.borrow();
            let counts = state.models[next as usize].drawn;
            rows.extend(
                (counts.iter().flatten().position(|v| *v == 1).unwrap() as u32).to_le_bytes(),
            );
            drop(state);
            out.old = Some(d);
            out.draws.clear();
            let moved = Changes {
                owner: &owner,
                turn: bit(13),
                look: None,
                moved: true,
            };
            sync_parts(&a, &moved, &mut out, order, &mut Vec::new());
            rows.extend(
                out.draws
                    .first()
                    .map_or(u32::MAX, |d| d.words[1])
                    .to_le_bytes(),
            );
        } else {
            rows.extend([0xff; 8]);
        }
        assert_eq!(rows.len(), (i + 1) * 64);
    }
    std::fs::write("rigid.bin", rows).unwrap();
    let mut source =
        String::from("let pool = word >> 12u;\nx, i32((word >> 4u) & 255u), dx, dy);\n".repeat(2));
    std::fs::write("mip_before.bin", &source).unwrap();
    patch_mip_bias(&mut source);
    std::fs::write("mip_after.bin", source).unwrap();
}
