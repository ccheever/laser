// Test the adapter arithmetic without allocating multi-gigabyte buffers.
include!("capacity.in");

#[test]
fn growth_reaches_the_last_slice_element() {
    let limit = u32::MAX as usize;
    for (old, next) in [(0, 1), (1, 2), (limit / 2, limit - 1),
                        (limit / 2 + 1, limit), (limit - 1, limit)] {
        assert_eq!(larger(old), next);
    }
    assert!(std::panic::catch_unwind(|| larger(limit)).is_err());
}

#[test]
fn room_for_every_tuple_including_incomplete_arrays() {
    for i in 0..4096 {
        let min = 7 * i;
        assert!(roster_words(min) >= 3 * i);
        assert!(roster_words(min) % 3 == 0);
    }
    let limit = u32::MAX as usize;
    assert!(roster_words(limit) >= limit / 7 * 3);
    assert!(roster_words(limit) <= limit);
}

include!("abi/selection.rs");

#[test]
fn worker_stderr_sizes_and_retries() {
    let mut seed = 0x8b7d_2e51u32;
    let mut bytes = [0u8; 32];
    let mut checked = 0;
    for i in 0..1_000_000 {
        let raw = &mut bytes[..i % 33];
        for b in &mut *raw {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            *b = seed as u8;
        }
        let want = String::from_utf8_lossy(raw);
        let n = want.len();
        let mut state = [3, 9];
        let mut output = [0xa5; 97];
        if n > 0 {
            let short = ffi::at_selection_canvas_fetch(3, raw, &mut state, &mut output[..n-1]);
            assert_eq!(short, Ok(-2 - n as i64), "{raw:x?}");
            assert_eq!(state, [3, 9]);
            assert_eq!(output, [0xa5; 97]);
        }
        let result = ffi::at_selection_canvas_fetch(3, raw, &mut state, &mut output[..n]);
        assert_eq!(result, Ok(8));
        assert_eq!(state, [8, n as u32]);
        assert_eq!(&output[..n], want.as_bytes());
        assert_eq!(output[n], 0xa5);
        checked += 1;
    }
    println!("stderr_inputs={checked}");
}

mod at_bridge { pub use super::ffi::*; }
mod original { include!("reference.in"); }
mod linked { include!("linked.in"); }

#[test]
fn image_pages_preserve_split_symbols() {
    let mut compared = 0;
    for split in [1, 15, 30] {
        let mut text = String::from("ImagePixels");
        text.push_str(&"x".repeat((1 << 20) - split - text.len()));
        text.push_str("exact_images_clock_shown_create");
        text.push_str(&"x".repeat((2 << 20) - 31 - text.len()));
        text.push_str("éImageLoaderImagePixelsSceneImageView");
        assert_eq!(linked::image_roots(&text), original::image_roots(&text), "split {split}");
        compared += 1;
    }
    println!("split_symbol_cases={compared}");
}
