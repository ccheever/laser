// The same symbols are reachable through exact_kernel_style's reexports.
#![allow(dead_code)]
use serde::Deserialize;
include!("../../schema/build/schema_types.rs");
include!("facade_candidate.inc");
use exact_kernel_style::{grouped, time, StyleId, StyleMask};

fn main() {
    // Refusal must match even where the exact parser diagnostic is pending.
    for text in ["{", "{}", r#"{"schemaVersion":false}"#] {
        let detail = serde_json::from_str::<Schema>(text).err().unwrap();
        assert!(raw_generate(text.as_bytes()).is_none());
        println!("detail {detail:?}");
    }
    for id in StyleId::ALL {
        let mask = StyleMask::of(id);
        let row = grouped::authored_row_box(mask, false);
        let column = grouped::authored_row_box(mask, true);
        let subtitle = grouped::authored_subtitle_box(mask);
        let flags = (row as u8) | (column as u8) << 1 | (subtitle as u8) << 2;
        println!("{} {flags}", id.bit());
        for (c, s, expected) in [
            (false, false, row),
            (true, false, column),
            (true, true, subtitle),
        ] {
            assert_eq!(
                laser_style::sc_row_box(&mask.words, c, s).unwrap(),
                expected
            );
        }
    }
    for (index, word) in time::FORMATS.iter().enumerate() {
        println!("time {word}");
        let mut buf = [0; 32];
        let n = laser_style::sc_time_format(index as u32, &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], word.as_bytes());
    }
    let mut buf = [0; 32];
    assert_eq!(
        laser_style::sc_time_format(time::FORMATS.len() as u32, &mut buf).unwrap(),
        u32::MAX
    );
}
