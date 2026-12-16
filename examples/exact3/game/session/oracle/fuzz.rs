use exact_game_core::data::{DecodeError, Reader};
use exact_game_input::Bindings;
use exact_game_session::{Clock, PlayerSettings};
use session_k::ffi;

const SEED: u64 = 0x5E55_10AA_C0DE_2026;
const DECODER_ITERS: u64 = 1_000_000;
const CLOCK_TRACES: u64 = 100_000;
const PAINT_ITERS: u64 = 10_000;
const CONTENT_ITERS: u64 = 1_000_000;

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn u32(&mut self) -> u32 {
        self.next_u64() as u32
    }
    fn u8(&mut self) -> u8 {
        self.next_u64() as u8
    }
    fn range(&mut self, limit: usize) -> usize {
        (self.next_u64() as usize) % limit
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.range(items.len())]
    }
}

fn push_utf8_piece(rng: &mut Rng, out: &mut Vec<u8>, allow_invalid: bool) {
    match rng.range(if allow_invalid { 14 } else { 8 }) {
        0 => out.extend_from_slice(b""),
        1 => out.push(rng.u8() & 0x7f),
        2 => out.push(*rng.pick(&[0u8, 1, 7, 8, 9, 10, 11, 12, 13, 27, 31, 127])),
        3 => out.extend_from_slice(b"\r\n\t "),
        4 => out.extend_from_slice("\u{0080}\u{07ff}".as_bytes()),
        5 => out.extend_from_slice("\u{0800}\u{d7ff}\u{e000}\u{ffff}".as_bytes()),
        6 => out.extend_from_slice("\u{10000}\u{10ffff}".as_bytes()),
        7 => {
            let n = rng.range(12);
            for _ in 0..n {
                out.push(0x20 + (rng.u8() % 95));
            }
        }
        8 => out.push(0x80 | (rng.u8() & 0x3f)),
        9 => out.extend_from_slice(&[0xc0, 0xaf]),
        10 => out.extend_from_slice(&[0xed, 0xa0, 0x80]),
        11 => out.extend_from_slice(&[0xf4, 0x90, 0x80, 0x80]),
        12 => out.extend_from_slice(&[0xe2, 0x82]),
        _ => {
            let n = 1 + rng.range(8);
            for _ in 0..n {
                out.push(rng.u8());
            }
        }
    }
}

fn settings_err_text(code: u32) -> &'static str {
    match code {
        1 => "the header or version differs",
        2 => "the bytes end early",
        3 => "the bindings flag is neither zero nor one",
        4 => "bindings are not UTF-8",
        5 => "absent bindings have bytes",
        6 => "the volume count exceeds the bytes left",
        7 => "bytes follow the last volume",
        _ => "",
    }
}

fn k_decode_settings(
    bytes: &[u8],
    rows: &mut Vec<u64>,
) -> Result<(Option<Bindings>, Vec<(u64, u16)>), (String, String)> {
    let header = ffi::gs_settings_header(bytes).unwrap();
    let parsed = if header.error == 0 && header.present != 0 {
        let s = std::str::from_utf8(&bytes[14..header.end as usize]).unwrap();
        Bindings::parse(s).map(Some)
    } else {
        Ok(None)
    };
    let bindings = match ffi::gs_binding_result(&header, parsed.is_err()).unwrap() {
        0 => parsed.unwrap(),
        10 => {
            let msg = parsed.unwrap_err().to_string();
            return Err((
                "E0184".into(),
                format!("player settings are invalid ({msg}); fix: keep settings bytes this engine wrote"),
            ));
        }
        code => {
            let why = settings_err_text(code);
            return Err((
                "E0184".into(),
                format!("player settings are invalid ({why}); fix: keep settings bytes this engine wrote"),
            ));
        }
    };
    let need = bytes.len() / 10 * 2;
    if rows.len() < need {
        rows.resize(need, 0);
    }
    let result = ffi::gs_decode_volumes(bytes, &header, &mut rows[..need]).unwrap();
    match result.error {
        0 => {
            let vols = rows[..(result.count as usize) * 2]
                .chunks_exact(2)
                .map(|p| (p[0], p[1] as u16))
                .collect();
            Ok((bindings, vols))
        }
        8 => Err((
            "E0189".into(),
            format!(
                "volume {} for bus {:#018x} is over 1000; fix: use a level from 0 through 1000",
                result.level, result.bus
            ),
        )),
        code => {
            let why = settings_err_text(code);
            Err((
                "E0184".into(),
                format!("player settings are invalid ({why}); fix: keep settings bytes this engine wrote"),
            ))
        }
    }
}

