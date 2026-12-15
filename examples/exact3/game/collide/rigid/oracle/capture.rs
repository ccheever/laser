// Compiled twice with the same test drivers. Only the linked crate changes.
use exact_game_core::{data, Data, Entity};
use exact_game_rigid_source::*;
use exact_game_tiles::Layer;
use std::{
    cell::RefCell,
    fs::File,
    io::{BufWriter, Write},
};
thread_local! {
    static STREAM:RefCell<BufWriter<File>>=RefCell::new(BufWriter::new(File::create(
        std::path::Path::new(&std::env::var("RIGID_TRACE").unwrap()).join(std::thread::current().name().unwrap())
    ).unwrap()));
}
fn record(value: impl std::fmt::Debug) {
    STREAM.with(|s| writeln!(s.borrow_mut(), "{value:?}").unwrap())
}
fn saved<T: Data>(v: &T) -> (usize, u64) {
    let bytes = data::encode(v);
    (
        bytes.len(),
        bytes.iter().fold(0xcbf29ce484222325u64, |s, b| {
            (s ^ *b as u64).wrapping_mul(0x100000001b3)
        }),
    )
}
fn geometry(p: Part, g: &PartGeometry) -> u64 {
    let mut d = crate::witness::Digest(0xcbf29ce484222325);
    d.part(p, g);
    d.0
}
pub trait RevisionTrace: RigidSource {
    fn input(&self);
    fn traced_revise(
        &self,
        seen: &mut Option<Self::Receipt>,
        budget: &mut Budget,
        each: &mut dyn FnMut(Change),
    ) -> Result<bool, SourceError> {
        self.input();
        let check = self.motion().check(self.binding().collider);
        packet(
            11,
            &motion_words(self.motion(), 6, Faults::NONE),
            &[if check.is_ok() { 0 } else { 101 }],
        );
        record((
            "revise",
            self.binding(),
            self.motion(),
            seen.as_ref().map(saved),
            *budget,
        ));
        let mut seq = vec![];
        let result = self.revise(seen, budget, &mut |c| {
            seq.push((
                c.part,
                c.moved(),
                c.old.as_ref().map(|g| geometry(c.part, g)),
                c.new.as_ref().map(|g| geometry(c.part, g)),
            ));
            each(c)
        });
        record((result, *budget, seen.as_ref().map(saved), seq));
        result
    }
}
impl RevisionTrace for RigidTiles<'_> {
    fn input(&self) {
        record((
            "tiles",
            saved(self.layer),
            saved(self.edits),
            self.watch.compared(),
            self.watch.tallied(),
        ))
    }
}
impl RevisionTrace for RigidHeights<'_> {
    fn input(&self) {
        record((
            "heights",
            saved(self.heights),
            self.heights.version(),
            self.heights.pending(),
        ))
    }
}
pub trait ReadTrace: Accepted {
    fn traced_cells(&self, w: Window) -> Result<Cells, SourceError> {
        let r = self.cells(w);
        let mut a = window_words(w).to_vec();
        if self.planar().is_err() {
            a.extend(grid_words(&data::encode(self)))
        }
        let b = r
            .map(|c| vec![0, Part::cell(c.first).bits(), Part::cell(c.last).bits()])
            .unwrap_or(vec![1]);
        packet(9, &a, &b);
        record(("cells", self.owner(), w, r));
        r
    }
    fn traced_part(&self, p: Part, b: &mut Budget) -> Result<Option<PartGeometry>, SourceError> {
        let before = *b;
        let r = self.part(p, b);
        record((
            "part",
            p,
            before,
            *b,
            r.as_ref().map(|g| g.as_ref().map(|v| geometry(p, v))),
        ));
        r
    }
    fn traced_list(
        &self,
        r: &[Cells],
        b: &mut Budget,
        each: &mut dyn FnMut(Part, PartGeometry),
    ) -> Result<(), SourceError> {
        let before = *b;
        let mut seq = vec![];
        let result = self.list(r, b, &mut |p, g| {
            seq.push((p, geometry(p, &g)));
            each(p, g)
        });
        record(("list", r, before, *b, result, seq));
        result
    }
}
impl<T: Accepted> ReadTrace for T {}
pub trait WatchTrace {
    fn traced_observe(
        &mut self,
        e: Entity,
        l: &Layer,
        a: &mut TileEdits,
    ) -> Result<(), SourceError>;
    fn traced_observe_with(
        &mut self,
        e: Entity,
        l: &Layer,
        a: &mut TileEdits,
        f: Faults,
    ) -> Result<(), SourceError>;
}
impl WatchTrace for TileWatch {
    fn traced_observe(
        &mut self,
        e: Entity,
        l: &Layer,
        a: &mut TileEdits,
    ) -> Result<(), SourceError> {
        self.traced_observe_with(e, l, a, Faults::NONE)
    }
    fn traced_observe_with(
        &mut self,
        e: Entity,
        l: &Layer,
        a: &mut TileEdits,
        f: Faults,
    ) -> Result<(), SourceError> {
        record(("watch", e, saved(l), saved(a), f));
        let expected = word(&data::encode(a), 8);
        let actual = word(&data::encode(&TileEdits::of(l)), 8);
        let cold = TileWatch::default().observe_with(e, l, &mut a.clone(), f);
        packet(
            12,
            &[mask(f), expected, actual],
            &[if cold.is_ok() { 5 } else { 4 }],
        );
        let r = self.observe_with(e, l, a, f);
        record((r, self.compared(), self.tallied(), saved(a)));
        r
    }
}
pub trait MotionTrace {
    fn traced_reach_with(self, e: Entity, w: Window, f: Faults) -> Result<Reach, SourceError>;
    fn traced_reach(self, e: Entity, w: Window) -> Result<Reach, SourceError>;
    fn traced_approach_with(self, p: [[f64; 3]; 2], b: bool, s: f32, f: Faults)
        -> Option<Approach>;
}
impl MotionTrace for SourceMotion {
    fn traced_reach_with(self, e: Entity, w: Window, f: Faults) -> Result<Reach, SourceError> {
        let r = self.reach_with(e, w, f);
        let mut a = motion_words(self, 5, f);
        a.extend(window_words(w));
        let mut b = vec![];
        match r {
            Ok(Reach::Path(w)) => {
                b.push(6);
                b.extend(window_words(w))
            }
            Ok(Reach::Ends { old, new }) => {
                b.push(if old.is_some() { 12 } else { 7 });
                for w in old.into_iter().chain([new]) {
                    b.extend(window_words(w))
                }
            }
            Err(SourceError::Window { .. }) => b.push(100),
            Err(_) => b.push(101),
        }
        packet(11, &a, &b);
        record(("reach", self, e, w, f, r));
        r
    }
    fn traced_reach(self, e: Entity, w: Window) -> Result<Reach, SourceError> {
        self.traced_reach_with(e, w, Faults::NONE)
    }
    fn traced_approach_with(
        self,
        p: [[f64; 3]; 2],
        b: bool,
        s: f32,
        f: Faults,
    ) -> Option<Approach> {
        let r = self.approach_with(p, b, s, f);
        let mut a = motion_words(self, 4, f);
        a.extend(p.into_iter().flatten().map(f64::to_bits));
        let values = r
            .map(|v| vec![2, v.bottom.to_bits(), v.descent.to_bits()])
            .unwrap_or(vec![0]);
        packet(11, &a, &values);
        record(("approach", self, p, b, s, f, r));
        r
    }
}

