// Run unchanged first on the Rust crate and then on the integrated K adapter.
use exact_game_core::Tick;
use exact_game_music::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn clock_fault_order() {
    for (tick, hz, reason) in [(0, 0, "divide by zero"), (u64::MAX, 0, "divide by zero"),
                               (u64::MAX, 1, "add with overflow")] {
        let err = catch_unwind(|| tick_frame_count(Tick(tick), 0, hz)).unwrap_err();
        let message = err.downcast_ref::<&str>().copied()
            .or_else(|| err.downcast_ref::<String>().map(String::as_str)).unwrap();
        assert!(message.contains(reason), "{message}");
    }
    assert_eq!(tick_frame_count(Tick(u64::MAX - 1), u32::MAX, 1), u32::MAX as usize);
}

fn header() -> Exm1Header {
    Exm1Header { channels: 2, sample_rate: 1, total_frames: 1, loop_start_frame: 0,
                 loop_end_frame: 1, frames_per_bar: 1, block_count: 1 }
}

#[test]
fn queue_index_increment_overflows() {
    let mut q = StreamQueue::new(header(), 2);
    assert_eq!(q.push_block(q.generation(), u32::MAX, &[0; 1031]), Ok(true));
    assert!(catch_unwind(|| q.next_block_to_fetch()).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| q.feed_from_blob(&[]))).is_err());
}

#[test]
fn output_before_step_bytes() {
    let h = header();
    let mut block = [0; 1031];
    block[2] = 89;
    block[6] = 255;
    let mut dst = [1.; 2];
    assert_eq!(decode_exm1_block(&h, 0, &block[..1030], &mut dst[..1]), Err(BlockError::Truncated));
    assert_eq!(decode_exm1_block(&h, 0, &block, &mut dst[..1]), Err(BlockError::BufferTooSmall));
    assert_eq!(decode_exm1_block(&h, 0, &block, &mut dst), Err(BlockError::CorruptStepIndex(89)));
    block[2] = 88;
    assert_eq!(decode_exm1_block(&h, 0, &block, &mut dst), Err(BlockError::CorruptStepIndex(255)));
    assert_eq!(dst, [1.; 2]);
    block[6] = 88;
    assert_eq!(decode_exm1_block(&h, 0, &block, &mut dst), Ok(1));
    assert_eq!(dst.map(f32::to_bits), [0, 0]);
}

#[test]
fn mix_float_classes() {
    let a = [-0., 0., f32::INFINITY, f32::NAN, 1., f32::from_bits(0x3f800001)];
    let b = [-0., 0., f32::NEG_INFINITY, 1., 0., 0.];
    let mut dst = vec![];
    assert_eq!(mix_pre_clamp(&a, &b, 1., 1., &mut dst), 1);
    assert_eq!(dst[0].to_bits(), 0x80000000);
    assert_eq!(dst[1].to_bits(), 0);
    assert!(dst[2].is_nan() && dst[3].is_nan());
    assert_eq!(&dst[4..], &[1., 1.]);
}
