use crate::{k, Layer};
use exact_game_2d::{Atlas, Blend, Order, Sprite, Sprites};
use exact_game_core::{math::Vec2, Owner, ViewId};
use exact_game_render_core::{
    Changes, Pass, PayloadId, Producer, Records, Registrar, Reported, Role, Seen, ViewMath,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[derive(Clone, PartialEq)]
pub struct TileLayer {
    pub cells: Layer,
    pub layer: i16,
    pub order: Order,
    pub blend: Blend,
}
fn blend(n: i32) -> Blend {
    match n {
        0 => Blend::Opaque,
        1 => Blend::Alpha,
        2 => Blend::Add,
        _ => unreachable!(),
    }
}
fn order(tag: i32, value: i32) -> Order {
    if tag == 0 {
        Order::Key(value)
    } else {
        Order::Y
    }
}
impl TileLayer {
    pub fn new(cells: &Layer) -> Self {
        let mut s = [0; 4];
        assert!(k::gt_style(&mut s).unwrap());
        Self {
            cells: cells.clone(),
            layer: s[0] as i16,
            order: order(s[1], s[2]),
            blend: blend(s[3]),
        }
    }
    fn style(&self) -> [i32; 4] {
        let (tag, key) = match self.order {
            Order::Key(v) => (0, v),
            Order::Y => (1, 0),
            _ => unreachable!(),
        };
        [self.layer as i32, tag, key, self.blend as i32]
    }
}
pub trait TileLook: exact_game_core::Look {
    fn tiles(&self) -> &TileLayer;
}
impl TileLook for TileLayer {
    fn tiles(&self) -> &TileLayer {
        self
    }
}
#[derive(Clone, Default)]
pub struct ReportIndex(Rc<RefCell<Vec<u64>>>);
impl ReportIndex {
    fn bind(&self, p: PayloadId, value: Option<[i32; 2]>) {
        let [r, s, t] = p.tile_words();
        let [x, y] = value.unwrap_or_default();
        let mut words = self.0.borrow_mut();
        let used = u32::try_from(words.len()).unwrap();
        loop {
            let n = k::gt_bind(&mut words, used, r, s, t, x, y, value.is_none()).unwrap();
            if n == -1 {
                words.resize(used as usize + 4, 0);
                continue;
            }
            words.truncate(usize::try_from(n).unwrap());
            return;
        }
    }
    fn lookup(&self, p: PayloadId) -> Option<[i32; 2]> {
        let [r, s, t] = p.tile_words();
        let v = k::gt_payload(&self.0.borrow(), r, s, t).unwrap();
        let x = (v >> 32) as i32;
        (x != i32::MIN).then_some([x, v as i32])
    }
}
#[derive(Default)]
struct Scopes {
    lengths: [u32; 4],
    words: Vec<u64>,
    bytes: Vec<u8>,
}
impl Scopes {
    fn request(
        &mut self,
        op: u32,
        flags: u32,
        view: Option<ViewId>,
        owner: &Owner,
    ) -> Option<usize> {
        let (kind, a, b, key) = match owner {
            Owner::Entity(e) => (0, e.index, e.generation, &[][..]),
            Owner::Instance { scope, key } => (1, scope.0, scope.1, key.as_ref()),
        };
        loop {
            let code = k::gt_scope(
                op,
                flags,
                view.map_or(1 << 32, |v| u64::from(v.0)),
                kind,
                a,
                b,
                key,
                &mut self.words,
                &mut self.bytes,
                &mut self.lengths,
            )
            .unwrap();
            match code {
                -2 => {
                    self.words.resize(self.lengths[2] as usize, 0);
                    self.bytes.resize(self.lengths[3] as usize, 0);
                }
                -1 => return None,
                _ => return Some(usize::try_from(code).unwrap()),
            }
        }
    }
}
struct Cache {
    look: TileLayer,
    slots: Vec<i32>,
}
pub struct Tiles {
    pub(crate) sprites: Sprites,
    index: ReportIndex,
    layers: Vec<Cache>,
    scopes: Scopes,
    work: Rc<Cell<u64>>,
    pub(crate) flags: u32,
}
impl Tiles {
    pub fn new(atlas: Atlas) -> Self {
        Self::from_sprites(Sprites::new(atlas))
    }
    pub(crate) fn from_sprites(sprites: Sprites) -> Self {
        Self {
            sprites,
            index: Default::default(),
            layers: Vec::new(),
            scopes: Default::default(),
            work: Default::default(),
            flags: 0,
        }
    }
    pub fn report_index(&self) -> ReportIndex {
        self.index.clone()
    }
    pub(crate) fn register_look<L: TileLook>(&mut self, out: &mut Registrar<'_>) {
        if k::gt_policy(self.flags).unwrap() & 2 == 0 {
            self.sprites.register_for::<L>(out, "tiles")
        } else {
            self.sprites.register_cutout_for::<L>(out, "tiles")
        }
    }
    pub(crate) fn sync_look<L: TileLook>(
        &mut self,
        c: &Changes<'_>,
        out: &mut Records<'_>,
        kept: [u64; 2],
    ) {
        let mut completed = 0;
        loop {
            completed = k::gt_sync(kept[1], self.flags, completed, true).unwrap();
            match completed {
                0 => return,
                1 => self.chunks::<L>(c, out, None),
                2 => self.chunks::<L>(c, out, Some(kept[0])),
                3 => self.sprites.sync_pictures(out),
                _ => unreachable!(),
            }
        }
    }
    fn chunks<L: TileLook>(
        &mut self,
        c: &Changes<'_>,
        out: &mut Records<'_>,
        picture: Option<u64>,
    ) {
        for (owner, look) in c.of::<L>() {
            let look = look.map(L::tiles);
            let view = out.view();
            let old = self
                .scopes
                .request(0, self.flags, view, owner)
                .map(|id| &self.layers[id]);
            let rows = look.map_or(&[][..], |l| l.cells.rows());
            let before = old.map_or(&[][..], |l| l.look.cells.rows());
            let prior = old.map(|l| l.look.style());
            let style = look.map(TileLayer::style);
            let style = style.as_ref().map_or(&[][..], |s| s.as_slice());
            let prior = prior.as_ref().map_or(&[][..], |s| s.as_slice());
            let mut slots = old.map_or_else(|| vec![0; 4099], |o| o.slots.clone());
            let mut keys = vec![0; 2 * (rows.len() / 66 + before.len() / 66 + 1024)];
            let n = k::gt_dirty(rows, before, style, prior, &slots, self.flags, &mut keys).unwrap();
            assert!(n >= 0);
            keys.truncate(n as usize * 2);
            match k::gt_preflight(rows, &keys, &slots, self.flags).unwrap() {
                0 => (),
                406 => panic!("E0406"),
                _ => unreachable!(),
            }
            let mut events = vec![0; 4 * (n as usize).max(1024)];
            let count = k::gt_plan(
                rows,
                &keys,
                self.flags,
                look.is_none(),
                &mut slots,
                &mut events,
            )
            .unwrap();
            assert!(count >= 0);
            for event in events[..4 * count as usize].chunks_exact(4) {
                let mut cmds = [0; 512];
                assert!(k::gt_sprites(rows, event, style, self.flags, &mut cmds).unwrap());
                for cmd in cmds.chunks_exact(8) {
                    let part = cmd[0] as u32;
                    let sprite = (cmd[1] >= 0).then(|| {
                        let size = Vec2::splat(1.);
                        let s = if let Some(texture) = picture {
                            Sprite::of(exact_game_asset::Picture(texture))
                                .frame(cmd[1] as u32)
                                .size(size)
                        } else {
                            Sprite::cell(cmd[1] as u16, size)
                        };
                        s.layer(cmd[6] as i16)
                            .order(order(style[1], cmd[7]))
                            .blend(blend(cmd[5]))
                            .flip([cmd[4] & 4 != 0, cmd[4] & 8 != 0])
                    });
                    let offset =
                        Vec2::new(f32::from_bits(cmd[2] as u32), f32::from_bits(cmd[3] as u32));
                    if let Some(payload) = out.record(owner, part).and_then(|r| r.payload) {
                        self.index.bind(payload, None);
                    }
                    let y = if event[3] == 0 {
                        c.translation(owner).y
                    } else {
                        0.
                    };
                    if let Some(p) =
                        self.sprites
                            .sprite_part(out, owner, part, sprite.as_ref(), offset, y, 0)
                    {
                        self.index.bind(p, Some([event[1], event[2]]));
                    }
                }
            }
            self.work
                .set(k::gt_work(self.work.get(), count as u32, look.is_none()).unwrap());
            if let Some(look) = look {
                let id = self.scopes.request(1, self.flags, view, owner).unwrap();
                let next = Cache {
                    look: look.clone(),
                    slots,
                };
                if id == self.layers.len() {
                    self.layers.push(next);
                } else {
                    self.layers[id] = next;
                }
            } else if let Some(id) = self.scopes.request(2, self.flags, view, owner) {
                self.layers.remove(id);
            }
        }
    }
}
#[cfg(debug_assertions)]
impl Tiles {
    pub fn seed_forget_removed(&mut self) {
        self.flags |= 2
    }
    pub fn seed_ignore_alpha(&mut self) {
        self.flags |= 16
    }
    pub fn seed_ignore_blend(&mut self) {
        self.flags |= 32
    }
    pub fn seed_layer_depth(&mut self, s: exact_game_2d::LayerDepthSeed) {
        self.sprites.seed_layer_depth(s)
    }
    pub fn seed_unscoped(&mut self) {
        self.flags |= 4
    }
    pub fn seed_retain_slots(&mut self) {
        self.flags |= 8
    }
    pub fn seed_rebuild_all(&mut self) {
        self.flags |= 1
    }
    pub fn counter(&self) -> Rc<Cell<u64>> {
        self.work.clone()
    }
}
impl Producer for Tiles {
    fn register(&mut self, o: &mut Registrar<'_>) {
        self.register_look::<TileLayer>(o)
    }
    fn sync(&mut self, c: &Changes<'_>, o: &mut Records<'_>) {
        self.sync_look::<TileLayer>(c, o, [0; 2])
    }
    fn draw(&self, r: Role, p: &mut Pass<'_>) {
        self.sprites.draw(r, p)
    }
    fn report(&self, v: &ViewMath, o: &mut Reported<'_>) {
        self.sprites.report(v, o)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ChunkReport {
    pub owner: Owner,
    pub chunk: [i32; 2],
    pub rect: [f32; 4],
    pub tiles: u32,
}
pub fn chunk_report(seen: &[Seen], index: &ReportIndex) -> Vec<ChunkReport> {
    let mut groups = vec![0; seen.len() * 8];
    let mut n = 0;
    let mut directory = Scopes::default();
    let mut owners = Vec::new();
    for s in seen {
        let id = directory.request(1, 0, None, &s.owner).unwrap();
        if id == owners.len() {
            owners.push(&s.owner);
        }
        let key = s.record.payload.and_then(|p| index.lookup(p));
        let [x, y] = key.unwrap_or_default();
        n = k::gt_report(
            s.producer.as_bytes(),
            key.is_some(),
            id as i32,
            x,
            y,
            &s.placed.rect,
            &mut groups,
            n,
        )
        .unwrap();
    }
    groups[..8 * n as usize]
        .chunks_exact(8)
        .map(|g| ChunkReport {
            owner: owners[g[0] as usize].clone(),
            chunk: [g[1], g[2]],
            tiles: g[3] as u32,
            rect: std::array::from_fn(|i| f32::from_bits(g[4 + i] as u32)),
        })
        .collect()
}
