// Real host lengths, built once against stock Rust and once against the K
// overlay; the two outputs must be equal. Zero-filled pages stay lazy.
use exact_game_audio::*;
use exact_game_core::Tick;
fn observe(name: &str, n: usize, f: impl FnOnce() -> String + std::panic::UnwindSafe) {
    match std::panic::catch_unwind(f) {
        Ok(answer) => println!("{name} {n} {}", unaddressed(&answer)),
        Err(e) => {
            let text = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            println!("{name} {n} PANIC {}", unaddressed(&text))
        }
    }
}
/// Refusal Debug text holds the address of its message (`say: 0x...`).
/// Rust's own panics are answers here: printed, and allowed past the PANIC check.
fn reserving(name: &str, n: usize, f: impl FnOnce() -> String + std::panic::UnwindSafe) {
    match std::panic::catch_unwind(f) {
        Ok(answer) => println!("{name} {n} {answer}"),
        Err(e) => {
            let text = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()));
            println!("{name} {n} panics with {}", text.unwrap_or_default())
        }
    }
}
fn unaddressed(text: &str) -> String {
    let mut res = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("say: 0x") {
        res.push_str(&rest[..i + 5]);
        rest = rest[i + 7..].trim_start_matches(|c: char| c.is_ascii_hexdigit());
        res.push_str("0x_");
    }
    res.push_str(rest);
    res
}
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, &x| {
        (h ^ x as u64).wrapping_mul(1099511628211)
    })
}
fn bank(audio: &Audio) -> String {
    let names: Vec<_> = audio.buses().chain(audio.sounds().map(|(id, n)| (BusId(id.0), n))).collect();
    format!("{names:?}")
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // The sizes of the audit: decoders given 1.7 GB to 4 GiB of zeros.
    let wide = 1usize << 32;
    let mut bytes = vec![0u8; wide];
    for n in [1744830450, 1744830451, wide - 1, wide] {
        observe("decode", n, || format!("{:?}", decode(&bytes[..n]).unwrap_err()));
        observe("into", n, || {
            let mut batch = Batch {
                history: 77,
                commands: vec![AudioCommand::at(Tick(2), AudioKind::Silence)],
                ..Batch::default()
            };
            let e = decode_into(&bytes[..n], &mut batch).unwrap_err();
            format!("{e:?} {} {}", batch.history, batch.commands.len())
        });
        observe("bank", n, || Audio::decode(&bytes[..n]).unwrap_err().to_string());
        observe("plain", n, || Audio::decode_plain(&bytes[..n]).unwrap_err().to_string());
    }
    // A version 1 header over the 4 GiB: the count is legal against the
    // whole input, and the first command's kind is refused.
    bytes[0] = 1;
    bytes[12] = 1;
    bytes[16] = 1;
    bytes[28..32].copy_from_slice(&1000000000u32.to_le_bytes());
    bytes[44] = 0xff;
    observe("tag", wide, || format!("{:?}", decode(&bytes).unwrap_err()));
    drop(bytes);

    // A bank whose second sound starts past 2^32: mono samples of 2^31 - 1
    // frames, then a sound of an unknown kind, then a valid noise.
    let blob = 4294967294usize;
    let mut head = vec![0, 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0, b'x', 0, 0];
    head.extend(8000u32.to_le_bytes());
    head.extend((blob as u32).to_le_bytes());
    let mut big = vec![0u8; head.len() + blob + 6 + 20];
    big[..head.len()].copy_from_slice(&head);
    let tail = head.len() + blob;
    big[tail..tail + 6].copy_from_slice(&[1, 0, 0, 0, b'y', 9]);
    observe("far kind", big.len(), || Audio::decode(&big).unwrap_err().to_string());
    big[tail + 5] = 5;
    big[tail + 6..tail + 10].copy_from_slice(&1.5f32.to_bits().to_le_bytes());
    observe("far bank", big.len(), || bank(&Audio::decode(&big).unwrap()));
    observe("far plain", big.len(), || {
        let audio = Audio::decode_plain(&big).unwrap();
        format!("{:?}", audio.sound_name(SoundId::named("y")))
    });
    big.push(0);
    observe("far trailing", big.len(), || Audio::decode(&big).unwrap_err().to_string());
    drop(big);

    // A name of 4 GiB and two bytes, a two-byte character across the first
    // 2^30 boundary: hashed, registered and listed.
    let mut text = vec![b'a'; (1usize << 32) + 2];
    text[(1 << 30) - 1] = 0xc3;
    text[1 << 30] = 0xa9;
    let name = String::from_utf8(text).unwrap();
    observe("long name", name.len(), || format!("{:?} {:?}", BusId::named(&name), SoundId::named(&name)));
    observe("long bus", name.len(), || {
        let audio = Audio::new().bus(&name);
        let listed: Vec<_> = audio.buses().map(|(id, n)| (id, n.len(), hash(n.as_bytes()))).collect();
        format!("{listed:?}")
    });
    drop(name);

    // Banks whose samples cross many output windows.
    for n in [1, 524287, 524288, 524289, 1500000] {
        observe("samples", n, || {
            let data: Vec<i16> = (0..n).map(|i| (i * 7919 % 65536) as u16 as i16).collect();
            let audio = Audio::new()
                .bus("music")
                .sound("pcm", Source::Samples(Samples::mono(8000, data)))
                .sound("tail", Source::Noise(Noise { seconds: 0.5, envelope: Envelope::default() }));
            let bytes = audio.encode();
            let back = Audio::decode(&bytes).unwrap();
            assert_eq!(back.encode(), bytes);
            format!("{} {} {}", bytes.len(), hash(&bytes), bank(&back))
        });
    }

    // Batches across many read windows and write steps.
    let kinds = [AudioKind::Silence, AudioKind::History, AudioKind::Rebuild];
    for n in [0, 1, 255, 256, 257, 2000000] {
        observe("stream", n, || {
            let batch = Batch {
                rate: 48000,
                hz: 60,
                first: 3,
                history: 9,
                commands: (0..n)
                    .map(|i| AudioCommand::at(Tick(i as u64 / 7), kinds[i % 3].clone()))
                    .collect(),
            };
            let bytes = encode(&batch);
            let back = decode(&bytes).unwrap();
            assert!(back == batch);
            let mut short = bytes.clone();
            short.pop();
            let mut bad = bytes.clone();
            *bad.last_mut().unwrap() = 255;
            let mut long = bytes.clone();
            long.push(0);
            format!(
                "{} {} {:?} {:?} {:?}",
                bytes.len(),
                hash(&bytes),
                decode(&short).map(|b| b.commands.len()),
                decode(&bad).map(|b| b.commands.len()),
                decode(&long).map(|b| b.commands.len())
            )
        });
    }
    // The audit's batches: 38,347,922 commands pass the old 32-bit buffer.
    for n in [38347921, 38347922] {
        observe("encode", n, || {
            let batch = Batch {
                rate: 48000,
                hz: 60,
                commands: vec![AudioCommand::at(Tick(0), AudioKind::Silence); n],
                ..Batch::default()
            };
            let bytes = encode(&batch);
            format!("{} {}", bytes.len(), hash(&bytes))
        });
    }
    // make_room only reserves: 2^31 frames and 2^27 commands pass the
    // K slice limit and still succeed; each overflow panics as Rust does.
    let room = Audio::new().bus("music").sound("hiss", Source::Noise(Noise { seconds: 0.5, envelope: Envelope::default() }));
    for (commands, ticks, frames) in [
        (0, 0, 0),
        (10, 4, 100),
        (0, 0, 1usize << 31),
        (134217728, 0, 0),
        (0, 1 << 28, 0),
        (0, 0, usize::MAX),
        (0, 0, 1 << 62),
        (usize::MAX, 0, 0),
        (1 << 60, 0, 0),
        (0, usize::MAX, 0),
        (usize::MAX, usize::MAX, usize::MAX),
    ] {
        reserving("room", frames, || {
            let mut mixer = Mixer::new(48000, &room);
            let mut spare = Rendered::default();
            mixer.make_room(commands, ticks, frames, &mut spare);
            let held = (
                spare.samples.capacity() >= frames * 2,
                spare.levels.len(),
                spare.levels.iter().all(|(_, l)| l.capacity() >= ticks),
                spare.sounds.capacity() >= commands + 256,
                spare.dropped.capacity() >= commands + 256,
                spare.late.capacity() >= commands + 256,
            );
            drop(spare);
            let voice = VoiceState {
                sound: SoundId::named("hiss"),
                bus: BusId::named("music"),
                gain: exact_game_core::Track::constant(0.5),
                pitch: exact_game_core::Track::constant(1.0),
                place: None,
            };
            let start = AudioKind::Start { key: VoiceKey::Instance(7), voice };
            let mut stream = Stream::begin(1, Tick(0), 48000, 60);
            mixer.push(&stream.batch([AudioCommand::at(Tick(0), start)])).unwrap();
            let mut out = Rendered::default();
            mixer.render(Tick(0)..Tick(2), 60, &mut out).unwrap();
            let bits: Vec<u8> = out.samples.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect();
            format!("{commands} {ticks} {held:?} {} {} {}", out.samples.len(), hash(&bits), out.sounds.len())
        });
    }
}
