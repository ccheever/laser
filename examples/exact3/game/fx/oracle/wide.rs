use exact_game_core::math::Pose;
use exact_game_fx::{Effect, Frame, Named, Table, Tick, TrailEffect, TrailPoints};

pub fn cases() -> Vec<u8> {
    let mut result = Vec::new();
    for bits in [
        0, 1, 0x3fc00000, 0x4f7fffff, 0x4f800000, 0x4f800001, 0x5f7fffff, 0x5f800000, 0x7f800000,
        0x7fc00000, 0xff800000, 0xbf800000,
    ] {
        let mut style = TrailEffect::points(2);
        style.style.life = f32::from_bits(bits);
        let mut trail = TrailPoints::with_depth(style, 0);
        assert!(trail.deadline().is_none());
        for tick in [0, 1_u64 << 32, (1_u64 << 32) + 1, u64::MAX] {
            assert!(trail.sample(Tick(tick), Pose::IDENTITY, true));
            let clone = trail.clone();
            let deadline =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| clone.deadline()));
            result.extend(bits.to_le_bytes());
            result.extend(tick.to_le_bytes());
            result.extend(u32::from(clone.base().is_some()).to_le_bytes());
            result.extend(u32::from(deadline.is_ok()).to_le_bytes());
            let value = match deadline {
                Ok(Some(t)) => t.0,
                Ok(None) => panic!("missing deadline after a sample"),
                Err(error) => {
                    let msg = error
                        .downcast_ref::<&str>()
                        .copied()
                        .or_else(|| error.downcast_ref::<String>().map(String::as_str));
                    assert_eq!(msg, Some("attempt to add with overflow"));
                    0
                }
            };
            result.extend(value.to_le_bytes());
        }
    }
    result
}

pub fn regions() -> Vec<u8> {
    let row = Named::new(
        "one",
        Effect::burst(1).frames(&[Frame::Cell(0)]).definition(),
    );
    let table = Table::build(&[row], 60, 1).unwrap();
    let mut result = Vec::new();
    for n in 0..=4 {
        let mut records = vec![[0u8; 48]; n];
        let mut calls = 0u32;
        let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            table.pack_regions(&mut records, |_| {
                calls += 1;
                [99; 48]
            });
        }))
        .is_ok();
        result.extend(u32::from(ok).to_le_bytes());
        result.extend(calls.to_le_bytes());
        result.extend(u32::try_from(records.len()).unwrap().to_le_bytes());
        result.extend(records.get(2).map(|p| &p[44..]).unwrap_or(&[0; 4]));
    }
    result
}

#[allow(dead_code)]
fn main() {
    let expected = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    assert_eq!(cases(), expected);
    let spans = std::fs::read(std::env::args_os().nth(2).unwrap()).unwrap();
    assert_eq!(regions(), spans);
    assert_eq!(
        rounding(),
        std::fs::read(std::env::args_os().nth(3).unwrap()).unwrap()
    );
    assert_eq!(
        ties(),
        std::fs::read(std::env::args_os().nth(4).unwrap()).unwrap()
    );
    for (e, field) in [
        (Effect::burst(1).box_shape([1., 1., f32::NAN]), "shape"),
        (Effect::burst(1).gravity([0., 0., f32::NAN]), "gravity"),
    ] {
        let error = Table::build(&[Named::new("third", e.definition())], 60, 1).unwrap_err();
        assert_eq!(
            (error.code, error.field, error.fix),
            ("FX07", field, "use a finite value")
        );
    }
    println!("{} {}", expected.len() / 28, spans.len() / 16);
}

pub fn rounding() -> Vec<u8> {
    use exact_game_fx::{Emit, Id};
    let mut result = Vec::new();
    for x in [
        0.,
        0.00001f32,
        0.5 / 65536.,
        0.49999 / 65536.,
        0.75 / 65536.,
        1.5 / 65536.,
        65535.5 / 65536.,
        1.,
    ] {
        let q = Emit::burst(Id(0)).density(x).now.density_word().unwrap();
        result.extend(x.to_le_bytes());
        result.extend(q.to_le_bytes());
    }
    result
}

pub fn ties() -> Vec<u8> {
    use exact_game_core::{Entity, Owner};
    use exact_game_fx::{admit, Candidate};
    let mut rows: Vec<_> = (0..60)
        .map(|i| Candidate {
            owner: Owner::Entity(Entity {
                index: (59 - i) % 6,
                generation: 0,
            }),
            part: 0,
            slots: i % 10 + 1,
            rings: 0,
        })
        .collect();
    let allowed = admit(&mut rows, 25, 100);
    let mut result = Vec::new();
    for (row, ok) in rows.iter().zip(allowed) {
        result.extend(row.slots.to_le_bytes());
        result.extend(u32::from(ok).to_le_bytes());
    }
    result
}
