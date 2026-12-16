use super::{k, random};
use exact_game_android::{DevelopmentReadings, FrameReading, ReadingsReport};
use exact_game_hosted::TickSample;
use std::io::Write;

fn generated() {
    let mut seed = 77;
    let mut n = 0;
    let mut slots = [0; 64];
    for i in 0..1_000_000 {
        let a = u64::from(random(&mut seed)) << 32 | u64::from(random(&mut seed));
        let b = random(&mut seed);
        let sep = [" ", "\t", "\n", "\u{3000}", "\u{2003}", "\u{a0}", ""][i % 7];
        let mut line = format!("{sep}+{a}{sep}{b}{sep}").into_bytes();
        match i % 8 {
            0 => line.clear(),
            1 => line.push((i >> 3) as u8),
            2 => line.insert(i % line.len(), (i >> 6) as u8),
            3 => line.extend(b" 18446744073709551616"),
            _ => {}
        }
        let got = k::ga_ticks(&line, &mut slots).unwrap();
        let Ok(text) = std::str::from_utf8(&line) else {
            assert_eq!(got.status, 4, "{line:?}");
            n += 1;
            continue;
        };
        let mut bad = false;
        let mut count = 0;
        for token in text.split_whitespace() {
            if let Ok(value) = token.parse::<u64>() {
                assert_eq!(slots[count], value, "{line:?}");
                count += 1;
            } else {
                assert_eq!(got.status, 3, "{line:?}");
                assert_eq!(
                    &text[got.start as usize..got.end as usize],
                    token,
                    "{line:?}"
                );
                bad = true;
                break;
            }
        }
        assert_eq!(got.count as usize, count, "{line:?}");
        if !bad {
            assert_eq!(got.status, 0, "{line:?}");
        }
        n += 1;
    }
    println!("tick text differential {n}");
}

pub fn answers() {
    generated();
    let mut dst = std::fs::File::create("readings.bin").unwrap();
    let mut seed = 72;
    for i in 0..68 {
        let a = match i {
            0 => 0,
            1 => u64::MAX,
            _ => random(&mut seed).into(),
        };
        let b = a.reverse_bits();
        let c = !a;
        let flag = i % 2 == 1;
        let sample = TickSample {
            tick_index: a,
            duration_ns: b,
            hash: flag.then_some(c),
        };
        let report = ReadingsReport {
            frames: vec![FrameReading {
                index: a,
                frame_ns: b,
                through_submit_ns: c,
                picture: flag,
            }],
            ticks: vec![sample],
            hashes: vec![sample],
            frames_overwritten: a,
            ticks_overwritten: b,
            hashes_overwritten: c,
        };
        let text = report.text();
        let mut packet = [0; 360];
        packet[..text.len()].copy_from_slice(text.as_bytes());
        for v in [a, b, c] {
            dst.write_all(&v.to_le_bytes()).unwrap();
        }
        dst.write_all(&[
            flag as u8,
            DevelopmentReadings::new(vec![3; i]).is_err() as u8,
        ])
        .unwrap();
        dst.write_all(&packet).unwrap();
    }
}