fn gen_settings_input(rng: &mut Rng, buf: &mut Vec<u8>) {
    buf.clear();
    let mode = rng.range(10);
    if mode == 0 {
        let n = rng.range(48);
        for _ in 0..n {
            buf.push(rng.u8());
        }
        return;
    }
    if mode == 1 {
        buf.extend_from_slice(b"EXACT3PS\x01");
        let i = rng.range(9);
        buf[i] = rng.u8();
        let extra = rng.range(24);
        for _ in 0..extra {
            buf.push(rng.u8());
        }
        return;
    }
    buf.extend_from_slice(b"EXACT3PS\x01");
    let flag = match rng.range(6) {
        0 | 1 => 0u8,
        2 | 3 => 1u8,
        4 => 2u8,
        _ => rng.u8(),
    };
    buf.push(flag);
    let mut text = Vec::new();
    match rng.range(8) {
        0 => {}
        1 => text.extend_from_slice(b"bindings 1\n"),
        2 => text.extend_from_slice(b"bindings 1\naction move = key W\n"),
        3 => text.extend_from_slice(b"bindings 1\n# comment\n\naction jump = key Space\n"),
        4 => text.extend_from_slice(b"bad syntax = ???\n"),
        5 => {
            let pieces = 1 + rng.range(4);
            for _ in 0..pieces {
                push_utf8_piece(rng, &mut text, true);
            }
        }
        6 => {
            let pieces = 1 + rng.range(3);
            for _ in 0..pieces {
                push_utf8_piece(rng, &mut text, false);
            }
        }
        _ => text.extend_from_slice(b"\xff\xfe"),
    }
    let declared_len = match rng.range(10) {
        0 => text.len().saturating_add(1 + rng.range(20)) as u32,
        1 => u32::MAX,
        _ => text.len() as u32,
    };
    buf.extend_from_slice(&declared_len.to_le_bytes());
    buf.extend_from_slice(&text);
    let vol_count = rng.range(6);
    let declared_vols = match rng.range(12) {
        0 => (vol_count + 1 + rng.range(5)) as u32,
        1 => u32::MAX,
        _ => vol_count as u32,
    };
    buf.extend_from_slice(&declared_vols.to_le_bytes());
    for _ in 0..vol_count {
        let bus = match rng.range(6) {
            0 => 0u64,
            1 => 1,
            2 => 2,
            3 => u64::MAX,
            _ => rng.next_u64(),
        };
        let level = match rng.range(6) {
            0 => 0u16,
            1 => 1000,
            2 => 1001,
            3 => u16::MAX,
            _ => (rng.u32() % 1100) as u16,
        };
        buf.extend_from_slice(&bus.to_le_bytes());
        buf.extend_from_slice(&level.to_le_bytes());
    }
    match rng.range(8) {
        0 => {
            let cut = rng.range(buf.len() + 1);
            buf.truncate(cut);
        }
        1 => {
            let trail = 1 + rng.range(5);
            for _ in 0..trail {
                buf.push(rng.u8());
            }
        }
        _ => {}
    }
}

