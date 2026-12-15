#[path = "picture_wait_wasm.rs"]
mod reference;
mod k {
    include!(env!("TILES_ABI"));
}
use exact_game_asset::{Arrival, Shelf, Texture};
use exact_game_core::{math::Pose, *};
use exact_game_render_core::Renderer;
use exact_game_tiles::{Cell, Layer, TileLayer, Tiles};
fn stage() -> ([u32; 15], [u8; 7]) {
    let mut words = [0; 15];
    let mut name = [0; 7];
    assert_eq!(
        k::gt_stage(&mut words, &mut name).unwrap(),
        name.len() as u32
    );
    (words, name)
}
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
            let (w, name) = stage();
            layer.set(
                [w[0] as i32, w[1] as i32],
                Cell {
                    tile: w[2] as u16,
                    flags: w[3] as u8,
                },
            );
            out.instance(std::str::from_utf8(&name).unwrap())
                .look(TileLayer::new(&layer));
        });
    }
    fn view(_: &Read, v: &mut ViewTick) {
        v.camera(Camera::new(
            Pose::IDENTITY,
            Lens::orthographic(f32::from_bits(stage().0[4])),
        ));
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
    let (w, _) = stage();
    let (mut arrival, mut r, mut sim, mut view): (
        Option<Arrival>,
        Option<Renderer>,
        Option<Sim>,
        Option<View>,
    ) = (None, None, None, None);
    let mut phase = 0;
    let mut ok = true;
    loop {
        phase = k::gt_start(phase, ok).unwrap();
        match phase {
            1 => {
                arrival = Arrival::begin(&shelf, std::mem::take(&mut cat), w[6]).ok();
                ok = arrival.is_some();
            }
            2 => {
                let mut renderer = Renderer::new(Default::default(), w[7], w[8].into());
                renderer.add(Tiles::of_with::<WAIT>(&shelf, Texture(w[5].into())));
                r = Some(renderer);
            }
            3 => {
                sim = Sim::new::<Stage>((), w[9].into(), Identity::default()).ok();
                ok = sim.is_some();
            }
            4 => {
                view = Some(View::new(
                    ViewId(w[10]),
                    Size {
                        width: f32::from_bits(w[11]),
                        height: f32::from_bits(w[12]),
                    },
                    f32::from_bits(w[13]),
                ))
            }
            5 => {
                sim.as_mut().unwrap().present(&Settings::default());
            }
            6 => {
                sim.as_mut()
                    .unwrap()
                    .view(view.as_mut().unwrap(), &Settings::default());
            }
            7 => break,
            _ => panic!("stage setup failed"),
        }
    }
    let (mut arrival, mut r, sim, view) =
        (arrival.unwrap(), r.unwrap(), sim.unwrap(), view.unwrap());
    let mut completed = 0;
    loop {
        completed = k::gt_arrival(WAIT, completed, ok).unwrap();
        match completed {
            1 | 4 => r.sync(&sim, &[&view]),
            2 => {
                ok = arrival.record(digest, std::mem::take(&mut bytes)).is_ok();
            }
            3 => {
                ok = arrival
                    .step(&mut |target, rect, pixels| {
                        exact_game_2d::write_rows(&mut r, target, rect, pixels)
                    })
                    .is_ok();
            }
            5 => {
                let report = r.report(&sim, &view, f32::from_bits(w[14]));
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
