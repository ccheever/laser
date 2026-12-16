// Compare the native table owner directly against the unmodified crate.
// Transported words (including NaN payloads) are exact. Arithmetic NaNs
// have no required sign or payload.
use exact_game_fx::*;
#[path = "adapter/fields.rs"]
mod fields;
include!(concat!(env!("TMPDIR"), "/native/fx.rs"));
mod store {
    include!(concat!(env!("TMPDIR"), "/store/store.rs"));
}

fn refusal(r: &Refusal) -> u32 {
    for line in include_str!("../refusals.tsv").lines() {
        let v: Vec<_> = line.split('\t').collect();
        if v[1..] == [r.code, r.field, r.fix] {
            return v[0].parse().unwrap();
        }
    }
    panic!("unknown refusal {r:?}")
}

fn effects(x: f32) -> Vec<Definition> {
    let b = Effect::burst(1);
    let mut list = vec![
        Effect::rate(x),
        b.life_ticks(x),
        b.jitter(x),
        b.speed(x, 2.),
        b.speed(-2., x),
        b.spread(x),
        b.drag(x),
        b.size(x, 1.),
        b.size(1., x),
        b.spin(x),
        b.stretch(x),
    ];
    for axis in 0..3 {
        let mut v = [0.; 3];
        v[axis] = x;
        list.push(b.box_shape(v));
        list.push(b.gravity(v));
    }
    let mut rows: Vec<_> = list.into_iter().map(Effect::definition).collect();
    rows.push(TrailEffect::points(3).spacing(x).definition());
    rows
}

fn main() {
    let mut live = store::host::Session::new(1).unwrap();
    live.create(0).unwrap();
    let mut expected = Vec::new();
    let (mut accepted, mut refused, mut reach, mut looks) = (0, 0, 0, 0);
    let mut seed = 0x9e3779b9u32;
    let values = [
        0.,
        -0.,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::from_bits(1),
        f32::from_bits(0x80000001),
        1.,
        -1.,
        3600.,
        f32::MAX,
    ];
    let base = Named::new(
        "base",
        Effect::burst(1).box_shape([0., 1., 2.]).definition(),
    )
    .checked(60);
    for x in values.into_iter().chain((0..256).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        f32::from_bits(seed)
    })) {
        for d in effects(x) {
            let named = Named::new("edge", d);
            let mut raw = fields::raw(d);
            let mut meta = [0; 7];
            let got = live
                .append_row(0, &mut raw, 60, 8, true, false, &mut meta)
                .unwrap();
            match Table::build(&[named], 60, 8) {
                Ok(table) => {
                    let c = &table.rows()[0].1;
                    assert_eq!(got, 0, "{d:?}");
                    assert_eq!(meta, fields::metadata(c), "{d:?}");
                    assert_eq!(&raw[..28], &fields::fields(c.effect)[..28], "{d:?}");
                    expected.extend(c.payload());
                    accepted += 1;
                }
                Err(r) => {
                    assert_eq!(got, refusal(&r), "{d:?}");
                    refused += 1;
                }
            }
        }
        let row = fields::fields(base.effect);
        for (i, want) in base.reach(x).into_iter().enumerate() {
            let got = ffi::fx_reach(&row, base.hz, x, i as u32).unwrap();
            assert!(
                want.to_bits() == got.to_bits() || (want.is_nan() && got.is_nan()),
                "reach {i} {x:?}"
            );
            reach += 1;
        }
        let mut c = base;
        c.drawn_rate = x;
        let mut bytes = [0; 192];
        assert!(ffi::fx_payload(&row, &fields::metadata(&c), &mut bytes).unwrap());
        assert_eq!(bytes, c.payload());
        let o = exact_game_core::Owner::Entity(exact_game_core::Entity {
            index: 7,
            generation: 2,
        });
        for emit in [
            Emit::stream(Id(0)).density(x),
            Emit::burst(Id(0)).extent(x),
            Emit::stream(Id(0)).scale(x),
        ] {
            let g = emit.now;
            let fields = fields::generation(&g, Some((5, 7)));
            let mut bytes = [0x55; 96];
            let status = ffi::fx_look(&fields, 7, 2, &[], &mut bytes).unwrap();
            match g.payload(&o, Some((5, 7))) {
                Ok(want) => {
                    assert_eq!(status, 0, "{g:?}");
                    assert_eq!(bytes, want, "{g:?}");
                }
                Err(r) => {
                    assert_eq!(status, refusal(&r), "{g:?}");
                    assert_eq!(bytes, [0x55; 96]);
                }
            }
            looks += 1;
        }
    }
    let mut actual = vec![0; expected.len()];
    assert!(live.publish(0, &mut actual).unwrap());
    assert_eq!(actual.len(), accepted * 192);
    if let Some(i) = expected.iter().zip(actual).position(|(a, b)| *a != b) {
        panic!(
            "different published payload at row {} byte {}",
            i / 192,
            i % 192
        );
    }
    println!("{accepted} {refused} {reach} {looks}");
}