fn fuzz_settings(rng: &mut Rng) -> (u64, u64) {
    let bad = ffi::gs_settings_prefix(b"BADMAGIC!\x00\x00\x00\x00\x00", 5_000_000_000).unwrap();
    assert_eq!(bad.error, 1, "large bad-magic refusal order");
    let flag = ffi::gs_settings_prefix(b"EXACT3PS\x01\x05\x00\x00\x00\x00", 5_000_000_000).unwrap();
    assert_eq!(flag.error, 3, "large bad-flag refusal order");
    let ok = ffi::gs_settings_prefix(b"EXACT3PS\x01\x00\x00\x00\x00\x00", 5_000_000_000).unwrap();
    assert_eq!((ok.error, ok.end), (0, 0), "large valid prefix");
    let vh = ffi::gs_volume_header(&500_000_000u32.to_le_bytes(), 5_000_000_004).unwrap();
    assert_eq!((vh.error, vh.count), (0, 500_000_000), "large volume header");
    let vh_over = ffi::gs_volume_header(&500_000_001u32.to_le_bytes(), 5_000_000_004).unwrap();
    assert_eq!(vh_over.error, 6, "large volume header overflow");

    let mut buf = Vec::with_capacity(256);
    let mut rows = Vec::with_capacity(64);
    let mut enc_dst = Vec::with_capacity(256);
    let mut ok_count = 0u64;
    let mut err_count = 0u64;
    for case in 0..DECODER_ITERS {
        gen_settings_input(rng, &mut buf);
        let rust = PlayerSettings::decode(&buf);
        let k = k_decode_settings(&buf, &mut rows);
        match (rust, k) {
            (Ok(r_val), Ok((k_bind, k_vols))) => {
                ok_count += 1;
                let r_vols: Vec<(u64, u16)> =
                    r_val.volumes().iter().map(|v| (v.bus, v.level)).collect();
                if r_val.bindings() != k_bind.as_ref() || r_vols != k_vols {
                    eprintln!("MISMATCH settings_decode ok case={case} seed={SEED:#x} bytes={buf:?}");
                    std::process::exit(1);
                }
                let r_enc = r_val.encode();
                let text = k_bind.as_ref().map(Bindings::to_text);
                let tb = text.as_deref().unwrap_or("").as_bytes();
                let words: Vec<u64> = k_vols.iter().flat_map(|&(b, l)| [b, l as u64]).collect();
                let size = ffi::gs_settings_capacity(tb.len() as u64, k_vols.len() as u64).unwrap();
                enc_dst.resize(size as usize, 0);
                let written =
                    ffi::gs_encode_settings(&mut enc_dst, text.is_some() as u32, tb, &words)
                        .unwrap();
                if written != size || enc_dst[..written as usize] != r_enc[..] {
                    eprintln!(
                        "MISMATCH settings_encode case={case} seed={SEED:#x} rust={r_enc:?} k={:?}",
                        &enc_dst[..written as usize]
                    );
                    std::process::exit(1);
                }
            }
            (Err(r_err), Err((k_code, k_msg))) => {
                err_count += 1;
                if r_err.code() != k_code || r_err.to_string() != k_msg {
                    eprintln!(
                        "MISMATCH settings_decode err case={case} seed={SEED:#x} bytes={buf:?}\n  rust=({}, {})\n  k=({k_code}, {k_msg})",
                        r_err.code(),
                        r_err
                    );
                    std::process::exit(1);
                }
            }
            (r, k) => {
                eprintln!("MISMATCH settings_decode variant case={case} seed={SEED:#x} bytes={buf:?}\n  rust={r:?}\n  k={k:?}");
                std::process::exit(1);
            }
        }
    }
    (ok_count, err_count)
}

#[derive(Debug, PartialEq, Eq)]
enum OriginErr {
    End(usize),
    Count(usize),
    Len(usize),
}

fn rust_origin_supplied(bytes: &[u8]) -> Result<(Vec<(u64, Vec<u8>)>, &[u8]), OriginErr> {
    let map_err = |e: DecodeError| match e {
        DecodeError::End { at } => OriginErr::End(at),
        DecodeError::Invalid {
            at,
            what: "a count within the bytes",
        } => OriginErr::Count(at),
        DecodeError::Invalid {
            at,
            what: "a length within the bytes",
        } => OriginErr::Len(at),
        other => panic!("unexpected DecodeError: {other:?}"),
    };
    let mut r = Reader::new(bytes);
    let count = r.count().map_err(map_err)?;
    let mut rows = Vec::with_capacity(count);
    for _ in 0..count {
        let key = r.u64().map_err(map_err)?;
        let data = r.bytes().map_err(map_err)?.to_vec();
        rows.push((key, data));
    }
    Ok((rows, r.rest()))
}

fn k_origin_supplied(bytes: &[u8]) -> Result<(Vec<(u64, Vec<u8>)>, &[u8]), OriginErr> {
    let mut rows = Vec::new();
    let mut row = ffi::gs_content_row(bytes, 0, 0, true).unwrap();
    loop {
        let at = row.at as usize;
        match row.tag {
            0 => return Ok((rows, &bytes[row.end as usize..])),
            1 => return Err(OriginErr::End(at)),
            2 => return Err(OriginErr::Count(at)),
            3 => return Err(OriginErr::Len(at)),
            4 => {
                rows.push((row.key, bytes[row.first as usize..row.end as usize].to_vec()));
                row = ffi::gs_content_row(bytes, row.end, row.left, false).unwrap();
            }
            tag => panic!("unexpected gs_content_row tag {tag}"),
        }
    }
}

