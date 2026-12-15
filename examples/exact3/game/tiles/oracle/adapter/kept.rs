use crate::{k, TileLayer, TileLook, Tiles};
use exact_game_asset::{Shelf, Texture};
use exact_game_render_core::{
    Changes, Pass, Producer, Records, Registrar, Reported, Role, ViewMath,
};
use std::marker::PhantomData;
pub struct PictureTiles<L: TileLook = TileLayer> {
    tiles: Tiles,
    kept: [u64; 2],
    look: PhantomData<L>,
}
impl Tiles {
    pub fn of(s: &Shelf, t: Texture) -> PictureTiles {
        Self::of_with::<true>(s, t)
    }
    pub fn of_with<const WAIT: bool>(s: &Shelf, t: Texture) -> PictureTiles {
        let mut kept = [0; 2];
        assert!(k::gt_kept(t.0, WAIT, &mut kept).unwrap());
        let texture = Texture(kept[0]);
        let sprites = match kept[1] {
            1 => exact_game_2d::Sprites::kept_with::<false>(s, texture),
            2 => exact_game_2d::Sprites::kept_with::<true>(s, texture),
            _ => unreachable!(),
        };
        PictureTiles {
            tiles: Self::from_sprites(sprites),
            kept,
            look: PhantomData,
        }
    }
}
impl<L: TileLook> PictureTiles<L> {
    pub fn drawing<M: TileLook>(self) -> PictureTiles<M> {
        PictureTiles {
            tiles: self.tiles,
            kept: self.kept,
            look: PhantomData,
        }
    }
    pub fn tiles(&mut self) -> &mut Tiles {
        &mut self.tiles
    }
    #[cfg(debug_assertions)]
    pub fn seed_picture_scan(&self) {
        self.tiles.sprites.seed_picture_scan()
    }
    #[cfg(debug_assertions)]
    pub fn picture_work(&self) -> std::rc::Rc<std::cell::Cell<u64>> {
        self.tiles.sprites.picture_work()
    }
    #[cfg(debug_assertions)]
    pub fn seed_cells_unchecked(&mut self) {
        self.tiles.flags = k::gt_unchecked(self.tiles.flags).unwrap()
    }
}
impl<L: TileLook> Producer for PictureTiles<L> {
    fn register(&mut self, o: &mut Registrar<'_>) {
        self.tiles.register_look::<L>(o)
    }
    fn sync(&mut self, c: &Changes<'_>, o: &mut Records<'_>) {
        self.tiles.sync_look::<L>(c, o, self.kept)
    }
    fn draw(&self, r: Role, p: &mut Pass<'_>) {
        self.tiles.draw(r, p)
    }
    fn report(&self, v: &ViewMath, o: &mut Reported<'_>) {
        self.tiles.report(v, o)
    }
    fn forget_view(&mut self, v: exact_game_core::ViewId) {
        self.tiles.sprites.forget_view(v)
    }
    fn layer(&mut self, b: u32, l: u32) -> &mut [u8] {
        self.tiles.sprites.layer(b, l)
    }
}
