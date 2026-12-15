// Shared by the stock packet generator and the integrated client.
use exact_game_asset::{
    catalogue,
    model_picture::Encoding,
    record::{self, Cut, ReadSeed, Rect},
    Catalogue, Cells, Entry, Kind, Place, Refused, Sampling,
};
fn status<T>(answer: &Result<T, Refused>) -> u32 {
    answer
        .as_ref()
        .err()
        .map_or(0, |e| e.code()[1..].parse().unwrap())
}
fn panic_kind<T>(f: impl FnOnce() -> T + std::panic::UnwindSafe) -> (u8, u64)
where
    T: Into<u64>,
{
    match std::panic::catch_unwind(f) {
        Ok(v) => (0, v.into()),
        Err(e) => {
            let text = e
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| e.downcast_ref::<&str>().copied())
                .unwrap_or("");
            (
                match text {
                    "attempt to multiply with overflow" => 1,
                    "attempt to add with overflow" => 2,
                    "chunk size must be non-zero" => 3,
                    "a picture record the reader refuses" => 4,
                    _ => 255,
                },
                0,
            )
        }
    }
}
pub fn run(mut send: impl FnMut(&str, &[u8])) {
    let grid = Cut::Grid { cols: 1, rows: 1 };
    let mut src: Vec<_> = (0u32..514).flat_map(u32::to_le_bytes).collect();
    src.extend([0, 1, 2]);
    for (height, extra) in [(1, 1), (1, 0), (1, 3), (1, 4), (1, 1027), (2, 3)] {
        if height == 2 {
            // A nonzero first component makes the first difference observable.
            src[0..4].copy_from_slice(&700u32.to_le_bytes());
        }
        let pixels = &src[..1028 * height + extra];
        let wire = record::write_picture([257, height as u32], Sampling::Nearest, 0, grid, pixels);
        send(
            "unpacked",
            &[
                &(pixels.len() as u32).to_le_bytes()[..],
                &(height as u32).to_le_bytes(),
                pixels,
                &wire,
            ]
            .concat(),
        );
    }
    let mut entry = Entry {
        handle: 1,
        digest: 1,
        group: 1,
        bytes: 1,
        kind: Kind::Picture,
        place: Place::Nearest,
        sampling: Sampling::Nearest,
        border: 0,
        layer: 0,
        origin: [0; 2],
        size: [4; 2],
        cells: Cells::Rects { first: 0, count: 2 },
        keepers: 0,
    };
    let rect = Rect {
        name: 7,
        x: 0,
        y: 0,
        w: 2,
        h: 2,
        pivot: [1, 1],
    };
    let cat = catalogue::write(
        4,
        [1, 0],
        &[entry],
        &[
            rect,
            Rect {
                name: 9,
                x: 2,
                ..rect
            },
        ],
    );
    let c = Catalogue::read(&cat).unwrap();
    entry.kind = Kind::Sound;
    for (mode, key, rects, y, border) in [
        (0, 0, false, 0, 0),
        (2, 0, false, 0, 0),
        (0, 1, true, 0, 0),
        (1, 9, true, 0, 0),
        (2, 0x80000009, true, 0, 0),
        (0, 1, false, u32::MAX - 2, 0),
        (0, 1, false, u32::MAX - 1, 0),
        (0, 0, false, 0, 1),
        (0, 0, false, 0, 2),
        (0, 0, false, 0, 3),
    ] {
        entry.border = border;
        entry.origin[1] = y;
        entry.cells = if rects {
            Cells::Rects { first: 0, count: 2 }
        } else {
            Cells::Grid([1, if y == 0 { 1 } else { 2 }])
        };
        let found = match mode {
            0 => c.rect(&entry, key),
            1 => c.named(&entry, key.into()),
            _ => c.frame(&entry, key),
        };
        let mut row = vec![mode, rects as u8, found.is_some() as u8];
        row.extend(key.to_le_bytes());
        row.extend(y.to_le_bytes());
        row.push(border as u8);
        if let Some(r) = found {
            row.extend(r.name.to_le_bytes());
            for v in [r.x, r.y, r.w, r.h, r.pivot[0] as u32, r.pivot[1] as u32] {
                row.extend(v.to_le_bytes())
            }
        }
        row.extend(&cat[92..]);
        send("manual", &row);
    }
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (seed, side, form, cols, rows) in [
        (ReadSeed::DecodedSizeUnchecked, u32::MAX, 1, 1u32, 1u32),
        (ReadSeed::WrappingSize, 1 << 31, 0, 1 << 31, 1 << 31),
        (ReadSeed::WrappingSize, 1 << 31, 0, 1 << 16, 1 << 15),
        (ReadSeed::DecodedSizeUnchecked, u32::MAX, 1, 1, 0),
    ] {
        let mut wire = b"EXAR\x01\x02\0\0".to_vec();
        for v in [side, side, form, cols, rows] {
            wire.extend(v.to_le_bytes())
        }
        let r = record::picture_seeded(&wire, seed);
        let mut row = vec![seed as u8 + 1];
        row.extend(status(&r).to_le_bytes());
        if let Ok(pic) = &r {
            // RF1. The first row is the exact seeded wire. Also exercise public
            // dimensions around the pitch limit without allocating 4 GiB.
            for (w, h) in [
                (side, side),
                ((1 << 31) - 1, (1 << 31) + 1),
                ((1 << 30) - 1, 1),
                (1 << 30, 1),
                ((1 << 30) + 1, 1),
                (1 << 29, 2),
            ] {
                let mut pic = *pic;
                pic.width = w;
                pic.height = h;
                let mut packet = vec![seed as u8 + 1];
                packet.extend(w.to_le_bytes());
                packet.extend(h.to_le_bytes());
                packet.extend(status(&pic.row_into(0, None, &mut [])).to_le_bytes());
                let (kind, all) = panic_kind(|| status(&pic.pixels_into(&mut [])));
                let status = match kind {
                    0 => all as u32,
                    1 => {
                        assert_eq!(panic_kind(|| pic.pixel_bytes() as u64).0, 1);
                        841 // checked usize multiplication panic
                    }
                    _ => panic!("unexpected pixel failure"),
                };
                packet.extend(status.to_le_bytes());
                packet.extend(&wire);
                send("wide", &packet);
            }
        }
        row.extend(r.map(|v| v.frames()).unwrap_or(0).to_le_bytes());
        row.extend(&wire);
        send("faultpic", &row);
    }
    let mut trailing = record::write_picture([1, 1], Sampling::Nearest, 0, grid, &[1, 2, 3, 4]);
    trailing.push(0xff);
    let seed = ReadSeed::LengthUnchecked;
    let picture = record::picture_seeded(&trailing, seed).unwrap();
    let mut packet = vec![seed as u8 + 1];
    packet.extend(0u32.to_le_bytes());
    packet.extend(picture.frames().to_le_bytes());
    packet.extend(trailing);
    send("faultpic", &packet);
    for (seed, channels, packed, count, body) in [
        (ReadSeed::ChannelsUnchecked, 2, 1, 1u32, &[7u8, 0][..]),
        (ReadSeed::LengthUnchecked, 1, 0, 1, &[7, 0, 9]),
        (ReadSeed::LengthUnchecked, 2, 1, 1, &[7, 0]),
        (ReadSeed::LengthUnchecked, 1, 1, 1, &[7, 0, 9]),
        (ReadSeed::ChannelsUnchecked, 2, 1, 3, &[7, 8, 9, 0, 1, 2]),
        (ReadSeed::LengthUnchecked, 2, 0, 2, &[7, 0, 9]),
        (ReadSeed::LengthUnchecked, 1, 0, 1, &[9]),
    ] {
        let mut wire = b"EXAR\x02\x02".to_vec();
        wire.extend([channels, packed]);
        wire.extend(1u32.to_le_bytes());
        wire.extend(count.to_le_bytes());
        wire.extend(body);
        let r = record::sound_seeded(&wire, seed);
        let mut row = vec![seed as u8 + 1, wire.len() as u8];
        row.extend(status(&r).to_le_bytes());
        row.extend(&wire);
        if let Ok(sound) = r {
            let mut samples = vec![0; sound.len()];
            sound.samples_into(&mut samples).unwrap();
            for s in samples {
                row.extend(s.to_le_bytes())
            }
        }
        send("faultsound", &row);
    }
    for len in [1024, 2048] {
        let (kind, _) = panic_kind(|| {
            record::write_picture([0, 2], Sampling::Nearest, 0, grid, &src[..len]).len() as u64
        });
        send("zerowidth", &[&[kind][..], &src[..len]].concat());
    }
    for enc in Encoding::PRIORITY {
        for n in [
            1_859_775_393u32,
            1_859_775_394,
            1_900_000_000,
            (1 << 31) - 1,
            1 << 31,
            u32::MAX,
        ] {
            for chain in [false, true] {
                let (kind, value) = panic_kind(|| {
                    if chain {
                        enc.chain_bytes(n) as u64
                    } else {
                        enc.level_bytes(n) as u64
                    }
                });
                let mut row = vec![enc as u8, chain as u8, kind];
                row.extend(n.to_le_bytes());
                row.extend(value.to_le_bytes());
                send("mipoverflow", &row);
            }
        }
    }
    std::panic::set_hook(hook);
}