fn gen_origin_input(rng: &mut Rng, buf: &mut Vec<u8>) {
    buf.clear();
    let mode = rng.range(10);
    if mode == 0 {
        let n = rng.range(48);
        for _ in 0..n {
            buf.push(rng.u8());
        }
        return;
    }
    let count = rng.range(5);
    let declared = match rng.range(10) {
        0 => (count + 1 + rng.range(8)) as u32,
        1 => u32::MAX,
        _ => count as u32,
    };
    buf.extend_from_slice(&declared.to_le_bytes());
    for _ in 0..count {
        buf.extend_from_slice(&rng.next_u64().to_le_bytes());
        let mut payload = Vec::new();
        push_utf8_piece(rng, &mut payload, true);
        let plen = match rng.range(12) {
            0 => (payload.len() + 1 + rng.range(16)) as u32,
            1 => u32::MAX,
            _ => payload.len() as u32,
        };
        buf.extend_from_slice(&plen.to_le_bytes());
        buf.extend_from_slice(&payload);
    }
    let rest_len = rng.range(12);
    for _ in 0..rest_len {
        buf.push(rng.u8());
    }
    if rng.range(5) == 0 {
        let cut = rng.range(buf.len() + 1);
        buf.truncate(cut);
    }
}

fn fuzz_origin(rng: &mut Rng) -> (u64, u64) {
    let mut buf = Vec::with_capacity(256);
    let mut blob = Vec::with_capacity(256);
    let mut ok_count = 0u64;
    let mut err_count = 0u64;
    for case in 0..DECODER_ITERS {
        gen_origin_input(rng, &mut buf);
        let rust = rust_origin_supplied(&buf);
        let k = k_origin_supplied(&buf);
        if rust != k {
            eprintln!("MISMATCH origin_supplied case={case} seed={SEED:#x} bytes={buf:?}\n  rust={rust:?}\n  k={k:?}");
            std::process::exit(1);
        }
        if rust.is_ok() {
            ok_count += 1;
        } else {
            err_count += 1;
        }

        blob.clear();
        let prefix_len = rng.range(16);
        for _ in 0..prefix_len {
            blob.push(rng.u8());
        }
        blob.extend_from_slice(&buf);
        let trailer = match rng.range(6) {
            0 => buf.len() as u32,
            1 => (blob.len() + 1) as u32,
            2 => 0,
            3 => u32::MAX,
            _ => rng.u32(),
        };
        if rng.range(8) != 0 {
            blob.extend_from_slice(&trailer.to_le_bytes());
        }
        let at = blob.len().saturating_sub(4);
        let n = blob[at..].try_into().map_or(0, u32::from_le_bytes) as usize;
        let rust_save = at.checked_sub(n).map(|s| s as u64);
        let k_save_raw = ffi::gs_split_blob(&blob).unwrap();
        let k_save = if k_save_raw > u32::MAX as u64 {
            None
        } else {
            Some(k_save_raw)
        };
        let k_tail_raw = ffi::gs_split_blob_tail(&blob[at..], blob.len() as u64).unwrap();
        let k_tail = if k_tail_raw == u64::MAX {
            None
        } else {
            Some(k_tail_raw)
        };
        if rust_save != k_save || rust_save != k_tail {
            eprintln!(
                "MISMATCH origin_split case={case} seed={SEED:#x} blob={blob:?}\n  rust={rust_save:?}\n  k={k_save:?}\n  tail={k_tail:?}"
            );
            std::process::exit(1);
        }
    }
    (ok_count, err_count)
}

fn gen_f32(rng: &mut Rng) -> f32 {
    const SPECIAL: &[u32] = &[
        0x0000_0000,
        0x8000_0000,
        0x0000_0001,
        0x8000_0001,
        0x007f_ffff,
        0x0080_0000,
        0x38d1_b717,
        0x38d1_b716,
        0x38d1_b718,
        0x3f00_0000,
        0x3f80_0000,
        0xbf80_0000,
        0x4b80_0000,
        0x4b80_0001,
        0x5a0e_1bca,
        0x5a0e_1bc9,
        0x5a0e_1bcb,
        0x7f7f_ffff,
        0xff7f_ffff,
        0x7f80_0000,
        0xff80_0000,
        0x7fc0_0000,
        0xffc0_0001,
    ];
    match rng.range(4) {
        0 => f32::from_bits(*rng.pick(SPECIAL)),
        1 => (rng.u32() as i32 as f32) * 0.25,
        2 => {
            let exp = (rng.u32() % 256) << 23;
            let sign = (rng.u32() & 1) << 31;
            let mant = rng.u32() & 0x7f_ffff;
            f32::from_bits(sign | exp | mant)
        }
        _ => f32::from_bits(rng.u32()),
    }
}

