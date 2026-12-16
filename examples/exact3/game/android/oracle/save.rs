use super::{k, random};
use exact_game_android::{AtomicSaveWriter, SaveSeq};
use std::fs;
use std::io::Write;

use std::io::{self, Read};
#[allow(dead_code)]
mod header {
    use super::*;
    include!(env!("GA_HEADER"));
    pub(super) fn decode(bytes: &[u8]) -> Option<SaveSeq> {
        parse_header(bytes)
    }
}
use header::decode as parse_header;

fn fuzz() {
    let mut seed = 715;
    let mut count = 0;
    for i in 0..1_000_000 {
        let a = u64::from(random(&mut seed)) << 32 | u64::from(random(&mut seed));
        let b = u64::from(random(&mut seed)) << 32 | u64::from(random(&mut seed));
        let mut bytes = [0u8; 32];
        bytes[..8].copy_from_slice(b"\x89EXSAVE\n");
        bytes[8..16].copy_from_slice(&a.to_le_bytes());
        bytes[16..24].copy_from_slice(&b.to_le_bytes());
        let n = match i % 4 {
            0 => i % 33,
            1 => {
                bytes[i % 8] = (i >> 3) as u8;
                24
            }
            2 => {
                bytes[(i >> 4) % 24] = i as u8;
                32
            }
            _ => 24,
        };
        let hdr = &bytes[..n];
        let got = k::ga_header(hdr).unwrap();
        let want = parse_header(std::hint::black_box(hdr));
        assert_eq!(
            got.valid.then_some((got.mount, got.serial)),
            want.map(|seq| (seq.mount_id, seq.seq)),
            "{hdr:?}"
        );
        let pair = i & 1 == 0;
        let mut line = if pair {
            format!("{a}:{b}\n")
        } else {
            format!("+{a}\n")
        }
        .into_bytes();
        match i % 7 {
            0 => {
                line.pop();
            }
            1 => line.clear(),
            2 => line.insert(i % line.len(), (i >> 2) as u8),
            3 => line.extend(b"\r\n"),
            4 => line.insert(0, b'9'),
            _ => {}
        }
        let want = std::str::from_utf8(&line)
            .ok()
            .and_then(|s| s.strip_suffix('\n'))
            .and_then(|s| {
                if pair {
                    let (m, n) = s.split_once(':')?;
                    Some((m.parse::<u64>().ok()?, n.parse::<u64>().ok()?))
                } else {
                    Some((s.parse::<u64>().ok()?, 0))
                }
            });
        let result = k::ga_number(&line, pair).unwrap();
        assert_eq!(
            result.valid.then_some((result.mount, result.serial)),
            want,
            "{line:?}"
        );
        count += 1;
    }
    println!("header and sequence differential {count} each");
}

pub fn answers() {
    fuzz();
    let mut f = fs::File::create("save.bin").unwrap();
    let dir = "saves";
    let mut seed = 101;
    for i in 0..80 {
        let _ = fs::remove_dir_all(dir);
        let mut writer = AtomicSaveWriter::open(dir, "drift").unwrap();
        let next = |mount_id, seq| SaveSeq { mount_id, seq };
        let m = if i < 8 {
            3
        } else {
            random(&mut seed) as u64 + 1
        };
        let a = next(m, 9);
        let b = match i % 5 {
            0 => a,
            1 => next(m, 10),
            2 => next(m, 8),
            3 => next(m + 1, 1),
            _ => next(m - 1, u64::MAX),
        };
        writer.write_envelope(a, b"before", None).unwrap();
        let ok = writer.write_envelope(b, b"after", None).is_ok();
        let latest = writer.last_written();
        let packet = fs::read("saves/drift.envelope").unwrap();
        for n in [
            a.mount_id,
            a.seq,
            b.mount_id,
            b.seq,
            latest.mount_id,
            latest.seq,
        ] {
            f.write_all(&n.to_le_bytes()).unwrap();
        }
        f.write_all(&[ok as u8]).unwrap();
        f.write_all(&packet[..24]).unwrap();
    }
}
