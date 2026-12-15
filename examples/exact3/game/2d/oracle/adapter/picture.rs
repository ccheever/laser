use crate::k;
use exact_game_2d::{Sprite, Sprites};
use exact_game_asset::{
    catalogue, record, Arrival, Cells, Entry, Kind, Picture, Place, Sampling, Shelf, START,
};
use exact_game_core::{
    math::{Pose, Vec2},
    *,
};
use exact_game_render_core::Renderer;

fn spec() -> ([u32; 11], [u8; 16], [u8; 7]) {
    let (mut s, mut rgba, mut name) = ([0; 11], [0; 16], [0; 7]);
    assert!(k::g2_picture_page(&mut s, &mut rgba, &mut name).unwrap());
    (s, rgba, name)
}
struct Stage;
impl Game for Stage {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(exact_game_2d::list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn present(_: &Read, p: &mut Present, _: &Settings) {
        let (s, _, name) = spec();
        let side = f32::from_bits(s[1]);
        p.global(|out| {
            out.instance(std::str::from_utf8(&name).unwrap())
                .look(Sprite::of(Picture(s[0].into())).size(Vec2::new(side, side)));
        });
    }
    fn view(_: &Read, v: &mut ViewTick) {
        v.camera(Camera::new(
            Pose::IDENTITY,
            Lens::orthographic(f32::from_bits(spec().0[2])),
        ));
    }
}
pub fn run() -> u32 {
    let (s, rgba, _) = spec();
    let size = [s[3]; 2];
    let bytes = record::write_picture(
        size,
        Sampling::Nearest,
        s[7] as u8,
        record::Cut::Grid {
            cols: s[4],
            rows: s[4],
        },
        &rgba,
    );
    let mut hash = data::Hasher::new();
    hash.bytes(&bytes);
    let digest = hash.finish();
    let entry = Entry {
        handle: s[0].into(),
        digest,
        group: START,
        bytes: u32::try_from(bytes.len()).expect("record length exceeds u32"),
        kind: Kind::Picture,
        place: Place::Nearest,
        sampling: Sampling::Nearest,
        border: s[7],
        layer: s[7],
        origin: [s[7]; 2],
        size,
        cells: Cells::Grid([s[4]; 2]),
        keepers: s[7],
    };
    let shelf = Shelf::default();
    let mut arrival = Arrival::begin(
        &shelf,
        catalogue::write(s[10], [s[4], s[7]], &[entry], &[]),
        s[5],
    )
    .unwrap();
    let mut renderer = Renderer::new(Default::default(), s[8], s[8].into());
    renderer.add(Sprites::without_atlas().pictures_with::<{ cfg!(exact_picture_wait) }>(&shelf));
    let mut sim = Sim::new::<Stage>((), s[8].into(), Identity::default()).unwrap();
    let span = f32::from_bits(s[6]);
    let mut view = View::new(
        ViewId(s[7].into()),
        Size {
            width: span,
            height: span,
        },
        f32::from_bits(s[1]),
    );
    let mut bytes = Some(bytes);
    let (mut op, mut result, mut ok) = (0, 0, true);
    loop {
        op = k::g2_picture_next(cfg!(exact_picture_wait), op, ok).unwrap();
        match op {
            1 => {
                sim.present(&Settings::default());
            }
            2 => {
                sim.view(&mut view, &Settings::default());
            }
            3 | 6 => renderer.sync(&sim, &[&view]),
            4 => ok = arrival.record(digest, bytes.take().unwrap()).is_ok(),
            5 => {
                ok = arrival
                    .step(&mut |target, rect, bytes| {
                        exact_game_2d::write_rows(&mut renderer, target, rect, bytes)
                    })
                    .is_ok()
            }
            7 => {
                let report = renderer.report(&sim, &view, f32::from_bits(s[1]));
                result = k::g2_picture_result(
                    u32::try_from(report.seen.len()).expect("seen count exceeds u32"),
                    u32::from_le_bytes(report.seen[0].placed.tint),
                )
                .unwrap();
                ok = result != 0;
            }
            8 => return result,
            _ => panic!("picture request failed"),
        }
    }
}