fn rust_report_bytes(
    tick: u64,
    phase: f32,
    pixels: [u32; 2],
    rects: &[[f32; 4]],
    colours: &[([u8; 4], u32, f32)],
    binary: bool,
) -> Vec<u8> {
    if binary {
        let mut out = vec![1];
        out.extend(pixels[0].to_le_bytes());
        out.extend(pixels[1].to_le_bytes());
        out.extend(tick.to_le_bytes());
        out.extend(phase.to_bits().to_le_bytes());
        out.extend((rects.len() as u32).to_le_bytes());
        for rect in rects {
            for v in rect {
                out.extend(v.to_bits().to_le_bytes());
            }
        }
        out.extend((colours.len() as u32).to_le_bytes());
        for &(rgba, count, perim) in colours {
            out.extend(rgba);
            out.extend(count.to_le_bytes());
            out.extend(perim.to_bits().to_le_bytes());
        }
        return out;
    }
    let rectangles: Vec<_> = rects.iter().map(|r| format!("{r:?}")).collect();
    let cols: Vec<_> = colours
        .iter()
        .map(|(rgba, count, perim)| {
            format!("{{\"rgba\":{rgba:?},\"pixels\":{count},\"perimeter\":{perim}}}")
        })
        .collect();
    let json = format!(
        "{{\"tick\":{tick},\"phase\":{phase},\"pixels\":{pixels:?},\"rectangles\":[{}],\"colours\":[{}]}}",
        rectangles.join(","),
        cols.join(",")
    );
    let mut out = Vec::with_capacity(json.len() + 1);
    out.push(0);
    out.extend(json.bytes());
    out
}

fn fuzz_report_bytes(rng: &mut Rng) -> (u64, u64) {
    let mut dst = vec![0u8; 2048];
    let mut rects_f = Vec::with_capacity(3);
    let mut rects_u = Vec::with_capacity(12);
    let mut cols_r = Vec::with_capacity(3);
    let mut cols_u = Vec::with_capacity(6);
    let mut json_count = 0u64;
    let mut bin_count = 0u64;

    for case in 0..DECODER_ITERS {
        let tick = rng.next_u64();
        let phase = gen_f32(rng);
        let w = rng.u32();
        let h = rng.u32();
        let nr = rng.range(3);
        let nc = rng.range(3);
        rects_f.clear();
        rects_u.clear();
        for _ in 0..nr {
            let r = [gen_f32(rng), gen_f32(rng), gen_f32(rng), gen_f32(rng)];
            rects_f.push(r);
            rects_u.extend(r.map(f32::to_bits));
        }
        cols_r.clear();
        cols_u.clear();
        for _ in 0..nc {
            let rgba = [rng.u8(), rng.u8(), rng.u8(), rng.u8()];
            let px = rng.u32();
            let perim = gen_f32(rng);
            cols_r.push((rgba, px, perim));
            cols_u.push(u32::from_be_bytes(rgba) as u64);
            cols_u.push(((px as u64) << 32) | perim.to_bits() as u64);
        }
        let binary = case % 10 == 0;
        let rust = rust_report_bytes(tick, phase, [w, h], &rects_f, &cols_r, binary);
        let n = ffi::gs_report_bytes(
            tick,
            phase.to_bits(),
            w,
            h,
            &rects_u,
            &cols_u,
            binary,
            &mut dst,
        )
        .unwrap();
        if n as usize != rust.len() || dst[..n as usize] != rust[..] {
            eprintln!(
                "MISMATCH report_bytes case={case} seed={SEED:#x} binary={binary} phase={phase:?} ({:#x})\n  rust={:?}\n  k={:?}",
                phase.to_bits(),
                String::from_utf8_lossy(&rust),
                String::from_utf8_lossy(&dst[..n as usize])
            );
            std::process::exit(1);
        }
        if binary {
            bin_count += 1;
        } else {
            json_count += 1;
        }
    }
    (json_count, bin_count)
}

