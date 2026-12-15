// Exercise the signatures that stable Rust cannot preserve over an ABI.
// Every expected value here is evaluated at compile time in the original crate.
use exact_game_fx::*;
#[path = "adapter/fields.rs"]
mod fields;
include!(concat!(env!("TMPDIR"), "/native/fx.rs"));

const STYLE: Effect = Effect::burst(7)
    .life(45)
    .speed(-3., 12.)
    .gravity([1., -2., 4.])
    .cone(2., 3.)
    .picture(5, 2)
    .world();
const RIBBON: TrailEffect = TrailEffect::points(37)
    .curve(Curve::EaseOut)
    .picture(8, true)
    .spacing(0.25);
const ROW: Compiled = Named::new("spark", STYLE.definition()).checked(60);
const REACH: [f32; 3] = ROW.reach(1.25);
const PAYLOAD: [u8; 192] = ROW.payload();
const EMIT: Emit = Emit::burst(Id(7))
    .at(Tick(0x1_0000_0003))
    .until(Tick(u64::MAX))
    .seed(0)
    .phase(255)
    .density(0.25)
    .extent(2.)
    .scale(3.)
    .tint([1, 2, 3, 4])
    .layer(-1)
    .key(i32::MIN)
    .order_y()
    .earlier(Emit::stream(Id(5)).since(Tick(12)));
const TRAIL: Trail = Trail::of(Id(23));

fn main() {
    let mut row = [0; 32];
    assert!(ffi::fx_effect(7, 0, &mut row).unwrap());
    for (op, x, y, z) in [
        (10, 45, 0, 0),
        (11, (-3f32).to_bits(), 12f32.to_bits(), 0),
        (4, 1f32.to_bits(), (-2f32).to_bits(), 4f32.to_bits()),
        (15, 0, 0, 0),
    ] {
        assert!(ffi::fx_style_edit(&mut row, op, x, y, z).unwrap());
    }
    assert!(ffi::fx_shape(&mut row, 2, 2f32.to_bits(), 3f32.to_bits(), 0).unwrap());
    assert!(ffi::fx_picture(&mut row, 5, 2).unwrap());
    assert_eq!(row, fields::fields(STYLE));
    let mut meta = [0; 7];
    let mut payload = [0; 192];
    let mut cursor = [0; 2];
    let status = ffi::fx_stage(
        &row,
        60,
        u32::MAX,
        true,
        false,
        0,
        &mut cursor,
        &mut meta,
        &mut payload,
    );
    assert_eq!(status.unwrap(), 0);
    assert_eq!(cursor, [1, 0]);
    assert_eq!(meta, fields::metadata(&ROW));
    assert_eq!(payload, PAYLOAD);
    for (i, expected) in REACH.iter().enumerate() {
        let got = ffi::fx_reach(&row, 60, 1.25, i as u32).unwrap();
        assert_eq!(got.to_bits(), expected.to_bits());
    }

    assert!(ffi::fx_trail_effect(37, &mut row).unwrap());
    assert!(ffi::fx_style_edit(&mut row, 16, Curve::EaseOut as u32, 0, 0).unwrap());
    assert!(ffi::fx_style_edit(&mut row, 17, 8, 1, 0).unwrap());
    assert!(ffi::fx_style_edit(&mut row, 18, 0.25f32.to_bits(), 0, 0).unwrap());
    assert_eq!(row, fields::raw(RIBBON.definition()));

    let mut now = [0; 19];
    assert!(ffi::fx_emit(7, true, &mut now).unwrap());
    for (op, x, y) in [
        (1, 3, 1),
        (2, u32::MAX, u32::MAX),
        (3, 0, 0),
        (4, 255, 0),
        (5, 0.25f32.to_bits(), 0),
        (6, 2f32.to_bits(), 0),
        (7, 3f32.to_bits(), 0),
        (8, 0x04030201, 0),
        (9, u32::MAX, 0),
        (10, 0x80000000, 0),
        (11, 0, 0),
    ] {
        assert!(ffi::fx_generation_edit(&mut now, op, x, y).unwrap());
    }
    assert_eq!(now, fields::generation(&EMIT.now, None));
    let mut previous = [0; 19];
    assert!(ffi::fx_emit(5, false, &mut previous).unwrap());
    assert!(ffi::fx_generation_edit(&mut previous, 1, 12, 0).unwrap());
    let mut earlier = [0; 19];
    assert!(ffi::fx_earlier(&previous, &mut earlier).unwrap());
    assert_eq!(earlier, fields::generation(&EMIT.earlier.unwrap(), None));
    let mut trail = [u32::MAX; 3];
    assert!(ffi::fx_trail_of(23, &mut trail).unwrap());
    assert_eq!(
        trail,
        [TRAIL.effect.0, TRAIL.layer as u32, TRAIL.key as u32]
    );
    println!("{} {} {}", meta.len(), payload.len(), REACH.len());
}
