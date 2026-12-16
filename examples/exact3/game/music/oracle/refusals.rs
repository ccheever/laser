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

fn constant(track: usize, frames: usize) -> Vec<u8> {
    encode_exm1(&vec![(track+1) as f32 * 0.15; frames*2],
        TrackMeta { channels:2, sample_rate:48000, loop_start_frame:0,
                    loop_end_frame:frames as u64, frames_per_bar:800 }).unwrap()
}

#[test]
fn end_seek_and_exact_credit() {
    let blob=constant(0,4096);
    let mut q=StreamQueue::new(parse_exm1_header(&blob).unwrap(),2);
    for pos in [4094,4095,4096,4097] {
        q.seek(pos);
        assert_eq!(q.cursor_frame(),pos.min(4095));
    }
    let blob=constant(0,2048);
    let h=parse_exm1_header(&blob).unwrap();
    let mut q=StreamQueue::new(h,2);
    assert_eq!(q.feed_from_blob(&blob),Ok(2));
    assert_eq!(q.credits_available(),0);
    q.render_add(1024,1.,&mut [0.;2048]);
    assert_eq!(q.credits_available(),1);
    assert_eq!(q.push_block(q.generation(),0,h.block_slice(&blob,0).unwrap()),Ok(true));
}

#[test]
fn first_minimum_eviction() {
    let blobs:Vec<_>=(0..5).map(|i|constant(i,16384)).collect();
    let make=|i:usize|StreamQueue::new(parse_exm1_header(&blobs[i]).unwrap(),4);
    let mut s=MusicScheduler::new(48000,60);
    let mut tick=0;
    let mut out=Vec::new();
    for (track,ticks) in [0,5,6,5,1].into_iter().enumerate() {
        s.schedule(MusicCommand::Play{track, transition:Transition::Now,
                   fade_ticks:if track==0 {0} else {10},gain:1.},make);
        for _ in 0..ticks {
            out.clear();
            s.feed_with(|i|&blobs[i]);
            assert_eq!(s.render_tick(Tick(tick),&mut out,make),800);
            tick+=1;
        }
    }
    let mut kept=Vec::new();
    s.feed_with(|i| {kept.push(i); &blobs[i]});
    assert_eq!(kept,[1,2,3,4]);
    assert_eq!(out[0].to_bits(),0.4649843f32.to_bits());
}

fn enormous(total: u64, pos: u64) -> StreamQueue {
    let mut q = StreamQueue::new(Exm1Header {
        total_frames: total, loop_end_frame: total, block_count: 0, ..header()
    }, 2);
    q.seek(pos);
    q
}

#[test]
fn e67_wide_cursor() {
    let mut q = enormous(1<<43, (1<<42)+5);
    q.render_add(4, 1., &mut [0.; 8]);
    assert_eq!((q.cursor_frame(), q.underrun_frames()), ((1<<42)+9, 4));
}

#[test]
fn e68_maximum_end() {
    let mut q = enormous(u64::MAX, u64::MAX);
    assert_eq!(q.next_block_to_fetch(), u32::MAX);
    q.render_add(3, 1., &mut [0.; 6]);
    assert_eq!((q.cursor_frame(), q.underrun_frames()), (2, 3));
}

#[test]
fn e70_wide_wrap() {
    let mut q = enormous((1<<42)+1, 1<<42);
    q.render_add(2, 1., &mut [0.; 4]);
    assert_eq!((q.cursor_frame(), q.underrun_frames()), (1, 2));
}

#[test]
fn e76_wide_feed() {
    let mut q = enormous(1<<43, 1<<42);
    assert_eq!(q.feed_from_blob(&constant(0, 3000)),
               Err(BlockError::BlockOutOfRange { index: 0, count: 0 }));
}

