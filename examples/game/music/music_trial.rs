//! Run the same public operations against each copy of exact-game-music.
use exact_game_core::Tick;
use exact_game_music::*;
use std::{hint::black_box, time::Instant};

fn fold(mut hash: u64, pcm: &[f32]) -> u64 {
    for v in pcm {
        hash = (hash ^ u64::from(v.to_bits())).wrapping_mul(0x100000001b3);
    }
    hash
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let meta = TrackMeta {
        channels: 2,
        sample_rate: 48000,
        loop_start_frame: 117,
        loop_end_frame: 31731,
        frames_per_bar: 1777,
    };
    let mut seed = 0xf5e24067u32;
    let mut samples: Vec<_> = (0..65534)
        .map(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as i32) as f32 / 8589934592.0 + ((i % 121) as f32 - 60.0) / 85.0
        })
        .collect();
    for (i, x) in samples.iter_mut().enumerate() {
        match name.as_str() {
            "smooth" => *x = ((i % 512) as f32 - 256.0).abs() / 160.0 - 0.8,
            "silence" => *x = 0.0,
            "impulse" => *x = if i % 127 == 0 { 0.9375 } else { 0.0 },
            _ => {}
        }
    }
    let alt = if name == "tracks" {
        Some(encode_exm1(&samples.iter().map(|x| -x).collect::<Vec<_>>(), meta).unwrap())
    } else {
        None
    };
    let blob = encode_exm1(&samples, meta).unwrap();
    let hdr = parse_exm1_header(&blob).unwrap();
    let mut out = vec![0.0; 2048];
    let mut mixed = Vec::new();
    let source = |track: usize| {
        if track == 0 {
            &blob[..]
        } else {
            alt.as_deref().unwrap_or(&blob)
        }
    };
    let make = |track: usize| {
        let mut q = StreamQueue::new(hdr, 8);
        q.feed_from_blob(source(track)).unwrap();
        q
    };
    let mut h = 0xcbf29ce484222325u64;
    let repeats = std::env::args()
        .nth(2)
        .map_or(1, |v| v.parse::<usize>().unwrap());
    let begin = Instant::now();
    for _ in 0..repeats {
        match name.as_str() {
            "encode" => {
                for _ in 0..32 {
                    let bytes = encode_exm1(black_box(&samples), meta).unwrap();
                    for b in bytes {
                        h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
                    }
                }
            }
            "digest" => {
                for _ in 0..4096 {
                    h = fold(h, black_box(&samples[..1600]));
                }
            }
            "gap" => {
                let mut header = hdr;
                header.loop_start_frame = 17;
                header.loop_end_frame = 1009;
                let mut q = StreamQueue::new(header, 94);
                let future = hdr.block_slice(&blob, 1).unwrap();
                for _ in 0..94 {
                    assert!(q.push_block(q.generation(), 1, future).unwrap());
                }
                for _ in 0..250 {
                    out.fill(0.5);
                    q.render_add(800, 0.5, &mut out);
                    h = fold(h.wrapping_add(q.cursor_frame()), &out[..1600]);
                }
                assert_eq!(q.underrun_frames(), 200000);
                assert_eq!(q.buffered_blocks(), 94);
            }
            "decode" | "smooth" | "silence" | "impulse" => {
                for i in 0..2048 {
                    let index = (i * 7919) % hdr.block_count;
                    let raw = hdr.block_slice(&blob, index).unwrap();
                    let n = decode_exm1_block(&hdr, index, black_box(raw), &mut out).unwrap();
                    h = fold(h.wrapping_add(n as u64), &out[..n * 2]);
                }
            }
            "queue" => {
                let mut header = hdr;
                header.loop_start_frame = 17;
                header.loop_end_frame = 1009;
                let mut q = StreamQueue::new(header, 4);
                q.feed_from_blob(&blob).unwrap();
                for i in 0..8192 {
                    out.fill(0.0);
                    q.render_add(800, black_box((i % 17) as f32 / 16.0), &mut out);
                    h = fold(h.wrapping_add(q.cursor_frame()), &out[..1600]);
                }
                assert_eq!(q.underrun_frames(), 0);
            }
            "mix" => {
                for i in 0..4096 {
                    let start = i % 256;
                    let count = mix_pre_clamp(
                        black_box(&samples[start..start + 1600]),
                        &samples[2048..3648],
                        0.75,
                        1.15,
                        &mut mixed,
                    );
                    h = fold(h.wrapping_add(count), &mixed);
                }
            }
            "integrated" | "tracks" => {
                let mut sched = MusicScheduler::new(48000, 59);
                for t in 0..1200 {
                    if t % 23 == 0 || t % 23 == 2 {
                        let transition =
                            [Transition::Now, Transition::NextBar, Transition::LoopEnd]
                                [(t % 3) as usize];
                        sched.schedule(
                            MusicCommand::Play {
                                track: (t & 1) as usize,
                                transition,
                                fade_ticks: 7,
                                gain: 0.8,
                            },
                            make,
                        );
                    }
                    if t % 103 == 102 {
                        sched.schedule(MusicCommand::Stop { fade_ticks: 3 }, make);
                    }
                    sched.feed_with(source);
                    out.clear();
                    let n = sched.render_tick(Tick(t), &mut out, make);
                    let count = mix_pre_clamp(&samples[..n * 2], &out, 0.5, 1.2, &mut mixed);
                    h = fold(h.wrapping_add(count), &mixed);
                }
                h ^= sched.rendered_frames() ^ u64::from(sched.transitions_fired());
            }
            _ => panic!("unknown music workload"),
        }
    }
    println!("{} {h:016x}", begin.elapsed().as_nanos());
}