fn fuzz_report_paint(rng: &mut Rng) -> u64 {
    let big_w: u32 = 16_777_217;
    let mut big_plane = vec![0u64; big_w as usize];
    let left = 16_777_215.0f32;
    let right = 16_777_218.0f32;
    let tint = 0x1122_3344u32;
    assert!(ffi::gs_paint(&mut big_plane, big_w, 1, left, 0.0, right, 1.0, 1.0, tint).unwrap());
    let rust_x0 = (left - 0.5).ceil().max(0.) as u32;
    let rust_x1 = (right - 0.5).ceil().max(0.).min(big_w as f32) as u32;
    assert_eq!((rust_x0, rust_x1), (16_777_214, 16_777_216));
    assert_eq!(big_plane[16_777_215] as u32, tint, "pixel 2^24-1 painted");
    assert_eq!(big_plane[16_777_216], 0, "pixel 2^24 must stay unpainted");

    let mut r_plane = Vec::new();
    let mut k_plane = Vec::new();
    for case in 0..PAINT_ITERS {
        let w = rng.range(17) as u32;
        let h = rng.range(17) as u32;
        let len = (w * h) as usize;
        r_plane.clear();
        r_plane.resize(len, 0u64);
        k_plane.clear();
        k_plane.resize(len, 0u64);
        let draws = 1 + rng.range(4);
        for _ in 0..draws {
            let rect = [
                gen_f32(rng).clamp(-32.0, 32.0),
                gen_f32(rng).clamp(-32.0, 32.0),
                gen_f32(rng).clamp(-32.0, 32.0),
                gen_f32(rng).clamp(-32.0, 32.0),
            ];
            let [l, t, r, b] = if rng.range(6) == 0 {
                [gen_f32(rng), gen_f32(rng), gen_f32(rng), gen_f32(rng)]
            } else {
                rect
            };
            let depth = gen_f32(rng);
            let tint = rng.u32();
            let rp = 2.0f32 * ((r - l).abs() + (b - t).abs());
            let kp = ffi::gs_perimeter(l, t, r, b).unwrap();
            let perim_ok = (rp.is_nan() && kp.is_nan()) || rp.to_bits() == kp.to_bits();
            if !perim_ok {
                eprintln!(
                    "MISMATCH report_perimeter case={case} seed={SEED:#x} rect={:?} rust={rp:?} k={kp:?}",
                    [l, t, r, b]
                );
                std::process::exit(1);
            }
            let x0 = (l - 0.5).ceil().max(0.) as u32;
            let x1 = (r - 0.5).ceil().max(0.).min(w as f32) as u32;
            let y0 = (t - 0.5).ceil().max(0.) as u32;
            let y1 = (b - 0.5).ceil().max(0.).min(h as f32) as u32;
            let val = ((depth.to_bits() as u64) << 32) | tint as u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * w + x) as usize;
                    if depth >= f32::from_bits((r_plane[i] >> 32) as u32) {
                        r_plane[i] = val;
                    }
                }
            }
            assert!(ffi::gs_paint(&mut k_plane, w, h, l, t, r, b, depth, tint).unwrap());
        }
        if r_plane != k_plane {
            eprintln!("MISMATCH report_paint case={case} seed={SEED:#x} dims=({w},{h})");
            std::process::exit(1);
        }
    }
    PAINT_ITERS + 1
}

fn fuzz_refusal(rng: &mut Rng) -> (u64, u64) {
    let mut code = Vec::with_capacity(32);
    let mut sentence = Vec::with_capacity(64);
    let mut dst = vec![0u8; 256];
    let mut valid = 0u64;
    let mut invalid = 0u64;
    for case in 0..DECODER_ITERS {
        code.clear();
        sentence.clear();
        let p1 = 1 + rng.range(3);
        let p2 = 1 + rng.range(4);
        for _ in 0..p1 {
            push_utf8_piece(rng, &mut code, true);
        }
        for _ in 0..p2 {
            push_utf8_piece(rng, &mut sentence, true);
        }
        let cap = match rng.range(10) {
            0 => (code.len() + sentence.len() + 1).min(dst.len()),
            1 => (code.len() + sentence.len() + 2).min(dst.len()),
            _ => dst.len(),
        };
        let rust = match (std::str::from_utf8(&code), std::str::from_utf8(&sentence)) {
            (Ok(c), Ok(s)) if c.len() + 2 + s.len() <= cap => {
                valid += 1;
                Some(format!("{c}: {s}").into_bytes())
            }
            _ => {
                invalid += 1;
                None
            }
        };
        let n = ffi::gs_refusal(&code, &sentence, &mut dst[..cap]).unwrap();
        let k = if n == 0 {
            None
        } else {
            Some(dst[..n as usize].to_vec())
        };
        if rust != k {
            eprintln!("MISMATCH refusal case={case} seed={SEED:#x} code={code:?} sentence={sentence:?} cap={cap}\n  rust={rust:?}\n  k={k:?}");
            std::process::exit(1);
        }
    }
    (valid, invalid)
}

