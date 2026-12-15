#[path = "picture_wait_wasm.rs"]
mod reference;
mod k {
    include!(env!("TILES_ABI"));
}
use exact_game_asset::{Arrival, Shelf, Texture};
use exact_game_core::{math::Pose, *};
use exact_game_render_core::Renderer;
use exact_game_tiles::{Cell, Layer, TileLayer, Tiles};
struct Stage;
impl Game for Stage {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(exact_game_tiles::list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(_: &Read, p: &mut Present, _: &Settings) {
        p.global(|out| {
            let mut layer = Layer::default();
            layer.set([0, 0], Cell { tile: 1, flags: 0 });
            out.instance("picture").look(TileLayer::new(&layer));
        });
    }
    fn view(_: &Read, v: &mut ViewTick) {
        v.camera(Camera::new(Pose::IDENTITY, Lens::orthographic(4.)));
    }
}
fn execute<const WAIT: bool>() -> u32 {
    let mut bytes = vec![0; 64];
    let n = k::gt_pixels(&mut bytes).unwrap();
    bytes.truncate(n as usize);
    let digest = k::ga_hash(&bytes).unwrap();
    let mut cat = vec![0; 92];
    assert_eq!(k::gt_catalogue(&bytes, &mut cat).unwrap(), 92);
    let shelf = Shelf::default();
    let mut arrival = Arrival::begin(&shelf, cat, 4096).unwrap();
    let mut r = Renderer::new(Default::default(), 1, 1);
    r.add(Tiles::of_with::<WAIT>(&shelf, Texture(10)));
    let mut sim = Sim::new::<Stage>((), 1, Identity::default()).unwrap();
    let mut view = View::new(
        ViewId(0),
        Size {
            width: 32.,
            height: 32.,
        },
        1.,
    );
    sim.present(&Settings::default());
    sim.view(&mut view, &Settings::default());
    let mut completed = 0;
    loop {
        completed = k::gt_arrival(WAIT, completed, true).unwrap();
        match completed {
            1 | 4 => r.sync(&sim, &[&view]),
            2 => {
                arrival.record(digest, std::mem::take(&mut bytes)).unwrap();
            }
            3 => {
                arrival
                    .step(&mut |target, rect, pixels| {
                        exact_game_2d::write_rows(&mut r, target, rect, pixels)
                    })
                    .unwrap();
            }
            5 => {
                let report = r.report(&sim, &view, 1.);
                return k::gt_arrived(&report.seen[0].placed.tint, report.seen.len() as u32)
                    .unwrap();
            }
            _ => panic!("invalid request"),
        }
    }
}
fn main() {
    let expected = reference::picture_arrived();
    assert_eq!(expected, 1);
    assert_eq!(execute::<true>(), expected);
    assert_eq!(execute::<false>(), expected);
    println!("arrival modes passed 2");
}
