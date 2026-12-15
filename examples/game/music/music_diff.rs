//! Compile the three pinned Rust modules unchanged as separate controls.
#![allow(dead_code)]
#[path = "control/codec.rs"]
mod codec;
#[path = "control/scheduler.rs"]
mod scheduler;
#[path = "control/stream.rs"]
mod stream;
use exact_game_core::Tick;
use exact_game_music as k;
use std::fmt::Debug;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn same(x: impl Debug, y: impl Debug) {
    assert_eq!(format!("{x:?}"), format!("{y:?}"));
}
fn equal(x: &[f32], y: &[f32]) {
    assert_eq!(x.len(), y.len());
    for (a, b) in x.iter().zip(y) {
        assert!(
            a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
            "{a:?} {b:?}"
        );
    }
}
fn random(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn samples(count: usize, seed: &mut u32) -> Vec<f32> {
    (0..count)
        .map(|i| match i % 19 {
            0 => -0.0,
            1 => f32::INFINITY,
            2 => f32::from_bits(0xff800001),
            3 => f32::from_bits(random(seed)),
            4 => f32::NEG_INFINITY,
            5 => (i as f32 + 0.5) / 32767.0,
            _ => (random(seed) as i32) as f32 / 1800000000.0,
        })
        .collect()
}

fn encode(input: &[f32], channels: u16, rate: u32, start: u64, end: u64, bar: u32) -> Vec<u8> {
    let r = codec::encode_exm1(
        input,
        codec::TrackMeta {
            channels,
            sample_rate: rate,
            loop_start_frame: start,
            loop_end_frame: end,
            frames_per_bar: bar,
        },
    );
    let t = k::encode_exm1(
        input,
        k::TrackMeta {
            channels,
            sample_rate: rate,
            loop_start_frame: start,
            loop_end_frame: end,
            frames_per_bar: bar,
        },
    );
    match (r, t) {
        (Ok(blob), Ok(bytes)) => {
            assert_eq!(blob, bytes);
            blob
        }
        (Err(a), Err(b)) => {
            same(a, b);
            vec![]
        }
        _ => panic!("encode discrimination"),
    }
}
fn decode(blob: &[u8], index: u32, bytes: &[u8], n: usize) {
    let r = codec::parse_exm1_header(blob).unwrap();
    let t = k::parse_exm1_header(blob).unwrap();
    same(r, t);
    let mut a = vec![0.375; n + 2];
    let mut b = a.clone();
    let x = codec::decode_exm1_block(&r, index, bytes, &mut a[1..=n]);
    let y = k::decode_exm1_block(&t, index, bytes, &mut b[1..=n]);
    same(x, y);
    equal(&a, &b);
}

fn queue(blob: &[u8], cap: usize, seed: &mut u32) {
    let r = codec::parse_exm1_header(blob).unwrap();
    let t = k::parse_exm1_header(blob).unwrap();
    let mut a = stream::StreamQueue::new(r, cap);
    let mut b = k::StreamQueue::new(t, cap);
    for i in 0..512 {
        match random(seed) % 11 {
            0 => {
                let f = u64::from(random(seed) % 5700);
                a.seek(f);
                b.seek(f);
            }
            1 => same(a.feed_from_blob(blob), b.feed_from_blob(blob)),
            2..=5 => {
                let n = random(seed) % r.block_count;
                let bytes = r.block_slice(blob, n).unwrap();
                let g = a.generation() - u64::from(i % 9 == 0);
                same(a.push_block(g, n, bytes), b.push_block(g, n, bytes));
            }
            _ => {
                let frames = (random(seed) % 2000) as usize;
                let len = if i % 23 == 0 && frames > 0 {
                    frames * 2 - 1
                } else {
                    frames * 2
                };
                let mut x = vec![0.25; len];
                let mut y = x.clone();
                let ra = catch_unwind(AssertUnwindSafe(|| a.render_add(frames, 0.375, &mut x)));
                let rb = catch_unwind(AssertUnwindSafe(|| b.render_add(frames, 0.375, &mut y)));
                assert_eq!(message(ra), message(rb));
                equal(&x, &y);
            }
        }
        assert_eq!(
            (
                a.generation(),
                a.credits_available(),
                a.buffered_blocks(),
                a.capacity_blocks(),
                a.cursor_frame(),
                a.next_block_to_fetch(),
                a.underrun_frames()
            ),
            (
                b.generation(),
                b.credits_available(),
                b.buffered_blocks(),
                b.capacity_blocks(),
                b.cursor_frame(),
                b.next_block_to_fetch(),
                b.underrun_frames()
            )
        );
    }
}

fn scheduled(blob: &[u8], seed: &mut u32) {
    let r = codec::parse_exm1_header(blob).unwrap();
    let t = k::parse_exm1_header(blob).unwrap();
    let mut a = scheduler::MusicScheduler::new(44100, 119);
    let mut b = k::MusicScheduler::new(44100, 119);
    let qa = |id| stream::StreamQueue::new(r, id);
    let qb = |id| k::StreamQueue::new(t, id);
    let (mut x, mut y) = (Vec::new(), Vec::new());
    for i in 0..1200 {
        let z = random(seed);
        let fade_ticks = z % 27;
        let gain = match z % 7 {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => -0.0,
            _ => (z as f32) / 3.8e9,
        };
        if i % 61 == 23 {
            a.schedule(scheduler::MusicCommand::Stop { fade_ticks }, qa);
            b.schedule(k::MusicCommand::Stop { fade_ticks }, qb);
        } else if i % 7 < 3 {
            let track = (z % 8) as usize;
            let j = (z % 3) as usize;
            let transition = [
                scheduler::Transition::Now,
                scheduler::Transition::NextBar,
                scheduler::Transition::LoopEnd,
            ][j];
            a.schedule(
                scheduler::MusicCommand::Play {
                    track,
                    transition,
                    fade_ticks,
                    gain,
                },
                qa,
            );
            let transition = [
                k::Transition::Now,
                k::Transition::NextBar,
                k::Transition::LoopEnd,
            ][j];
            b.schedule(
                k::MusicCommand::Play {
                    track,
                    transition,
                    fade_ticks,
                    gain,
                },
                qb,
            );
        }
        a.feed_with(|_| blob);
        b.feed_with(|_| blob);
        x.clear();
        y.clear();
        assert_eq!(
            a.render_tick(Tick(i), &mut x, qa),
            b.render_tick(Tick(i), &mut y, qb)
        );
        equal(&x, &y);
        assert_eq!(
            (
                a.active_layers(),
                a.rendered_frames(),
                a.transitions_fired()
            ),
            (
                b.active_layers(),
                b.rendered_frames(),
                b.transitions_fired()
            )
        );
        let sfx = samples(750, seed);
        let (mut aout, mut bout) = (vec![1.0], vec![2.0]);
        assert_eq!(
            scheduler::mix_pre_clamp(&sfx, &x, gain, 1.5, &mut aout),
            k::mix_pre_clamp(&sfx, &y, gain, 1.5, &mut bout)
        );
        equal(&aout, &bout);
    }
}

fn message<T>(result: std::thread::Result<T>) -> Option<String> {
    result.err().map(|e| {
        if let Some(s) = e.downcast_ref::<String>() {
            s.clone()
        } else {
            e.downcast_ref::<&str>().unwrap().to_string()
        }
    })
}

fn main() {
    let mut seed = 616261u32;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let checked = catch_unwind(AssertUnwindSafe(|| {
        for (n, rate, hz) in [
            (0, 1, 0),
            (u64::MAX, 44100, 0),
            (u64::MAX, 0, 1),
            (u64::MAX, 48000, 60),
        ] {
            let r = catch_unwind(|| scheduler::tick_frame_count(Tick(n), rate, hz));
            let t = catch_unwind(|| k::tick_frame_count(Tick(n), rate, hz));
            assert!(r.is_err());
            assert_eq!(message(r), message(t));
        }
        for i in 0..100_000 {
            let tick = if i == 0 {
                u64::MAX - 1
            } else {
                u64::from(random(&mut seed)) << 32 | u64::from(random(&mut seed))
            };
            let rate = random(&mut seed);
            let hz = random(&mut seed).max(1);
            assert_eq!(
                scheduler::tick_frame_count(Tick(tick), rate, hz),
                k::tick_frame_count(Tick(tick), rate, hz)
            );
        }
        for ch in [0, 1, 2, 3, u16::MAX] {
            for n in [0, 1, 2, 3, 1023, 1024, 1025, 2048, 2049, 4103, 32767] {
                let input = samples(if ch == 2 { n * 2 } else { n }, &mut seed);
                for (rate, start, end, bar) in [
                    (0, 0, 0, 0),
                    (1, 0, 0, 0),
                    (1, 1, n as u64 + 1, 3),
                    (48000, 0, n as u64, 1777),
                ] {
                    let blob = encode(&input, ch, rate, start, end, bar);
                    if blob.is_empty() {
                        continue;
                    }
                    let h = codec::parse_exm1_header(&blob).unwrap();
                    for i in 0..h.block_count {
                        let raw = h.block_slice(&blob, i).unwrap();
                        for size in [0, 1, 2047, 2048, 2055] {
                            decode(&blob, i, raw, size);
                        }
                    }
                }
            }
        }
        encode(&[0.0; 3], 2, 0, 0, 0, 0);
        for ch in [1, 2] {
            let blob = encode(
                &samples(4127 * ch as usize, &mut seed),
                ch,
                48000,
                199,
                4077,
                811,
            );
            for n in 0..=40 {
                same(
                    codec::parse_exm1_header(&blob[..n]),
                    k::parse_exm1_header(&blob[..n]),
                );
            }
            for i in 0..40 {
                for value in [0, 1, 2, 127, 255] {
                    let mut h = blob[..40].to_vec();
                    h[i] = value;
                    same(codec::parse_exm1_header(&h), k::parse_exm1_header(&h));
                }
            }
            let h = codec::parse_exm1_header(&blob).unwrap();
            for i in [0, 4, 5, u32::MAX] {
                let mut block = h.block_slice(&blob, 0).unwrap().to_vec();
                for index in 0..=255u8 {
                    block[2] = index;
                    if ch == 2 {
                        block[6] = index.wrapping_mul(13);
                    }
                    decode(&blob, i, &block, 2048);
                }
                decode(&blob, i, &block[1..], 0);
            }
            if ch == 1 {
                let mut block = h.block_slice(&blob, 0).unwrap().to_vec();
                for pred in [i16::MIN, -32767, -1, 0, 1, 32766, i16::MAX] {
                    block[..2].copy_from_slice(&pred.to_le_bytes());
                    for idx in 0..=88 {
                        block[2] = idx;
                        for nibble in 0..16 {
                            block[4] = (block[4] & 0xf0) | nibble;
                            decode(&blob, 0, &block, 2048);
                        }
                    }
                }
            }
            for n in 0..8 {
                let mut random_state = seed ^ (n * 0x173aaead);
                for cap in [0, 2, 7, 94, usize::MAX] {
                    queue(&blob, cap, &mut random_state);
                }
            }
            scheduled(&blob, &mut seed);
        }
    }));
    std::panic::set_hook(hook);
    if let Err(e) = checked {
        if let Some(s) = e.downcast_ref::<String>() {
            eprintln!("{}", s.chars().take(512).collect::<String>());
        }
        std::panic::resume_unwind(e)
    }
    println!("Matched Rust bytes, sample bits, errors, 100000 clock intervals, 9968 saturation cases, 40960 queue operations with panic text and 2400 scheduler ticks.");
}
