// Fixed-seed, native differential. The first failing case prints the full
// input, including its origin, legend or wire bytes, before unwinding.
use crate::{k, wire};
use exact_game_core::data::{self, Reader};
use exact_game_tiles::{Cell, Layer, Rect, TextError};

struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn coord(&mut self) -> i32 {
        match self.next() % 16 {
            0 => i32::MIN,
            1 => i32::MAX,
            2 => i32::MAX - 1,
            3 => i32::MAX - 2,
            4..=8 => (self.next() % 19) as i32 - 9,
            _ => self.next() as i32,
        }
    }
}

fn pack(c: Cell) -> i32 {
    i32::from(c.tile) | i32::from(c.flags) << 16
}

fn text(r: &mut Stream, i: usize) -> bool {
    let origin = [r.coord(), r.coord()];
    let symbols = ['.', '#', 'é', '中', '🚀', '\0', '\u{10ffff}', '\t'];
    let mut legend = Vec::new();
    for &ch in &symbols {
        let c = if ch == '.' {
            Cell::EMPTY
        } else {
            Cell {
                tile: r.next() as u16,
                flags: (r.next() & 15) as u8,
            }
        };
        legend.push((ch, c));
    }
    let mut bytes = Vec::new();
    let w = r.next() % 7;
    let h = r.next() % 5;
    for y in 0..h {
        let width = if i % 17 == 0 { r.next() % 7 } else { w };
        for _ in 0..width {
            let ch = symbols[(r.next() & 7) as usize];
            bytes.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
        }
        if y + 1 < h || r.next() & 1 == 0 {
            if r.next() & 1 == 0 {
                bytes.push(13)
            }
            bytes.push(10);
        }
    }
    match i % 24 {
        0 => bytes.push((i / 24) as u8),
        1 => bytes.extend_from_slice(&[0xed, 0xa0, 0x80]),
        2 => bytes.extend_from_slice(&[0xf4, 0x90, 0x80, 0x80]),
        3 => bytes.extend_from_slice(&[0xc0, 0x80]),
        4 => bytes.extend_from_slice(b"\r#"),
        5 => bytes.push(b'?'),
        6 => legend.push(legend[0]),
        7 => legend[0].0 = '\n',
        8 => legend[1].1.flags = (i / 24) as u8,
        9 => legend.clear(),
        10 => {
            bytes.pop();
        }
        11 => legend[0].0 = '\r',
        _ => (),
    }
    let book: Vec<u32> = legend
        .iter()
        .flat_map(|&(ch, c)| [ch as u32, pack(c) as u32])
        .collect();
    let mut writes = [0; 128];
    let actual = k::gt_parse(origin[0], origin[1], &bytes, &book, &mut writes);
    let fail = || format!("text case {i} origin={origin:?} bytes={bytes:?} legend={legend:?}");
    let n = actual.unwrap_or_else(|e| panic!("{} {e:?}", fail()));
    let stock = std::str::from_utf8(&bytes).map_err(|_| -5).and_then(|s| {
        Layer::from_text(origin, s, &legend).map_err(|e| match e {
            TextError::Legend => -1,
            TextError::Ragged => -2,
            TextError::Unknown => -3,
            TextError::Extent => -4,
        })
    });
    let accepted = stock.is_ok();
    let mut rows = Vec::new();
    let mut max = origin;
    let layer = match stock {
        Err(code) => {
            assert_eq!(n, code, "{}", fail());
            Layer::default()
        }
        Ok(layer) => {
            let s = std::str::from_utf8(&bytes).unwrap();
            let width = s.lines().next().unwrap_or("").chars().count();
            let height = s.lines().count();
            assert_eq!(n, (3 * width * height) as i64, "{}", fail());
            max = [origin[0] + width as i32, origin[1] + height as i32];
            for (j, triple) in writes[..n as usize].chunks_exact(3).enumerate() {
                let x = origin[0] + (j % width) as i32;
                let y = max[1] - 1 - (j / width) as i32;
                assert_eq!(triple, [x, y, pack(layer.get([x, y]))], "{} at {j}", fail());
            }
            for (key, cells) in layer.chunk_map().iter() {
                rows.extend_from_slice(key);
                rows.extend(cells.iter().copied().map(pack));
            }
            layer
        }
    };
    if !accepted {
        max = [origin[0].saturating_add(2), origin[1].saturating_add(2)]
    }
    let mut dst = [0; 192];
    let got = k::gt_spell(&rows, origin[0], origin[1], max[0], max[1], &book, &mut dst)
        .unwrap_or_else(|e| panic!("{} {e:?}", fail()));
    match layer.to_text(Rect { min: origin, max }, &legend) {
        Ok(v) => {
            assert_eq!(got, v.len() as i64, "{}", fail());
            assert_eq!(&dst[..v.len()], v.as_bytes(), "{}", fail());
        }
        Err(TextError::Unknown) => assert_eq!(got, -3, "{}", fail()),
        Err(e) => panic!("{} {e:?}", fail()),
    }
    accepted
}