fn packet(op: u64, a: &[u64], b: &[u64]) {
    let words = [op, a.len() as u64, b.len() as u64]
        .into_iter()
        .chain(a.iter().chain(b).copied());
    STREAM.with(|s| {
        writeln!(
            s.borrow_mut(),
            "vector {}",
            words.map(|n| n.to_string()).collect::<Vec<_>>().join(" ")
        )
        .unwrap()
    })
}
fn mask(f: Faults) -> u64 {
    format!("{f:?}")
        .trim_start_matches("Faults(")
        .trim_end_matches(')')
        .parse()
        .unwrap()
}
fn window_words(w: Window) -> [u64; 6] {
    [w.min.x, w.min.y, w.min.z, w.max.x, w.max.y, w.max.z].map(|v| v.to_bits().into())
}
fn motion_words(m: SourceMotion, op: u64, f: Faults) -> Vec<u64> {
    let mut a = vec![
        op,
        mask(f),
        match m {
            SourceMotion::Fixed => 0,
            SourceMotion::Advance { .. } => 1,
            SourceMotion::Jump {
                previous: Some(_), ..
            } => 2,
            _ => 3,
        },
    ];
    for end in [Endpoint::Start, Endpoint::End] {
        let p = m
            .placement(end)
            .unwrap_or(exact_game_core::math::Pose::IDENTITY);
        let (v, q, s) = (p.translation, p.rotation, p.scale);
        a.extend([v.x, v.y, v.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(|v| v.to_bits() as u64));
    }
    a
}
fn word(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}
fn grid_words(receipt: &[u8]) -> [u64; 6] {
    let raw = |i: usize| u32::from_le_bytes(receipt[i..i + 4].try_into().unwrap());
    let part = |i| Part::cell([raw(i) as i32, raw(i + 4) as i32]).bits();
    [
        raw(8) as u64,
        raw(12) as u64,
        raw(16) as u64,
        raw(20) as u64,
        part(24),
        part(32),
    ]
}
