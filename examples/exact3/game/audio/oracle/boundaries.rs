use super::{rows, stream};
use crate::vectors::{literal, start};
use exact_game_audio::*;
use exact_game_core::{
    data::{self, DecodeError},
    Cue, CueKey, Entity, Outbound, Tick,
};
fn status(result: Result<(), Refused>) -> u32 {
    result.err().map_or(0, |r| r.code()[1..].parse().unwrap())
}
pub fn emit() {
    start("delivery");
    let play = Play {
        sound: SoundId::named("bell"),
        bus: BusId::MASTER,
        gain: Gain::new(0.3),
        pitch: Pitch::new(1.05),
        place: Some(exact_game_core::math::Vec3::new(1., -2., 3.)),
    };
    let key = CueKey {
        tick: Tick(11),
        kind: PLAY.id,
        source: Some(Entity {
            index: 4,
            generation: 7,
        }),
        n: 3,
    };
    let cue = Cue {
        key,
        payload: data::encode(&play),
    };
    let c = Commands::from_delivery(&[Outbound::Replayed(cue.clone())]);
    println!(
        "\tvar w: FixedArray[u64,32]=fixed_new()\n\tlet src={}",
        literal(&cue.payload)
    );
    let args = format!(
        "tick: 11, kind: {}, placed: 1, source: {}, ordinal: 3",
        PLAY.id,
        rows::pack(key.source.unwrap())
    );
    println!(
        "\tif ga_delivery(variant: 1, {args}, src:, edit row: w.as_mut_slice())!={}: return false",
        c.len()
    );
    for (i, v) in rows::row(&c[0]).iter().enumerate() {
        println!("\tif w[{i}]!={v}: return false");
    }
    println!(
        "\tif ga_delivery(variant: 0, {args}, src:, edit row: w.as_mut_slice())!=0: return false"
    );
    for n in [0, 7, 13, 24, 26, 35] {
        let at = match data::decode::<Play>(&cue.payload[..n]).unwrap_err() {
            DecodeError::End { at } => at,
            _ => unreachable!(),
        };
        println!("\tif ga_delivery(variant: 1, {args}, src: src.take({n}), edit row: w.as_mut_slice())!=479 or w[31]!={at}: return false");
    }
    println!("\treturn true");
    start("builder");
    let v = Voice::new(play.sound)
        .pitch(0.75)
        .gain(0.2)
        .bus(BusId::named("effects"));
    println!(
        "\tvar row: FixedArray[u64,32]=fixed_new()\n\tvar empty: FixedArray[u64,1]=fixed_new()"
    );
    for (i, x) in [play.sound.0, v.bus.0, rows::bits(0.2), rows::bits(0.75)]
        .into_iter()
        .enumerate()
    {
        println!("\tlet op{i}=ga_builder(edit row: row.as_mut_slice(), voice: true, op: {i}, word: {x}, values: empty.as_slice())");
    }
    for (i, x) in [v.sound.0, v.bus.0]
        .into_iter()
        .chain(rows::track_row(v.gain))
        .chain(rows::track_row(v.pitch))
        .enumerate()
    {
        println!("\tif row[{}]!={x}: return false", 9 + i);
    }
    println!("\treturn ga_publish(false) and not ga_publish(true)");
    start("distance");
    for (model, [a, b, c], distance) in [
        (0, [1., 1., 0.], Distance::default()),
        (
            0,
            [0.5, 3., 0.],
            Distance::Inverse {
                reference: 0.5,
                rolloff: 3.,
            },
        ),
        (
            1,
            [0.5, 6., 0.9],
            Distance::Linear {
                reference: 0.5,
                max: 6.,
                rolloff: 0.9,
            },
        ),
        (
            2,
            [1., 1.7, 0.],
            Distance::Exponential {
                reference: 1.,
                rolloff: 1.7,
            },
        ),
    ] {
        for d in [0., 0.5, 1., 1.25, 5.95, 6., 600., f32::MAX] {
            println!("\tif f32_to_bits(ga_distance_gain(model: {model}, a: {a:?}, b: {b:?}, c: {c:?}, d: f32_from_bits({}), seed: 0))!={}: return false",d.to_bits(),distance.gain(d).to_bits());
        }
    }
    println!("\treturn true");
    start("malformed");
    let small =
        Stream::begin(7, Tick(0), 48000, 60).batch([AudioCommand::at(Tick(4), AudioKind::Silence)]);
    let bytes = encode(&small);
    println!("\tvar w: FixedArray[u64,64]=fixed_new()\n\tvar h: FixedArray[u64,5]=fixed_new()\n\tvar dst: FixedArray[u8,128]=fixed_new()\n\tlet src={}",literal(&bytes));
    let mut cases = Vec::new();
    for i in [0, 1, 12, 16, 19, 24, 28, 32, 39, 44, 45, 46, 56, 57] {
        cases.push(bytes[..i].to_vec());
    }
    for (i, v) in [
        (0, 2),
        (1, 1),
        (16, 0),
        (28, 220),
        (44, 11),
        (53, 255),
        (54, 9),
        (57, 255),
    ] {
        let mut b = bytes.clone();
        b[i] = v;
        cases.push(b);
    }
    let mut extra = bytes.clone();
    extra.push(0);
    cases.push(extra);
    for (i, b) in cases.iter().enumerate() {
        let (code, at) = match decode(b) {
            Err(DecodeError::End { at }) => (1, at),
            Err(DecodeError::Invalid { at, .. }) => (2, at),
            Ok(_) => (0, 0),
            _ => unreachable!(),
        };
        println!("\tlet r{i}=ga_wire(src: {}, edit dst: dst.as_mut_slice(), edit w: w.as_mut_slice(), edit h: h.as_mut_slice(), writing: 0, seed: 0, single: 0)\n\tif r{i}.code!={code} or r{i}.at!={at}: return false",literal(b));
    }
    println!("\treturn true");
    start("bank");
    let audio = Audio::new()
        .bus("other")
        .sound(
            "bell",
            Source::Samples(Samples::stereo(44100, vec![i16::MIN, i16::MAX, 0, -1])),
        )
        .filter("bell", Filter::low_pass(300.));
    let bytes = audio.encode();
    println!("\tlet src={}\n\tvar a: FixedArray[u64,24]=fixed_new()\n\tvar b: FixedArray[u64,48]=fixed_new()\n\tvar info: FixedArray[u64,4]=fixed_new()\n\tvar buf: FixedArray[u8,128]=fixed_new()",literal(&bytes));
    for n in [0, 4, 5, 9, 16, 24, bytes.len() - 1, bytes.len()] {
        let code = status(Audio::decode(&bytes[..n]).map(drop));
        println!("\tif ga_bank_decode(src: src.take({n}), edit buses: b.as_mut_slice(), edit a: a.as_mut_slice(), seed: 0, plain: false, edit info: info.as_mut_slice())!={code}: return false");
    }
    println!("\tif ga_bank_encode(buses: b.as_slice(), a: a.as_slice(), data: src, edit dst: buf.as_mut_slice())!={}: return false\n\tfor i in 0..<{}:\n\t\tif buf[i]!=src[i]: return false",bytes.len(),bytes.len());
    println!("\treturn ga_bank_decode(src:, edit buses: b.as_mut_slice(), edit a: a.as_mut_slice(), seed: 0, plain: true, edit info: info.as_mut_slice())=={}",status(Audio::decode_plain(&bytes).map(drop)));
    start("admission");
    let mut m = Mixer::new(48000, &Audio::new());
    let mut out = Rendered::default();
    println!("\tvar m: FixedArray[u64,16460]=fixed_new()\n\tvar w: FixedArray[u64,64]=fixed_new()\n\tvar b: FixedArray[u64,24]=fixed_new()\n\tvar q: FixedArray[u64,128]=fixed_new()\n\tvar e: FixedArray[u64,8]=fixed_new()\n\tb[0]={}\n\tlet init=ga_mixer(edit m: m.as_mut_slice(), buses: b.as_slice(), bank: b.as_slice().take(0), rate: 48000, seed: 0, plain: false, edit err: e.as_mut_slice())",BusId::MASTER.0);
    let reserve = |from, to, hz, code| {
        println!("\tif ga_reserve(edit m: m.as_mut_slice(), from_tick: {from}, to: {to}, hz: {hz}, edit info: e.as_mut_slice())!={code}: return false")
    };
    reserve(0, 1, 60, status(m.render(Tick(0)..Tick(1), 60, &mut out)));
    let one = AudioCommand::at(Tick(0), AudioKind::History);
    for (hist, first, rate, hz, kind) in [
        (7, 0, 48001, 60, 0),
        (7, 0, 48000, 0, 0),
        (7, 1, 48000, 60, 0),
        (7, 0, 48000, 60, 1),
        (7, 0, 48000, 60, 2),
        (7, 0, 48000, 60, 3),
        (7, 0, 48000, 60, 4),
        (7, 0, 48000, 60, 0),
        (6, 0, 48000, 60, 0),
        (7, 1, 48000, 50, 0),
        (7, 4, 48000, 60, 0),
        (7, 0, 48000, 60, 0),
    ] {
        let other = match kind {
            1 => one,
            2 => stream::commands()[1],
            3 => AudioCommand::at(
                Tick(0),
                AudioKind::BusGain {
                    bus: BusId(99),
                    gain: Gain::UNITY,
                },
            ),
            4 => AudioCommand {
                at: Tick(0),
                offset: 800,
                kind: AudioKind::Silence,
            },
            _ => AudioCommand::at(Tick(0), AudioKind::Silence),
        };
        let batch = Batch {
            history: hist,
            rate,
            hz,
            first,
            commands: vec![one, other],
        };
        for (i, x) in rows::row(&other).iter().enumerate() {
            if [0, 1, 2, 9, 10].contains(&i) {
                println!("\tw[{}]={x}", 32 + i);
            }
        }
        let r = m.push(&batch);
        let mut held = Receipt::default();
        if let Err(refusal) = &r {
            held.write(refusal);
        }
        let nested = if held.bytes.starts_with(b"\0E0457") {
            Some(
                std::str::from_utf8(&held.bytes[27..30])
                    .unwrap()
                    .parse::<u32>()
                    .unwrap(),
            )
        } else {
            None
        };
        let code = status(r);
        println!("\tw[2]=8\n\tif ga_push(edit m: m.as_mut_slice(), bank: b.as_slice().take(0), w: w.as_slice(), edit q: q.as_mut_slice(), history: {hist}, first: {first}, rate: {rate}, hz: {hz}, edit err: e.as_mut_slice())!={code}: return false\n\tif ga_count(m: m.as_slice(), field: 0)!={}: return false",m.queued());
        if let Some(n) = nested {
            println!("\tif e[3]!={n}: return false");
        }
    }
    for (from, to, hz) in [(0, 1, 51), (1, 2, 60), (0, 1000000, 60)] {
        reserve(
            from,
            to,
            hz,
            status(m.render(Tick(from)..Tick(to), hz, &mut out)),
        );
    }
    for frames in [-800, -799, -1, 2] {
        println!(
            "\tif ga_shift(edit m: m.as_mut_slice(), frames: {frames})!={}: return false",
            status(m.shift(frames))
        );
    }
    println!("\treturn true");
}
