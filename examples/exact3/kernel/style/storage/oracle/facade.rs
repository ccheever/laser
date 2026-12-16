// The same symbols are reachable through exact_kernel_style's reexports.
#![allow(dead_code)]
use serde::Deserialize;
include!("../../schema/build/schema_types.rs");
include!("facade_candidate.inc");
use exact_kernel_style::{grouped, time, StyleId, StyleMask};

fn main() {
    // Probe the last encodable workspace and its first refusal without
    // allocating gigabytes. The image column requests 10 * (size + 1).
    let max = usize::try_from(u32::MAX).unwrap();
    let boundary = max / 10;
    assert_eq!(storage_space(0).unwrap(), [10, 1, 2, 1, 2, 2, 3, 1]);
    assert_eq!(storage_space(boundary - 1).unwrap()[0], 10 * boundary);
    assert!(storage_space(boundary).is_none());
    assert!(storage_space(max).is_none());
    assert!(storage_space(max + 1).is_none());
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
        let n = laser_style::sc_time_format(u32::try_from(index).unwrap(), &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], word.as_bytes());
    }
    let mut buf = [0; 32];
    assert_eq!(
        laser_style::sc_time_format(u32::try_from(time::FORMATS.len()).unwrap(), &mut buf).unwrap(),
        u32::MAX
    );
}