#[test]
fn e79_wide_underrun() {
    let mut q = StreamQueue::new(parse_exm1_header(&constant(0, 3000)).unwrap(), 2);
    q.render_add(1usize<<31, 1., &mut []);
    assert_eq!((q.cursor_frame(), q.underrun_frames()), (2648, 1<<31));
}

fn wide_track(deferred: bool) {
    let blob = constant(0, 3000);
    let mut s = MusicScheduler::new(48000, 60);
    let track = (1usize<<32) + usize::from(deferred);
    let make = |id| {
        assert!(id == track || (deferred && id == 0));
        StreamQueue::new(parse_exm1_header(&blob).unwrap(), 2)
    };
    if deferred {
        s.schedule(MusicCommand::Play { track: 0, transition: Transition::Now, fade_ticks: 0, gain: 1. }, make);
    }
    s.schedule(MusicCommand::Play {track, transition: if deferred {Transition::NextBar} else {Transition::Now},
                                  fade_ticks: 0, gain: 1.}, make);
    if deferred {
        for t in 0..20 {
            s.feed_with(|_| &blob);
            s.render_tick(Tick(t), &mut Vec::new(), make);
        }
    }
    let mut seen = Vec::new();
    s.feed_with(|id| {seen.push(id); &blob});
    assert_eq!(seen, [track]);
    assert_eq!((s.active_layers(), s.transitions_fired()), (1, 1+u32::from(deferred)));
}

#[test]
fn e91_wide_track_now() { wide_track(false) }

#[test]
fn e92_wide_track_on_bar() { wide_track(true) }

#[test]
fn repeat_one_block() {
    let blob = constant(0, 3);
    let mut q = StreamQueue::new(parse_exm1_header(&blob).unwrap(), 1);
    assert_eq!(q.feed_from_blob(&blob), Ok(1));
    let mut out = [0.; 16];
    q.render_add(8, 1., &mut out);
    assert_eq!((q.cursor_frame(), q.buffered_blocks(), q.underrun_frames()), (2, 1, 0));
    assert_eq!(out[..10], out[6..]);
    assert!(out.iter().all(|&x| x > 0.14));
}

#[test]
fn exact_mix_endpoints() {
    let inner = f32::from_bits(0x3f7fffff);
    let outer = f32::from_bits(0x3f800001);
    let mut out = vec![];
    assert_eq!(mix_pre_clamp(&[-outer, -1., -inner, inner, 1., outer], &[0.; 6], 1., 1., &mut out), 2);
    assert_eq!(out, [-1., -1., -inner, inner, 1., 1.]);
}

#[test]
fn high_initial_steps() {
    for (x, index) in [(0.8, 86), (0.875, 87), (1., 88)] {
        let blob = encode_exm1(&[0., x], TrackMeta { channels: 1, sample_rate: 48000,
            loop_start_frame: 0, loop_end_frame: 2, frames_per_bar: 800 }).unwrap();
        assert_eq!(blob[42], index);
    }
}

