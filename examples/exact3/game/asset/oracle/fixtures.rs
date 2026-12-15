include!(concat!(env!("S"),"/hostile.rs"));
use exact_game_asset::{record, Catalogue, Refused};
fn code<T>(r: Result<T, Refused>) -> u8 {
    r.err().map_or(0, |e| {
        e.code()[1..]
            .parse::<u32>()
            .unwrap()
            .checked_sub(819)
            .unwrap() as u8
    })
}
fn check_bytes(tag: u8, b: &[u8]) {
    let answer = match tag {
        1 => code(record::picture(b)),
        2 => code(record::sound(b)),
        3 => code(Catalogue::read(b)),
        _ => unreachable!(),
    };
    send("wire", &[&[tag, answer][..], b].concat());
    // The public fields of every record read, beside its wire.
    let fields = match tag {
        1 => record::picture(b).ok().map(|p| [p.width, p.height, p.sampling as u32, p.border, p.frames(), p.pixel_bytes() as u32]),
        2 => record::sound(b).ok().map(|s| [s.rate, s.channels, s.packed as u32, s.len() as u32, s.frames(), s.is_empty() as u32]),
        _ => None,
    };
    if let Some(words) = fields.filter(|_| b.len() <= 8192) {
        let head: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        send("fields", &[&[tag][..], &head, b].concat());
    }
}
fn fixtures() {
    use hostile::What;
    for c in hostile::cases() {
        check_bytes(
            match c.what {
                What::Picture => 1,
                What::Sound => 2,
                What::Catalogue => 3,
            },
            &c.bytes,
        );
    }
    let mut seed = 0x8215u32;
    for (tag, b) in [
        (1, hostile::grid()),
        (1, hostile::paletted()),
        (1, hostile::named()),
        (2, hostile::stereo()),
        (3, hostile::catalogue()),
    ] {
        check_bytes(tag, &b);
        for _ in 0..10 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut changed = b.clone();
            changed[(seed as usize) % b.len()] ^= 1 << (seed >> 29);
            check_bytes(tag, &changed);
        }
        if tag == 1 {
            let p = record::picture(&b).unwrap();
            let mut rgba = vec![0; p.pixel_bytes()];
            p.pixels_into(&mut rgba).unwrap();
            send(
                "pixel",
                &[&(b.len() as u32).to_le_bytes()[..], &b, &rgba].concat(),
            );
        }
    }
    let c = hostile::catalogue();
    let table = Catalogue::read(&c).unwrap();
    for h in [0, 10, 15, 20, 30, u64::MAX] {
        let mut cost = 0;
        let found = table
            .find_counted(h, &mut cost)
            .map_or(u64::MAX, |e| e.handle);
        send(
            "lookup",
            &[
                &h.to_le_bytes()[..],
                &found.to_le_bytes(),
                &cost.to_le_bytes(),
                &c,
            ]
            .concat(),
        );
    }
    for packed in [false, true] {
        for channels in [1, 2] {
            let pcm = [1i16, -1, 300, -300, i16::MIN, i16::MAX, -1, 1, 4, -3];
            let bytes = if packed {
                record::write_packed_sound(48000, channels, &pcm)
            } else {
                record::write_sound(48000, channels, &pcm)
            };
            let plain = pcm
                .into_iter()
                .flat_map(i16::to_le_bytes)
                .collect::<Vec<_>>();
            send("pcm", &[bytes.clone(), plain].concat());
            for i in 0..16 {
                let mut changed = bytes.clone();
                changed[i] ^= 128;
                check_bytes(2, &changed);
            }
        }
    }
}

include!(concat!(env!("S"),"/models.rs"));

fn model_cases() {
    use exact_game_asset::{animation::AnimatedModel, model::ModelRecord};
    let bytes = models::triangle();
    send("geometry", &bytes);
    for end in 0..=bytes.len() {
        let b = &bytes[..end];
        send("model", &[&[code(ModelRecord::read(b))][..], b].concat());
    }
    for (p, v) in [
        (8, u32::MAX),
        (148, 3),
        (164, 4),
        (172, 2),
        (176, 1),
        (196, 0),
        (40, f32::NAN.to_bits()),
        (60, 0),
        (256, 0),
        (248, 3),
        (252, 2),
        (296, 1f32.to_bits()),
        (312, 0),
    ] {
        let mut b = bytes.clone();
        models::word(&mut b, p, v);
        send("model", &[&[code(ModelRecord::read(&b))][..], &b].concat());
    }
    let mut moving = models::animated_triangle();
    for b in [&bytes, &moving] {
        send("motion", &[&[code(AnimatedModel::read(b))][..], b].concat());
    }
    models::word(&mut moving, 40 + bytes.len() + 56, 1);
    send(
        "motion",
        &[&[code(AnimatedModel::read(&moving))][..], &moving].concat(),
    );
    let indexed: Vec<_> =
        include_str!(concat!(env!("RUST_TREE"),"/game/clips/tests/fixtures/indexed.hex"))
            .split_whitespace()
            .flat_map(|line| {
                (0..line.len())
                    .step_by(2)
                    .map(move |i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
            })
            .collect();
    let node = 40 + u32::from_le_bytes(indexed[8..12].try_into().unwrap()) as usize;
    let joint = node + 64 * 56;
    let clip = joint + 64 * 56;
    let curve = clip + 24 + 8;
    let key = curve + 64 * 24;
    for (p, v) in [
        (36, 1),
        (node, 0),
        (joint, 64),
        (clip + 20, 1),
        (curve, 1),
        (key + 8, f32::NAN.to_bits()),
        (key + 56, 0),
        (16, 257),
        (curve + 4, 0x1000_0000),
        (curve + 4, 0x2000_0002),
        (curve + 4, u32::MAX),
        (36, 0),
    ] {
        let mut b = indexed.clone();
        models::word(&mut b, p, v);
        send(
            "motion",
            &[&[code(AnimatedModel::read(&b))][..], &b].concat(),
        );
    }
    for end in [0, 5, 39, 40, node, clip, indexed.len() - 1] {
        let b = &indexed[..end];
        send("motion", &[&[code(AnimatedModel::read(b))][..], b].concat());
    }
}