fn check_clock_state(case: u64, step: usize, r: &Clock, k: &ffi::GsClock) {
    let r_hz = r.hz();
    let k_hz = ffi::gs_clock_hz(k).unwrap();
    let r_rest = r.resting();
    let k_rest = ffi::gs_clock_resting(k).unwrap() != 0;
    let r_per = r.period().as_nanos() as u64;
    let k_per = ffi::gs_clock_period(k).unwrap();
    let r_next = r.until_next().as_nanos() as u64;
    let k_next = ffi::gs_clock_until_next(k).unwrap();
    if (r_hz, r_rest, r_per, r_next) != (k_hz, k_rest, k_per, k_next) {
        eprintln!(
            "MISMATCH clock state case={case} step={step} seed={SEED:#x}\n  rust=({r_hz},{r_rest},{r_per},{r_next})\n  k=({k_hz},{k_rest},{k_per},{k_next})"
        );
        std::process::exit(1);
    }
}

fn fuzz_clock(rng: &mut Rng) -> u64 {
    {
        let jump = (1u64 << 32) + u32::MAX as u64;
        let mut k_big = ffi::gs_clock_live(u32::MAX, 18_446_744_073).unwrap();
        assert_eq!(ffi::gs_clock_due(&mut k_big, 0).unwrap(), 0);
        assert_eq!(ffi::gs_clock_due(&mut k_big, jump).unwrap(), 18_446_744_073);
        let mut r = Clock::live(u32::MAX, 10_000);
        let mut k = ffi::gs_clock_live(u32::MAX, 10_000).unwrap();
        for (step, now) in [(0, 0u64), (1, jump), (2, jump + 1_000_000_000)] {
            let (rn, rp) = r.due(now);
            let kn = ffi::gs_clock_due(&mut k, now).unwrap();
            let kp = f32::from_bits(ffi::gs_clock_phase(&k).unwrap());
            assert_eq!((rn, rp.to_bits()), (kn, kp.to_bits()), "carry witness step {step}");
            check_clock_state(u64::MAX, step, &r, &k);
        }
    }

    let mut steps_total = 5u64;
    const RATES: &[u32] = &[0, 1, 24, 30, 60, 120, 240, 1_000, 1_000_000_000, u32::MAX];
    const CAPS: &[u64] = &[0, 1, 2, 4, 10, 60, 500, 10_000];
    for case in 0..CLOCK_TRACES {
        let hz = if rng.range(3) == 0 {
            *rng.pick(RATES)
        } else {
            rng.u32()
        };
        let cap = if rng.range(3) == 0 {
            *rng.pick(CAPS)
        } else {
            1 + (rng.next_u64() % 10_000)
        };
        let (mut r, mut k) = if hz == 0 || cap == 0 {
            (Clock::default(), ffi::gs_clock_live(hz, cap).unwrap())
        } else {
            (Clock::live(hz, cap), ffi::gs_clock_live(hz, cap).unwrap())
        };
        let mut now = match rng.range(4) {
            0 => 0u64,
            1 => u64::MAX - 10_000_000_000,
            _ => rng.next_u64(),
        };
        let ops = 3 + rng.range(6);
        for step in 0..ops {
            steps_total += 1;
            match rng.range(7) {
                0..=3 => {
                    now = match rng.range(5) {
                        0 => now.wrapping_add(rng.next_u64() % 200_000_000),
                        1 => now.saturating_add(rng.next_u64() % 10_000_000_000),
                        2 => now.saturating_sub(rng.next_u64() % 100_000_000),
                        3 => now.saturating_add((1u64 << 32) + rng.u32() as u64),
                        _ => rng.next_u64(),
                    };
                    let (rn, rp) = r.due(now);
                    let kn = ffi::gs_clock_due(&mut k, now).unwrap();
                    let kp = f32::from_bits(ffi::gs_clock_phase(&k).unwrap());
                    if rn != kn || rp.to_bits() != kp.to_bits() {
                        eprintln!(
                            "MISMATCH clock due case={case} step={step} seed={SEED:#x} hz={hz} cap={cap} now={now}\n  rust=({rn}, {rp:?})\n  k=({kn}, {kp:?})"
                        );
                        std::process::exit(1);
                    }
                }
                4 => {
                    let moving = rng.range(2) == 1;
                    let rb = r.rest(moving);
                    let kb = ffi::gs_clock_rest(&mut k, moving as u32).unwrap() != 0;
                    if rb != kb {
                        eprintln!("MISMATCH clock rest case={case} step={step} seed={SEED:#x}");
                        std::process::exit(1);
                    }
                }
                5 => {
                    r.suspend();
                    ffi::gs_clock_suspend(&mut k).unwrap();
                }
                _ => {
                    r.stop();
                    ffi::gs_clock_stop(&mut k).unwrap();
                }
            }
            check_clock_state(case, step, &r, &k);
        }
    }
    steps_total
}

