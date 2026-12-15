use exact_game_3d::ModelAssets;
use exact_game_asset::{
    catalogue, model_picture::Encoding, Cells, Entry, Kind, Place, Sampling, Shelf,
};
use exact_gpu_device::{Capabilities, Format};
include!("pool.rs");
#[path = "setup.rs"]
mod setup;
fn picture(handle: u64, digest: u64, layer: u32, border: u32, side: u32, enc: Encoding) -> Entry {
    Entry {
        handle,
        digest,
        group: 0,
        bytes: 16 + enc.chain_bytes(side) as u32,
        kind: Kind::ModelPicture,
        place: Place::Unplaced,
        sampling: Sampling::Linear,
        border,
        layer,
        origin: [0; 2],
        size: [side; 2],
        cells: Cells::Grid([side.trailing_zeros() + 1, 1]),
        keepers: enc as u32,
    }
}
fn model(handle: u64, parts: u32, vertices: u32) -> Entry {
    Entry {
        handle,
        digest: 3,
        group: 0,
        bytes: 40 + vertices * 36 + 36 * 4 + parts * 48 + 96,
        kind: Kind::Model,
        place: Place::Unplaced,
        sampling: Sampling::Nearest,
        border: 0,
        layer: 0,
        origin: [0; 2],
        size: [vertices, 36],
        cells: Cells::Grid([parts, 1]),
        keepers: 0,
    }
}
pub fn harvest() {
    use Encoding::*;
    let mut shapes = Vec::new();
    let mut cats = Vec::new();
    let caps = [
        Capabilities::default(),
        Capabilities::TEXTURE_COMPRESSION_ASTC,
        Capabilities::TEXTURE_COMPRESSION_BC,
    ];
    let mut case = |cat: Vec<u8>, cap: usize| {
        let r = std::panic::catch_unwind(|| {
            ModelAssets::with_capabilities(Shelf::default(), &cat, caps[cap])
        });
        let status = match r {
            Ok(Ok(_)) => 0,
            Ok(Err(e)) => e.code()[1..].parse::<u32>().unwrap(),
            Err(msg) => {
                assert!(msg.downcast_ref::<String>().unwrap().contains("M-layer"));
                2
            }
        };
        for v in [cat.len() as u32, cap as u32, status] {
            cats.extend(v.to_le_bytes());
        }
        cats.extend(cat);
    };
    for layer in [u32::MAX, 256, 4095, 255] {
        case(setup::input(layer), 0);
    }
    for enc in [Rgba8, Astc4x4, Astc8x8, Bc7] {
        for i in 0..6 {
            let border = u32::from(i < 3);
            let side = 256 << (i % 3);
            let e = picture(1, 3, 0, border, side, enc);
            assert_eq!(pool(&e), i);
            for n in [0, 1, 256] {
                let (width, layers, bytes) = pool_shape(i, n, enc);
                let format = pool_format(enc, i < 3) as u32;
                let white = white_block(enc);
                for v in [
                    i as u32,
                    enc as u32,
                    n,
                    width,
                    layers,
                    bytes,
                    format,
                    white.len() as u32,
                ] {
                    shapes.extend(v.to_le_bytes());
                }
                let mut row = [0; 16];
                row[..white.len()].copy_from_slice(white);
                shapes.extend(row);
            }
            for cap in 0..3 {
                case(catalogue::write(256, [0; 2], &[e], &[]), cap);
            }
        }
    }
    let p = |id, d, l| picture(id, d, l, 1, 256, Rgba8);
    for rows in [
        vec![],
        vec![model(2, 3, 24), p(3, 8, 1), model(9, 5, 48)],
        vec![p(1, 10, 0), p(2, 10, 0), p(3, 11, 1)],
        vec![p(1, 10, 0), p(2, 11, 0)],
        vec![p(1, 10, 0), picture(2, 11, 1, 1, 256, Astc4x4)],
        vec![picture(1, 4, 255, 0, 1024, Rgba8)],
        vec![model(1, 256, 24)],
        (1..=5).map(|i| model(i, 2, 3_700_000)).collect(),
    ] {
        case(catalogue::write(256, [0; 2], &rows, &[]), 0);
    }
    case(Vec::new(), 0);
    let mut damaged = setup::input(0);
    damaged[0] ^= 1;
    case(damaged, 0);
    // 512 MiB including one 256-square picture and five white blocks.
    // Only the catalogue is allocated. No mesh payloads are built.
    for vertices in [103_337, 103_338, 103_339] {
        let mut rows: Vec<_> = (1..=4).map(|i| model(i, 2, 3_700_000)).collect();
        let mut last = model(5, 2, vertices);
        last.size[1] = 6;
        rows.push(last);
        rows.push(p(6, 12, 0));
        case(catalogue::write(256, [0; 2], &rows, &[]), 0);
    }
    case(
        catalogue::write(256, [0; 2], &[p(1, 10, 8), p(2, 11, 2)], &[]),
        0,
    );
    std::fs::write("pools.bin", shapes).unwrap();
    std::fs::write("catalogues.bin", cats).unwrap();
    std::fs::write("setup.bin", setup::verdicts().to_le_bytes()).unwrap();
}