// Reconstruct the input families described in the round-two audit. The
// reference and the integrated binary emit one comparable record per call.
// Include panic payloads, partial writes, and the queue after a refusal.
#[test]
fn edge_transcript() {
    use std::fmt::Write;
    let mut records = String::new();
    let blob = constant(1, 1025);
    let h = parse_exm1_header(&blob).unwrap();
    fn outcome<T: std::fmt::Debug>(call: impl FnOnce() -> T) -> String {
        match catch_unwind(AssertUnwindSafe(call)) {
            Ok(v) => format!("{v:?}"),
            Err(p) => format!(
                "panic {:?}",
                p.downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| p.downcast_ref::<&str>().copied())
                    .unwrap()
            ),
        }
    }
    fn sample(x: f32) -> u32 {
        if x.is_nan() {
            f32::NAN.to_bits()
        } else {
            x.to_bits()
        }
    }
    macro_rules! emit {
        ($name:expr, $v:expr) => {
            writeln!(records, "{} {}", $name, outcome(|| $v)).unwrap()
        };
    }
    for n in [0, 39, 40, 41, blob.len()] {
        emit!("prefix", parse_exm1_header(&blob[..n]));
    }
    for (pos, bytes) in [
        (0, vec![0]),
        (4, vec![0, 0]),
        (4, vec![3, 0]),
        (4, vec![255, 255]),
        (8, vec![0; 4]),
        (36, vec![0; 4]),
        (20, 1025u64.to_le_bytes().to_vec()),
        (28, 1026u64.to_le_bytes().to_vec()),
        (4, vec![0; 36]),
    ] {
        let mut src = blob.clone();
        src[pos..pos + bytes.len()].copy_from_slice(&bytes);
        emit!("field", parse_exm1_header(&src));
    }
    for total in [
        0,
        1,
        1024,
        1025,
        (u32::MAX as u64) * 1024,
        (u32::MAX as u64) * 1024 + 1,
        1u64 << 42,
        (1u64 << 42) + 1,
        u64::MAX,
    ] {
        let mut src = blob.clone();
        src[12..20].copy_from_slice(&total.to_le_bytes());
        src[28..36].copy_from_slice(&total.to_le_bytes());
        emit!("total", parse_exm1_header(&src));
    }
    for ch in [0, 1, 2, 3, u16::MAX] {
        for src in [
            &[][..],
            &[0.5][..],
            &[f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.0][..],
        ] {
            emit!(
                "encode",
                encode_exm1(
                    src,
                    TrackMeta {
                        channels: ch,
                        sample_rate: 1,
                        frames_per_bar: 1,
                        loop_start_frame: 0,
                        loop_end_frame: 1
                    }
                )
            );
        }
    }
    let stereo = header();
    for i in [0, 1, u32::MAX] {
        for v in [
            h,
            stereo,
            Exm1Header {
                block_count: 0,
                channels: 3,
                ..h
            },
        ] {
            emit!(
                "slice",
                (v.block_bytes(), v.valid_frames(i), v.block_slice(&blob, i))
            );
        }
    }
    for (a, b) in [(0, 0), (88, 88), (89, 255), (0, 89)] {
        let mut block = [0; 1031];
        block[2] = a;
        block[6] = b;
        for (n, m) in [(1030, 2), (1031, 1), (1031, 2)] {
            let mut dst = [-0.; 2];
            emit!(
                "decode",
                (
                    decode_exm1_block(&stereo, 0, &block[..n], &mut dst[..m]),
                    dst.map(sample)
                )
            );
        }
    }
    for cap in [0, 1, 2, 94, 95, usize::MAX] {
        let mut q = StreamQueue::new(h, cap);
        q.seek(u64::MAX);
        emit!(
            "capacity",
            (
                q.capacity_blocks(),
                q.credits_available(),
                q.cursor_frame(),
                q.next_block_to_fetch()
            )
        );
    }
    for fault in [false, true] {
        let mut q = StreamQueue::new(h, 1);
        if fault {
            q = q.with_stale_generation_fault();
        }
        let g = q.generation();
        q.seek(0);
        emit!(
            "stale",
            q.push_block(g, 0, h.block_slice(&blob, 0).unwrap())
        );
        emit!("feed", q.feed_from_blob(&blob[..40]));
    }
    for length in [0, 1, 2, 3, 4] {
        let mut q = StreamQueue::new(h, 2);
        q.feed_from_blob(&blob).unwrap();
        let mut out = vec![-0.; length];
        emit!("write", q.render_add(2, 1., &mut out));
        emit!(
            "state",
            (
                q.cursor_frame(),
                q.buffered_blocks(),
                out.into_iter().map(sample).collect::<Vec<_>>()
            )
        );
    }
    let mut empty = StreamQueue::new(h, 1);
    empty.render_add(5, f32::NAN, &mut []);
    emit!("underrun", (empty.cursor_frame(), empty.underrun_frames()));
    let mut q = StreamQueue::new(stereo, 2);
    q.push_block(q.generation(), u32::MAX, &[0; 1031]).unwrap();
    emit!("increment", q.next_block_to_fetch());
    emit!("refill", q.feed_from_blob(&[]));
    for (rate, hz) in [(2, 3), (48000, 0), (1, 120), (11025, 59), (u32::MAX, 1)] {
        for t in [0, 1, (1 << 63) - 1, 1 << 63, u64::MAX - 1, u64::MAX] {
            emit!("clock", tick_frame_count(Tick(t), rate, hz));
        }
    }
    for (rate, hz) in [(1, 2), (1024, 1), (17, 3)] {
        let mut s = MusicScheduler::new(rate, hz);
        let make = |_| StreamQueue::new(h, 2);
        for (i, gain) in [f32::NAN, -1., 1.5, 1., 1., 0.5, 0.25]
            .into_iter()
            .enumerate()
        {
            s.schedule(
                MusicCommand::Play {
                    track: i,
                    gain,
                    transition: match i {
                        5 => Transition::LoopEnd,
                        6 => Transition::NextBar,
                        _ => Transition::Now,
                    },
                    fade_ticks: if i == 4 { u32::MAX } else { 10 },
                },
                make,
            );
            let mut tracks = vec![];
            s.feed_with(|t| {
                tracks.push(t);
                &blob
            });
            let mut out = vec![];
            let n = s.render_tick(Tick(i as u64), &mut out, make);
            emit!(
                "schedule",
                (
                    n,
                    tracks,
                    s.active_layers(),
                    s.transitions_fired(),
                    s.rendered_frames(),
                    out.into_iter().map(sample).collect::<Vec<_>>()
                )
            );
        }
        s.schedule(MusicCommand::Stop { fade_ticks: 0 }, make);
        emit!(
            "stop",
            (
                s.active_layers(),
                s.render_tick(Tick(7), &mut vec![], make),
                s.active_layers()
            )
        );
    }
    let mut q = StreamQueue::new(h, 2);
    q.seek(1024);
    q.feed_from_blob(&blob).unwrap();
    let mut out = [0.; 2];
    q.render_add(1, f32::NAN, &mut out);
    emit!(
        "wrap",
        (q.cursor_frame(), q.buffered_blocks(), out.map(sample))
    );
    std::fs::write(std::env::var_os("MUSIC_TRACE").unwrap(), records).unwrap();
}

