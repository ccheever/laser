// Compiled as a separate integration target in the disposable workspace.
// Every input builder below comes from the pinned crate or its own dependencies.
#[path = "../asset/tests/models/mod.rs"]
mod files;
#[path = "tests/model_scene/mod.rs"]
mod model_scene;
use exact_game_asset::model_picture::Encoding;
use exact_game_asset::{model, Catalogue, Cells, Entry, Kind, Sampling};
use exact_game_asset_bake::{model_picture, Seeds};
use exact_game_core::data;
use g3_native as k;

include!("g3_cases.rs");

#[test]
fn g3_reserved_parts() {
    assert!(k::g3_model_parts(exact_game_3d::MODEL_PARTS, &exact_game_3d::RESERVED_PARTS).unwrap());
}
#[test]
fn g3_colour_mismatch() {
    let (bytes, records) = records(true);
    let old = Catalogue::read(&bytes).unwrap();
    let mut entries: Vec<_> = (0..old.len()).map(|i| old.entry(i).unwrap()).collect();
    let model = *entries.iter().find(|e| e.kind == Kind::Model).unwrap();
    entries
        .iter_mut()
        .find(|e| e.kind == Kind::ModelPicture)
        .unwrap()
        .border = 1;
    let cat = exact_game_asset::catalogue::write(256, [0; 2], &entries, &[]);
    let (mut state, mut order, mut slots, mut transfers) = ([0; 29], [0; 3], [0; 39], [0; 3]);
    let q = k::g3_model_assets_group(
        &cat,
        exact_game_asset::START,
        1024,
        true,
        false,
        &mut state,
        &mut order,
        &mut slots,
    )
    .unwrap();
    assert_eq!(q.status, 0);
    let r = k::g3_model_arrival_record(
        &cat,
        &records.iter().find(|r| r.0 == model.digest).unwrap().1,
        model.digest,
        &mut state,
        &mut order,
        &mut slots,
        &mut transfers,
    )
    .unwrap();
    assert_eq!((r.status, r.completed, r.detail), (836, model.handle, 0));
}

#[test]
fn g3_compressed_inputs() {
    let mut items = fixtures();
    items.push(("mid_srgb", [128, 128, 128, 255].repeat(16), true));
    items.push(("mid_linear", [128, 128, 128, 255].repeat(16), false));
    for (_, pixels, colour) in items {
        let side = if pixels.len() == 64 { 4 } else { 256 };
        let png = model_scene::encode::rgba_png(side, side, &pixels);
        for enc in [
            Encoding::Rgba8,
            Encoding::Astc4x4,
            Encoding::Astc8x8,
            Encoding::Bc7,
        ] {
            let bytes = model_picture::bake_encoded(&png, colour, enc, Seeds::default()).unwrap();
            let q = k::g3_model_picture_bytes(&bytes, colour, enc as u32).unwrap();
            assert_eq!(
                (q.status, q.detail, q.completed, q.remaining),
                (0, if colour { 0 } else { 3 }, bytes.len() as u64 - 16, 9)
            );
        }
    }
}

#[test]
fn g3_corpus_and_bundle() {
    let root = std::path::PathBuf::from(std::env::var_os("EXACT_MODEL_RECORDS").unwrap());
    let b = model_scene::baked(3);
    let mut raw = (b.catalogue.len() as u32).to_le_bytes().to_vec();
    raw.extend(&b.catalogue);
    for (digest, bytes) in &b.records {
        raw.extend(digest.to_le_bytes());
        raw.extend((bytes.len() as u32).to_le_bytes());
        raw.extend(bytes);
    }
    let expected = read(&raw);
    let h = k::g3_model_bundle(&raw, 0).unwrap();
    assert_eq!(h.status, 0);
    assert_eq!(&raw[4..h.detail as usize], expected.catalogue);
    let mut at = h.detail;
    for (digest, bytes) in expected.records {
        let r = k::g3_model_bundle(&raw, at).unwrap();
        assert_eq!(
            (r.status, r.completed, r.remaining),
            (0, digest, bytes.len() as u64)
        );
        assert_eq!(&raw[at as usize + 12..r.detail as usize], bytes);
        at = r.detail;
        std::fs::write(root.join("records").join(format!("{digest:016x}")), bytes).unwrap();
    }
    assert_eq!(k::g3_model_bundle(&raw, at).unwrap().status, 2);
    let c = Catalogue::read(&b.catalogue).unwrap();
    let entries: Vec<_> = (0..c.len())
        .filter_map(|i| c.entry(i))
        .map(|mut e| {
            e.group = data::fnv1a(b"corpus");
            e
        })
        .collect();
    let catalogue = exact_game_asset::catalogue::write(256, [0; 2], &entries, &[]);
    std::fs::write(root.join("catalogue"), catalogue).unwrap();
}

#[test]
fn g3_lit3d_frames() {
    let frames = model_scene::frames();
    let wire: Vec<_> = frames.iter().map(exact_gpu_device::encode).collect();
    assert_eq!(wire.len(), 2);
    let expected = browser(&frames);
    let n = wire.iter().map(Vec::len).max().unwrap();
    let mut dst = vec![0; expected.len()];
    let mut buf = vec![0; n];
    let mut arena = vec![0; n * 2 + 1024];
    let q = k::g3_model_frames(&wire[0], &wire[1], &mut arena, &mut buf, &mut dst).unwrap();
    assert_eq!(
        (q.status, q.detail, q.completed),
        (0, expected.len() as u32, 2)
    );
    assert!(dst == expected, "browser frame bytes differ");
}