fn binary(r: &mut Stream, i: usize) -> (bool, bool) {
    let mut bytes = [0u8; 405];
    for chunk in bytes[4..404].chunks_exact_mut(4) {
        chunk.copy_from_slice(&r.next().to_le_bytes())
    }
    bytes[0] = 2;
    bytes[14] = i as u8;
    let x = r.coord();
    let y = r.coord();
    bytes[4..8].copy_from_slice(&x.to_le_bytes());
    bytes[8..12].copy_from_slice(&y.to_le_bytes());
    if i % 3 == 0 {
        bytes[204..208].copy_from_slice(&x.to_le_bytes());
    }
    if i % 7 == 0 {
        bytes.copy_within(4..12, 204);
    }
    let n = match i % 16 {
        0 => 204 + (r.next() % 200) as usize,
        1 => {
            bytes[0] = 1;
            204
        }
        2 => 405,
        3 => {
            bytes[0] = 1;
            404
        }
        4 => {
            bytes[0] = 2;
            212
        }
        _ => 404,
    };
    let check = |src: &[u8]| {
        let mut reader = Reader::new(src);
        let got = wire::rows(&mut reader).and_then(|v| reader.finish().map(|_| v));
        let stock = data::decode::<Layer>(src);
        let fail = || format!("save case {i} bytes={src:?}");
        match (got, stock) {
            (Ok(rows), Ok(layer)) => {
                assert_eq!(rows.len(), 66 * layer.chunks(), "{}", fail());
                for (row, (key, cells)) in rows.chunks_exact(66).zip(layer.chunk_map().iter()) {
                    assert_eq!(&row[..2], key, "{}", fail());
                    assert_eq!(&row[2..], cells.map(pack), "{}", fail());
                }
                let mut cache = [0; 2];
                assert_eq!(
                    k::gt_digest(&rows, false, &mut cache).unwrap(),
                    layer.digest(false),
                    "{}",
                    fail()
                );
                true
            }
            (Err(a), Err(b)) => {
                assert_eq!(a, b, "{}", fail());
                false
            }
            (a, b) => panic!("{} got={a:?} stock error={:?}", fail(), b.err()),
        }
    };
    let saved = check(&bytes[..n]);
    // Every primary case has a complete first row. Include short initial
    // keys, malformed counts and truncated first payloads separately.
    if i % 8 == 0 {
        if i % 16 == 0 {
            bytes[..4].copy_from_slice(&r.next().to_le_bytes());
        }
        check(&bytes[..(r.next() % 204) as usize]);
    }
    let cell = &bytes[12..15];
    let packed = k::gt_cell_from(cell).unwrap();
    assert_eq!(
        packed,
        pack(data::decode::<Cell>(cell).unwrap()),
        "cell {i}: {cell:?}"
    );
    let mut encoded = [0; 3];
    assert!(k::gt_cell_to(packed, &mut encoded).unwrap());
    assert_eq!(cell, encoded, "cell {i}: {cell:?}");
    let malformed = &bytes[12..12 + (i % 5)];
    assert_eq!(
        k::gt_cell_from(malformed).unwrap() >= 0,
        data::decode::<Cell>(malformed).is_ok(),
        "cell {i}: {malformed:?}"
    );
    (saved, i % 8 == 0)
}

pub fn run() {
    let seed = 0x8ecd375fa1432d59;
    let mut rng = Stream(seed);
    let (mut text_ok, mut saves, mut extras, mut ran) = (0, 0, 0, 0);
    for i in 0..1_000_000 {
        text_ok += usize::from(text(&mut rng, i));
        let (valid, extra) = binary(&mut rng, i);
        saves += usize::from(valid);
        extras += usize::from(extra);
        ran += 1;
    }
    println!("{{\"seed\":\"{seed:016x}\",\"text\":{ran},\"text_ok\":{text_ok},\"spell\":{ran},\"save\":{ran},\"save_ok\":{saves},\"short_save\":{extras},\"cell\":{ran},\"cell_lengths\":{ran}}}");
}