#[test]
#[cfg(target_pointer_width = "64")]
fn oversized_loans() {
    // Zero-filled VM only touches the header and the final block. Exercise
    // a genuine >4 GiB Rust borrow without reading or writing its middle.
    let mut blob=vec![0u8;40+4_194_305*1031usize];
    let total=0x1_0000_0001u64;
    blob[..4].copy_from_slice(b"EXM1");
    blob[4]=2;
    blob[8]=1;
    blob[12..20].copy_from_slice(&total.to_le_bytes());
    blob[28..36].copy_from_slice(&total.to_le_bytes());
    blob[36]=1;
    let h=parse_exm1_header(&blob).unwrap();
    let mut q=StreamQueue::new(h,1);
    q.seek(total-1);
    assert_eq!(q.feed_from_blob(&blob),Ok(1));
    assert_eq!(q.next_block_to_fetch(),0);
    assert_eq!(decode_exm1_block(&h,0,&blob,&mut []),Err(BlockError::Truncated));
    let over=vec![0f32;1usize<<32];
    let meta=TrackMeta{channels:2,sample_rate:0,frames_per_bar:1,loop_start_frame:0,loop_end_frame:1};
    assert_eq!(encode_exm1(&over,meta),Err(BlockError::InvalidRate));
    let mut out=vec![];
    assert_eq!(mix_pre_clamp(&over,&[1.,2.],1.,1.,&mut out),1);
    assert_eq!(out,[1.,1.]);
}