// The pinned Session::with_content body, extracted by policies.harvest.
include!("with_content.rs");

fn fuzz_with_content(rng: &mut Rng) -> (u64, u64) {
    let (mut rows_total, mut refusals) = (0u64, 0u64);
    let mut save = Vec::new();
    let mut pieces: Vec<Vec<u8>> = Vec::new();
    for case in 0..CONTENT_ITERS {
        save.clear();
        let n = match rng.range(4) { 0 => 0, 1 => rng.range(4), _ => rng.range(64) };
        for _ in 0..n { save.push(rng.u8()); }
        pieces.clear();
        for _ in 0..rng.range(7) {
            let len = match rng.range(16) {
                0 => 0,
                1 if case % 1000 == 0 => 70_000 + rng.range(4096),
                _ => rng.range(40),
            };
            let mut b: Vec<u8> = (0..len).map(|_| rng.u8()).collect();
            if !pieces.is_empty() && rng.range(5) == 0 {
                b = pieces[rng.range(pieces.len())].clone();
            }
            pieces.push(b);
        }
        let source = exact_game_core::Content::default();
        for p in &pieces { source.add(p.clone()); }
        let (mut digests, mut ends, mut payload) = (Vec::new(), Vec::new(), Vec::new());
        source.each(|d, b| { digests.push(d); payload.extend_from_slice(b); ends.push(payload.len() as u32); });
        rows_total += digests.len() as u64;
        let rust = with_content(&save, source);
        let need = ffi::gs_with_content_size(save.len() as u32, digests.len() as u32, payload.len() as u32).unwrap();
        let mut k = vec![0xa5u8; need as usize];
        let ok = ffi::gs_with_content(&save, &digests, &ends, &payload, &mut k).unwrap();
        if !ok || k != rust {
            eprintln!("MISMATCH with_content case={case} seed={SEED:#x} save={save:?} pieces={pieces:?}\n  rust={rust:?}\n  k={k:?}");
            std::process::exit(1);
        }
        // K's own guards: a wrong size or a row end out of order writes nothing.
        if case % 16 == 0 {
            let mut short = vec![0x5au8; (need as usize).saturating_sub(1 + rng.range(3))];
            let before = short.clone();
            if ffi::gs_with_content(&save, &digests, &ends, &payload, &mut short).unwrap() || short != before {
                eprintln!("MISMATCH with_content short dst case={case}");
                std::process::exit(1);
            }
            refusals += 1;
            if ends.len() >= 2 && ends[0] > 0 {
                let mut bad = ends.clone();
                bad.swap(0, 1);
                if bad != ends {
                    let mut out = vec![0x5au8; need as usize];
                    if ffi::gs_with_content(&save, &digests, &bad, &payload, &mut out).unwrap() || out.iter().any(|&b| b != 0x5a) {
                        eprintln!("MISMATCH with_content unordered ends case={case}");
                        std::process::exit(1);
                    }
                    refusals += 1;
                }
            }
        }
    }
    (rows_total, refusals)
}

fn main() {
    let mut rng = Rng(SEED);
    let (s_ok, s_err) = fuzz_settings(&mut rng);
    let (o_ok, o_err) = fuzz_origin(&mut rng);
    let (r_json, r_bin) = fuzz_report_bytes(&mut rng);
    let paint_cases = fuzz_report_paint(&mut rng);
    let (ref_ok, ref_err) = fuzz_refusal(&mut rng);
    let clock_steps = fuzz_clock(&mut rng);
    let (content_rows, content_refusals) = fuzz_with_content(&mut rng);
    println!(
        "{{\"seed\":{SEED},\"settings_decode\":{{\"total\":{DECODER_ITERS},\"ok\":{s_ok},\"err\":{s_err}}},\"origin_decode\":{{\"total\":{DECODER_ITERS},\"ok\":{o_ok},\"err\":{o_err}}},\"report_bytes\":{{\"total\":{DECODER_ITERS},\"json\":{r_json},\"binary\":{r_bin}}},\"report_paint\":{{\"total\":{paint_cases},\"width_2pow24_plus_1\":true}},\"refusal_format\":{{\"total\":{DECODER_ITERS},\"valid\":{ref_ok},\"invalid\":{ref_err}}},\"clock_differential\":{{\"traces\":{CLOCK_TRACES},\"steps\":{clock_steps},\"carry_witness\":true}},\"with_content\":{{\"total\":{CONTENT_ITERS},\"rows\":{content_rows},\"refusals\":{content_refusals}}}}}"
    );
}
