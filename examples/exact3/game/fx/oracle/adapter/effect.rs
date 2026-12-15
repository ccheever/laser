use crate::store::host::Session;
use crate::{abi, ct, fields, refusal::error, Curve, Picture, Tick};
use std::{borrow::Cow, sync::Mutex};
/// Index in the game's effects table; a table refuses the wrong kind or an absent id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Id(pub u32);
/// A refusal names its table row, field and remedy without formatting delivery text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub effect: &'static str,
    pub field: &'static str,
    pub fix: &'static str,
    /// Declared and installation rates; absent unless the installation rate differs.
    pub rates: Option<(std::num::NonZeroU32, u32)>,
}
/// Point, sphere, cone or box. Extents are radius; radius and height; or half widths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub kind: u32,
    pub extents: [f32; 3],
}
/// Immutable particle content. Speeds and forces use seconds; life and jitter use ticks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    pub count: u32,
    pub rate: f32,
    pub shape: Shape,
    pub life: f32,
    pub jitter: f32,
    pub speed: [f32; 2],
    pub spread: f32,
    pub gravity: [f32; 3],
    pub drag: f32,
    pub size: [f32; 2],
    pub size_curve: Curve,
    pub colour: [[u8; 4]; 2],
    pub colour_curve: Curve,
    pub spin: f32,
    pub stretch: f32,
    pub picture: Option<(u32, u32)>,
    pub additive: bool,
    pub world: bool,
}
/// One particle frame; the producer resolves its atlas or file bounds as for a sprite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    Cell(u16),
    Rect([u32; 4]),
    Picture { picture: Picture, frame: u32 },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FramedEffect {
    pub effect: crate::Effect,
    pub frames: &'static [Frame],
}
impl FramedEffect {
    /// Defines a framed particle effect without changing the cell-only content layout.
    pub const fn definition(self) -> crate::Definition {
        crate::Definition::Framed(self.effect, self.frames)
    }
}
const fn curve(tag: u32) -> Curve {
    match tag {
        0 => Curve::Linear,
        1 => Curve::EaseIn,
        2 => Curve::EaseOut,
        3 => Curve::EaseInOut,
        4 => Curve::Step,
        _ => panic!(),
    }
}
const fn from_fields(w: [u32; 32]) -> Effect {
    const fn f(x: u32) -> f32 {
        f32::from_bits(x)
    }
    Effect {
        count: w[0],
        rate: f(w[1]),
        shape: Shape {
            kind: w[2],
            extents: [f(w[3]), f(w[4]), f(w[5])],
        },
        life: f(w[6]),
        jitter: f(w[7]),
        speed: [f(w[8]), f(w[9])],
        spread: f(w[10]),
        gravity: [f(w[11]), f(w[12]), f(w[13])],
        drag: f(w[14]),
        size: [f(w[15]), f(w[16])],
        size_curve: curve(w[17]),
        colour: [w[18].to_le_bytes(), w[19].to_le_bytes()],
        colour_curve: curve(w[20]),
        spin: f(w[21]),
        stretch: f(w[22]),
        picture: if w[23] == 0 {
            None
        } else {
            Some((w[24], w[25]))
        },
        additive: w[26] != 0,
        world: w[27] != 0,
    }
}
impl Effect {
    pub const fn burst(count: u32) -> Self {
        let mut w = [0; 32];
        assert!(ct::fx_effect(count, 0, &mut w));
        from_fields(w)
    }
    pub const fn rate(rate: f32) -> Self {
        let mut w = [0; 32];
        assert!(ct::fx_effect(0, rate.to_bits(), &mut w));
        from_fields(w)
    }
    const fn edit(self, op: u32, x: u32, y: u32, z: u32) -> Self {
        let mut w = fields::fields(self);
        assert!(ct::fx_style_edit(&mut w, op, x, y, z));
        from_fields(w)
    }
    pub const fn life_ticks(self, x: f32) -> Self {
        self.edit(1, x.to_bits(), 0, 0)
    }
    pub const fn jitter(self, x: f32) -> Self {
        self.edit(2, x.to_bits(), 0, 0)
    }
    pub const fn spread(self, x: f32) -> Self {
        self.edit(3, x.to_bits(), 0, 0)
    }
    pub const fn gravity(self, x: [f32; 3]) -> Self {
        self.edit(4, x[0].to_bits(), x[1].to_bits(), x[2].to_bits())
    }
    pub const fn drag(self, x: f32) -> Self {
        self.edit(5, x.to_bits(), 0, 0)
    }
    pub const fn spin(self, x: f32) -> Self {
        self.edit(6, x.to_bits(), 0, 0)
    }
    pub const fn stretch(self, x: f32) -> Self {
        self.edit(7, x.to_bits(), 0, 0)
    }
    pub const fn size_curve(self, x: Curve) -> Self {
        self.edit(8, x as u32, 0, 0)
    }
    pub const fn colour_curve(self, x: Curve) -> Self {
        self.edit(9, x as u32, 0, 0)
    }
    pub const fn life(self, ticks: u32) -> Self {
        self.edit(10, ticks, 0, 0)
    }
    pub const fn speed(self, x: f32, y: f32) -> Self {
        self.edit(11, x.to_bits(), y.to_bits(), 0)
    }
    pub const fn size(self, x: f32, y: f32) -> Self {
        self.edit(12, x.to_bits(), y.to_bits(), 0)
    }
    pub const fn colour(self, x: [u8; 4], y: [u8; 4]) -> Self {
        self.edit(13, u32::from_le_bytes(x), u32::from_le_bytes(y), 0)
    }
    const fn shape(self, kind: u32, v: [f32; 3]) -> Self {
        let mut w = fields::fields(self);
        ct::fx_shape(&mut w, kind, v[0].to_bits(), v[1].to_bits(), v[2].to_bits());
        from_fields(w)
    }
    pub const fn sphere(self, r: f32) -> Self {
        self.shape(1, [r, 0., 0.])
    }
    pub const fn cone(self, r: f32, h: f32) -> Self {
        self.shape(2, [r, h, 0.])
    }
    pub const fn box_shape(self, v: [f32; 3]) -> Self {
        self.shape(3, v)
    }
    pub const fn picture(self, cell: u32, count: u32) -> Self {
        let mut w = fields::fields(self);
        ct::fx_picture(&mut w, cell, count);
        from_fields(w)
    }
    /// Selects explicit frames; empty sequences and invalid atlas cells are refused.
    pub const fn frames(self, frames: &'static [Frame]) -> FramedEffect {
        FramedEffect {
            effect: self,
            frames,
        }
    }
    pub const fn additive(self) -> Self {
        self.edit(14, 0, 0, 0)
    }
    pub const fn world(self) -> Self {
        self.edit(15, 0, 0, 0)
    }
    pub const fn definition(self) -> Definition {
        Definition::Particle(self)
    }
}
/// A bounded ribbon's content; its style's size keys are width keys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrailEffect {
    pub points: u32,
    pub style: Effect,
    pub spacing: f32,
    pub repeat: bool,
}
impl TrailEffect {
    pub const fn points(points: u32) -> Self {
        let mut w = [0; 32];
        ct::fx_trail_effect(points, &mut w);
        Self {
            points: w[29],
            style: from_fields(w),
            spacing: f32::from_bits(w[30]),
            repeat: w[31] != 0,
        }
    }
    pub const fn life(mut self, ticks: u32) -> Self {
        self.style = self.style.life(ticks);
        self
    }
    pub const fn width(mut self, from: f32, to: f32) -> Self {
        self.style = self.style.size(from, to);
        self
    }
    pub const fn colour(mut self, from: [u8; 4], to: [u8; 4]) -> Self {
        self.style = self.style.colour(from, to);
        self
    }
    const fn edit(self, op: u32, x: u32, y: u32) -> Self {
        let mut w = fields::raw(self.definition());
        assert!(ct::fx_style_edit(&mut w, op, x, y, 0));
        Self {
            points: w[29],
            style: from_fields(w),
            spacing: f32::from_bits(w[30]),
            repeat: w[31] != 0,
        }
    }
    pub const fn curve(self, x: Curve) -> Self {
        self.edit(16, x as u32, 0)
    }
    pub const fn picture(self, cell: u32, repeat: bool) -> Self {
        self.edit(17, cell, repeat as u32)
    }
    pub const fn additive(self) -> Self {
        self.edit(14, 0, 0)
    }
    pub const fn spacing(self, x: f32) -> Self {
        self.edit(18, x.to_bits(), 0)
    }
    pub const fn definition(self) -> Definition {
        Definition::Trail(self)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Definition {
    Particle(Effect),
    Trail(TrailEffect),
    Framed(Effect, &'static [Frame]),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Named {
    pub name: &'static str,
    pub definition: Definition,
}
impl Named {
    pub const fn new(name: &'static str, definition: Definition) -> Self {
        Self { name, definition }
    }
}
/// Declares handles and `EFFECTS`, in declaration order; no constructor registers it.
#[macro_export]
macro_rules! effects {
    (hz: $hz:expr; $($vis:vis $name:ident = $value:expr;)*) => {
        $crate::effects!(@ids [] $($vis $name = $value;)*);
        pub const EFFECTS: &$crate::Constants<{ <[&str]>::len(&[$(stringify!($name)),*]) }> =
            &match $crate::Constants::new(
                [$($crate::Named::new(stringify!($name), ($value).definition())),*], $hz,
            ) {
                Ok(content) => content,
                Err(refusal) => panic!("{}", refusal.fix),
            };
    };
    ($($vis:vis $name:ident = $value:expr;)*) => {
        $crate::effects!(@ids [] $($vis $name = $value;)*);
        pub const EFFECTS: &[$crate::Named] =
            &[$($crate::Named::new(stringify!($name), ($value).definition())),*];
    };
    (@ids [$($seen:ident),*]) => {};
    (@ids [$($seen:ident),*] $vis:vis $name:ident = $value:expr; $($rest:tt)*) => {
        $vis const $name: $crate::Id = {
            let index = <[&str]>::len(&[$(stringify!($seen)),*]);
            assert!(index <= u32::MAX as usize);
            $crate::Id(index as u32)
        };
        $crate::effects!(@ids [$($seen,)* $name] $($rest)*);
    };
}
/// Validated interval: `m` births spread over `q` steps. Period and offsets fit 24 bits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Compiled {
    pub name: &'static str,
    pub effect: Effect,
    pub hz: u32,
    pub q: u32,
    pub m: u32,
    pub slots: u32,
    pub period: u32,
    pub longest: u32,
    pub drawn_rate: f32,
}
impl Compiled {
    pub fn reach(&self, extent: f32) -> [f32; 3] {
        let e = fields::fields(self.effect);
        std::array::from_fn(|i| abi::fx_reach(&e, self.hz, extent, i as u32).unwrap())
    }
    pub fn payload(&self) -> [u8; 192] {
        let mut out = [0; 192];
        assert!(abi::fx_payload(
            &fields::fields(self.effect),
            &fields::metadata(self),
            &mut out
        )
        .unwrap());
        out
    }
}
const fn compiled(row: Named, w: [u32; 7]) -> Compiled {
    let mut raw = fields::raw(row.definition);
    assert!(ct::fx_materialize(&mut raw));
    from_words(row, w, raw)
}
fn runtime_compiled(row: Named, w: [u32; 7]) -> Compiled {
    let mut raw = fields::raw(row.definition);
    assert!(abi::fx_materialize(&mut raw).unwrap());
    from_words(row, w, raw)
}
const fn from_words(row: Named, w: [u32; 7], raw: [u32; 32]) -> Compiled {
    let effect = from_fields(raw);
    Compiled {
        name: row.name,
        effect,
        hz: w[4],
        q: w[0],
        m: w[1],
        slots: w[2],
        period: w[3],
        longest: w[5],
        drawn_rate: f32::from_bits(w[6]),
    }
}
const fn frame(f: Frame) -> (u32, u32) {
    match f {
        Frame::Cell(c) => (0, c as u32),
        Frame::Rect(_) => (1, 0),
        Frame::Picture { .. } => (2, 0),
    }
}
fn valid(row: Named, cells: u32) -> bool {
    if let Definition::Framed(_, frames) = row.definition {
        if !abi::fx_run_valid(frames.len() as u64).unwrap() {
            return false;
        }
        let tags = frames
            .iter()
            .map(|&f| {
                let (t, c) = frame(f);
                (t << 16) | c
            })
            .collect::<Vec<_>>();
        abi::fx_validate_frames(&tags, cells).unwrap()
    } else {
        true
    }
}
const fn declaration_valid(row: Named) -> bool {
    let mut valid = true;
    if let Definition::Framed(_, frames) = row.definition {
        valid = ct::fx_run_valid(frames.len() as u64);
        let mut i = 0;
        while valid && i < frames.len() {
            let (t, c) = frame(frames[i]);
            valid &= ct::fx_frame_valid(t, c, u32::MAX);
            i += 1;
        }
    }
    valid
}
const fn checked_row(row: Named, hz: u32) -> Result<Compiled, Refusal> {
    let valid = declaration_valid(row);
    let mut meta = [0; 7];
    match ct::fx_compile(&fields::raw(row.definition), hz, u32::MAX, valid, &mut meta) {
        0 => Ok(compiled(row, meta)),
        code => Err(error(code, row.name)),
    }
}
struct Store(Mutex<Session>);
impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FxStore")
    }
}
#[derive(Debug)]
pub struct Table {
    store: Option<Store>,
    rows: Cow<'static, [(Named, Compiled)]>,
    pub build: Build,
}
/// Game-wide history retention, independent of any effect's lifetime.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub restore_depth: u16,
}
impl Default for Build {
    fn default() -> Self {
        Self {
            restore_depth: u16::try_from(abi::fx_depth().unwrap()).unwrap(),
        }
    }
}
impl Table {
    /// Validates all content before any device resource is made. Atlas size is in cells.
    pub fn build(rows: &[Named], hz: u32, cells: u32) -> Result<Self, Refusal> {
        Self::build_with(rows, hz, cells, Build::default())
    }
    pub fn build_with(rows: &[Named], hz: u32, cells: u32, build: Build) -> Result<Self, Refusal> {
        u32::try_from(rows.len()).expect("FX table exceeds u32");
        let mut store = Session::new(1).unwrap();
        store.create(0).unwrap();
        let mut view = Vec::with_capacity(rows.len());
        for &row in rows {
            let mut meta = [0; 7];
            match store
                .append_row(
                    0,
                    &fields::raw(row.definition),
                    hz,
                    cells,
                    valid(row, cells),
                    &mut meta,
                )
                .unwrap()
            {
                0 => view.push((row, runtime_compiled(row, meta))),
                99 => panic!("cannot allocate FX row"),
                code => return Err(error(code, row.name)),
            }
        }
        Ok(Self {
            store: Some(Store(Mutex::new(store))),
            rows: Cow::Owned(view),
            build,
        })
    }
    /// The checked rows in declaration order.
    pub fn rows(&self) -> &[(Named, Compiled)] {
        &self.rows
    }
    /// Allocates a particle history using the game's declared restore depth.
    pub fn ring(&self, id: Id) -> Result<crate::Ring, Refusal> {
        Ok(crate::Ring::with_depth(
            self.effect(id)?.longest,
            self.build.restore_depth,
        ))
    }
    /// Allocates a trail history using the same game-wide restore depth.
    pub fn trail_points(&self, id: Id) -> Result<crate::TrailPoints, Refusal> {
        Ok(crate::TrailPoints::with_depth(
            *self.trail(id)?,
            self.build.restore_depth,
        ))
    }
    fn get(&self, id: Id, trail: bool) -> Result<&(Named, Compiled), Refusal> {
        let found = match &self.store {
            Some(store) => store.0.lock().unwrap().lookup(0, id.0, trail).unwrap(),
            None => {
                let kind = self
                    .rows
                    .get(id.0 as usize)
                    .map(|r| fields::raw(r.0.definition)[28])
                    .unwrap_or_default();
                abi::fx_lookup(
                    id.0,
                    u32::try_from(self.rows.len()).expect("FX span exceeds u32"),
                    kind,
                    trail,
                )
                .unwrap()
            }
        };
        if found {
            Ok(&self.rows[id.0 as usize])
        } else {
            Err(error(if trail { 16 } else { 15 }, "table"))
        }
    }
    pub fn effect(&self, id: Id) -> Result<&Compiled, Refusal> {
        Ok(&self.get(id, false)?.1)
    }
    pub fn trail(&self, id: Id) -> Result<&TrailEffect, Refusal> {
        let Definition::Trail(t) = &self.get(id, true)?.0.definition else {
            unreachable!()
        };
        Ok(t)
    }
    pub fn pack_regions(
        &self,
        payloads: &mut Vec<[u8; 48]>,
        mut resolve: impl FnMut(Frame) -> [u8; 48],
    ) {
        let runs: Vec<_> = self
            .rows
            .iter()
            .map(|(r, _)| match r.definition {
                Definition::Framed(_, frames) => {
                    u32::try_from(frames.len()).expect("FX span exceeds u32")
                }
                _ => 0,
            })
            .collect();
        let mut cursor = [0; 3];
        loop {
            let n = u32::try_from(payloads.len()).expect("FX span exceeds u32");
            match abi::fx_request(&runs, n, &mut cursor, payloads.as_flattened_mut()).unwrap() {
                0 => return,
                1 => {
                    let Definition::Framed(_, frames) = self.rows[cursor[0] as usize].0.definition
                    else {
                        unreachable!()
                    };
                    let answer = resolve(frames[cursor[1] as usize]);
                    let mut record = [0; 48];
                    assert!(abi::fx_complete(&mut cursor, n, &answer, &mut record).unwrap());
                    payloads.push(record);
                }
                _ => panic!("invalid region buffer"),
            }
        }
    }
}
/// Content checked and packed together at its declared tick rate.
///
/// Cached rows and payloads cannot be supplied independently.
/// ```compile_fail
/// use exact_game_fx::{Constants, Effect, Named};
/// const ROW: Named = Named::new("burst", Effect::burst(1).definition());
/// let broken = Constants { named: [ROW], rows: [(ROW, ROW.checked(60))], packed: [[0; 192]] };
/// ```
#[derive(Debug)]
pub struct Constants<const N: usize> {
    named: [Named; N],
    rows: [(Named, Compiled); N],
    packed: [[u8; 192]; N],
    regions: bool,
}
impl<const N: usize> Constants<N> {
    /// Checks every definition and packs its payload; refuses invalid content or tick rate.
    pub const fn new(named: [Named; N], hz: u32) -> Result<Self, Refusal> {
        const EMPTY: Named = Named::new("", Effect::burst(1).definition());
        assert!(N <= u32::MAX as usize);
        let mut rows = [(EMPTY, EMPTY.checked(1)); N];
        let mut packed = [[0; 192]; N];
        let mut cursor = [0; 2];
        while (cursor[0] as usize) < N {
            let at = cursor[0] as usize;
            let row = named[at];
            let mut meta = [0; 7];
            let code = ct::fx_stage(
                &fields::raw(row.definition),
                hz,
                u32::MAX,
                declaration_valid(row),
                false,
                0,
                &mut cursor,
                &mut meta,
                &mut packed[at],
            );
            if code != 0 {
                return Err(error(code, row.name));
            }
            rows[at] = (row, compiled(row, meta));
        }
        let regions = cursor[1] != 0;
        Ok(Self {
            named,
            rows,
            packed,
            regions,
        })
    }
}
impl<const N: usize> std::ops::Deref for Constants<N> {
    type Target = [Named];
    fn deref(&self) -> &Self::Target {
        &self.named
    }
}
impl Named {
    /// Compiles a constant row; panics with its remedy when the definition is invalid.
    pub const fn checked(self, hz: u32) -> Compiled {
        match checked_row(self, hz) {
            Ok(c) => c,
            Err(r) => panic!("{}", r.fix),
        }
    }
}
/// A checked table and the payloads compiled from exactly its rows.
/// ```compile_fail
/// use exact_game_fx::{Prepared, Table};
/// let broken = Prepared { table: Table::build(&[], 60, 1).unwrap(), packed: vec![] };
/// ```
#[derive(Debug)]
pub struct Prepared {
    table: Table,
    packed: Vec<[u8; 192]>,
}
impl Prepared {
    /// Transfers the checked table and its corresponding payloads to a producer.
    pub fn into_parts(self) -> (Table, Vec<[u8; 192]>) {
        (self.table, self.packed)
    }
}
/// Supplies checked content and its effect payloads; constant sources run no compiler.
pub trait Content {
    /// Whether this content needs explicit region resolution.
    fn regions(&self) -> bool;
    /// Refuses invalid content, atlas bounds or an incompatible installation tick rate.
    fn compile(self, hz: u32, cells: u32) -> Result<Prepared, Refusal>;
}
impl Content for &[Named] {
    fn regions(&self) -> bool {
        let kinds = self
            .iter()
            .map(|r| fields::raw(r.definition)[28])
            .collect::<Vec<_>>();
        abi::fx_regions(&kinds).unwrap()
    }
    fn compile(self, hz: u32, cells: u32) -> Result<Prepared, Refusal> {
        let table = Table::build(self, hz, cells)?;
        let packed = table.rows.iter().map(|(_, c)| c.payload()).collect();
        Ok(Prepared { table, packed })
    }
}
impl<const N: usize> Content for &[Named; N] {
    fn regions(&self) -> bool {
        self.as_slice().regions()
    }
    fn compile(self, hz: u32, cells: u32) -> Result<Prepared, Refusal> {
        self.as_slice().compile(hz, cells)
    }
}
impl<const N: usize> Content for &'static Constants<N> {
    fn regions(&self) -> bool {
        self.regions
    }
    fn compile(self, hz: u32, cells: u32) -> Result<Prepared, Refusal> {
        let mut cursor = [0; 2];
        while (cursor[0] as usize) < N {
            let (row, c) = &self.rows[cursor[0] as usize];
            let code = abi::fx_stage(
                &fields::raw(row.definition),
                hz,
                cells,
                valid(*row, cells),
                true,
                c.hz,
                &mut cursor,
                &mut [],
                &mut [],
            )
            .unwrap();
            if code != 0 {
                let mut r = error(code, row.name);
                if code == 14 {
                    r.rates = Some((std::num::NonZeroU32::new(c.hz).unwrap(), hz));
                }
                return Err(r);
            }
        }
        Ok(Prepared {
            table: Table {
                store: None,
                rows: Cow::Borrowed(&self.rows),
                build: Build::default(),
            },
            packed: self.packed.to_vec(),
        })
    }
}
