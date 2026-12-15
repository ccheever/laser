#[allow(dead_code)]
mod k {
    include!(env!("K_BINDINGS"));
}
use exact_game_core::Tick;
use exact_game_music::*;
fn main() {
    let mut seed = 7u64;
    for i in 0..100000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let tick = if i < 120 { i } else { seed.min(u64::MAX - 1) };
        let (rate, hz) = if i < 120 {
            (44100, 120)
        } else {
            (seed as u32, (seed >> 32) as u32 | 1)
        };
        assert_eq!(
            k::game_music_tick(tick, rate, hz).unwrap() as usize,
            tick_frame_count(Tick(tick), rate, hz)
        );
    }
    println!("100000 tick intervals matched");
    let tracks = codec(&mut seed);
    for blob in &tracks {
        for cap in [0, 2, 8, 94, 500] {
            queue(blob, cap, &mut seed);
        }
    }
    println!("5120 queue operations matched");
    scheduler(&tracks, &mut seed);
}
fn random(z: &mut u64) -> u32 {
    *z = z
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*z >> 32) as u32
}
fn same(a: &[f32], b: &[f32]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert!(
            x.to_bits() == y.to_bits() || x.is_nan() && y.is_nan(),
            "{x:?} != {y:?}"
        );
    }
}
fn error(e: BlockError) -> u32 {
    match e {
        BlockError::Truncated => 1,
        BlockError::BadMagic => 2,
        BlockError::InvalidChannels(_) => 3,
        BlockError::InvalidRate => 4,
        BlockError::InvalidBarFrames => 5,
        BlockError::InvalidLoop { .. } => 6,
        BlockError::BufferTooSmall => 7,
        BlockError::BlockOutOfRange { .. } => 8,
        BlockError::CorruptStepIndex(i) => 256 + i as u32,
    }
}
fn codec(z: &mut u64) -> Vec<Vec<u8>> {
    let mut tracks = vec![];
    for ch in [1u16, 2] {
        for n in [
            1usize, 2, 3, 511, 1023, 1024, 1025, 2048, 3000, 4096, 4800, 5731,
        ] {
            let raw: Vec<_> = (0..n * ch as usize)
                .map(|i| match i % 13 {
                    0 => f32::NAN,
                    1 => -0.,
                    2 => f32::INFINITY,
                    3 => f32::from_bits(random(z)),
                    _ => random(z) as i32 as f32 / 1800000000.,
                })
                .collect();
            let meta = TrackMeta {
                channels: ch,
                sample_rate: 48000,
                loop_start_frame: (n / 5) as u64,
                loop_end_frame: n as u64,
                frames_per_bar: 317,
            };
            let blob = encode_exm1(&raw, meta).unwrap();
            let mut bytes = vec![0xa5; blob.len() + 1];
            let h = k::game_music_track(
                &raw,
                &mut bytes,
                ch.into(),
                48000,
                317,
                meta.loop_start_frame,
                n as u64,
            )
            .unwrap();
            assert_eq!(bytes.pop(), Some(0xa5));
            assert_eq!(bytes, blob);
            assert_eq!(h, k::game_music_parse(&blob).unwrap());
            let hdr = parse_exm1_header(&blob).unwrap();
            assert_eq!(
                (h.total, h.start, h.end, h.bar, h.blocks, h.channels, h.rate, h.error),
                (
                    hdr.total_frames,
                    hdr.loop_start_frame,
                    hdr.loop_end_frame,
                    hdr.frames_per_bar,
                    hdr.block_count,
                    hdr.channels.into(),
                    hdr.sample_rate,
                    0
                )
            );
            for index in 0..=hdr.block_count {
                let b = k::game_music_block(&h, index, blob.len() as u64).unwrap();
                match hdr.block_slice(&blob, index) {
                    Err(e) => assert_eq!(error(e), b.error),
                    Ok(data) => {
                        assert_eq!(data, &blob[b.offset as usize..][..hdr.block_bytes()]);
                        let valid = k::game_music_valid(h.total, index).unwrap();
                        assert_eq!(hdr.valid_frames(index), valid as usize);
                        for fault in 0..5 {
                            let mut src = data.to_vec();
                            if fault == 1 {
                                src[2] = 89;
                            }
                            if fault == 2 {
                                src[6] = 255;
                            }
                            if fault == 3 {
                                src.pop();
                            }
                            let mut a = vec![
                                0.375;
                                if fault == 4 {
                                    valid as usize * 2 - 1
                                } else {
                                    2050
                                }
                            ];
                            let mut b = a.clone();
                            let r = decode_exm1_block(&hdr, index, &src, &mut a);
                            let code =
                                k::game_music_decode(&src, &mut b, ch.into(), valid).unwrap();
                            match r {
                                Ok(len) => assert_eq!((len, code), (valid as usize, 0)),
                                Err(BlockError::BufferTooSmall) => assert_eq!(code, 2),
                                Err(e) => assert_eq!(code, error(e)),
                            }
                            same(&a, &b);
                        }
                    }
                }
            }
            for i in 0..50 {
                let mut bad = blob[..i.min(40)].to_vec();
                if i >= 40 {
                    bad[(random(z) % 40) as usize] ^= 255;
                }
                let h = k::game_music_parse(&bad).unwrap();
                assert_eq!(
                    parse_exm1_header(&bad).err().map(error).unwrap_or(0),
                    h.error
                );
            }
            if n == 5731 {
                tracks.push(blob);
            }
        }
    }
    for (ch, rate, bar, start, end) in [
        (0, 0, 0, 4, 1),
        (3, 0, 0, 4, 1),
        (2, 0, 0, 0, 1),
        (1, 0, 0, 0, 1),
        (1, 1, 0, 0, 1),
        (1, 1, 1, 2, 1),
        (1, 1, 1, 0, 5),
    ] {
        let meta = TrackMeta {
            channels: ch,
            sample_rate: rate,
            frames_per_bar: bar,
            loop_start_frame: start,
            loop_end_frame: end,
        };
        let mut dst = [9; 64];
        assert_eq!(
            error(encode_exm1(&[1.; 3], meta).unwrap_err()),
            k::game_music_track(&[1.; 3], &mut dst, ch.into(), rate, bar, start, end)
                .unwrap()
                .error
        );
        assert_eq!(dst, [9; 64]);
    }
    println!("24 full tracks, 1200 header probes and 7 invalid metadata inputs matched");
    tracks
}
fn queue(blob: &[u8], cap: usize, z: &mut u64) {
    let hdr = parse_exm1_header(blob).unwrap();
    let mut a = StreamQueue::new(hdr, cap);
    let h = k::game_music_parse(blob).unwrap();
    let mut b = k::game_music_new().unwrap();
    let mut tags = vec![0; k::game_music_capacity(cap as u64).unwrap() as usize];
    let mut pcm = vec![0.; tags.len() * 2048];
    for i in 0..512 {
        match random(z) % 11 {
            0 => {
                let f = (random(z) % 7000) as u64;
                a.seek(f);
                b = k::game_music_seek(&b, f, h.total).unwrap();
            }
            1 => {
                let bytes = if i % 5 == 0 {
                    &blob[..blob.len() / 2]
                } else {
                    blob
                };
                let old = b.used;
                let r = a.feed_from_blob(bytes);
                b = k::game_music_feed(&h, &b, &mut tags, &mut pcm, bytes).unwrap();
                match r {
                    Ok(n) => assert_eq!((b.used - old, b.error), (u32::try_from(n).unwrap(), 0)),
                    Err(e) => assert_eq!(error(e), b.error),
                }
            }
            2..=5 => {
                let idx = random(z) % h.blocks;
                let data = hdr.block_slice(blob, idx).unwrap();
                let g = a.generation() - u64::from(i % 9 == 0);
                let r = a.push_block(g, idx, data);
                let old = b.used;
                b = k::game_music_push(&h, &b, &mut tags, &mut pcm, g, idx, data, false).unwrap();
                match r {
                    Ok(pushed) => assert_eq!((pushed, 0), (b.used > old, b.error)),
                    Err(e) => assert_eq!(error(e), b.error),
                }
            }
            _ => {
                let frames = (random(z) % 2000) as usize;
                let mut x = vec![0.25; frames * 2];
                let mut y = x.clone();
                a.render_add(frames, -0.6, &mut x);
                b = k::game_music_render(
                    &b,
                    &tags,
                    &pcm,
                    &mut y,
                    u32::try_from(frames).unwrap(),
                    -0.6,
                    h.start,
                    h.end,
                )
                .unwrap();
                same(&x, &y);
            }
        }
        assert_eq!(
            (
                a.capacity_blocks(),
                a.buffered_blocks(),
                a.credits_available(),
                a.generation(),
                a.cursor_frame(),
                a.underrun_frames(),
                a.next_block_to_fetch() as u64
            ),
            (
                tags.len(),
                b.used as usize,
                tags.len() - b.used as usize,
                b.generation,
                b.cursor,
                b.missed,
                k::game_music_next(&b, &tags, h.start, h.end).unwrap()
            )
        );
    }
}
fn scheduler(tracks: &[Vec<u8>], z: &mut u64) {
    let bank = tracks.concat();
    let make = |i: usize| {
        let mut a = StreamQueue::new(parse_exm1_header(&tracks[i]).unwrap(), 8);
        a.feed_from_blob(&tracks[i]).unwrap();
        a
    };
    let mut tags = vec![0; 32];
    let mut pcm = vec![0.; 2048 * 32];
    let mut a = MusicScheduler::new(44100, 120);
    let mut b = k::game_music_scheduler(44100, 120).unwrap();
    for t in 0..2400 {
        for _ in 0..if t % 31 == 0 {
            6
        } else if t % 3 == 0 {
            1
        } else {
            0
        } {
            let i = (random(z) % 2) as usize;
            let fade = random(z) % 19;
            let tr = random(z) % 3;
            let gain = (random(z) % 130) as f32 / 100.;
            let stop = random(z) % 11 == 0;
            let transition =
                [Transition::Now, Transition::NextBar, Transition::LoopEnd][tr as usize];
            let cmd = if stop {
                MusicCommand::Stop { fade_ticks: fade }
            } else {
                MusicCommand::Play {
                    track: i,
                    transition,
                    fade_ticks: fade,
                    gain,
                }
            };
            a.schedule(cmd, make);
            let c = k::MusicCommand {
                track: u32::try_from(i).unwrap(),
                transition: tr,
                offset: if i == 0 { 0 } else { u32::try_from(tracks[0].len()).unwrap() },
                bytes: u32::try_from(tracks[i].len()).unwrap(),
                fade,
                gain,
                stop,
            };
            b = k::game_music_schedule(&b, &c, &bank, &mut tags, &mut pcm).unwrap();
            assert_eq!(
                (b.error, b.count, b.fired),
                (0, u32::try_from(a.active_layers()).unwrap(), a.transitions_fired())
            );
        }
        if t % 7 != 0 {
            a.feed_with(|i| &tracks[i]);
            b = k::game_music_refill(&b, &bank, &mut tags, &mut pcm).unwrap();
        }
        let mut x = vec![];
        let n = a.render_tick(Tick(t), &mut x, make);
        let mut y = vec![3.; n * 2];
        b = k::game_music_render_tick(&b, t, &bank, &mut tags, &mut pcm, &mut y).unwrap();
        assert_eq!(
            (b.error, b.count, b.fired, b.now),
            (
                0,
                u32::try_from(a.active_layers()).unwrap(),
                a.transitions_fired(),
                a.rendered_frames()
            )
        );
        same(&x, &y);
        let sfx: Vec<_> = x
            .iter()
            .map(|_| random(z) as i32 as f32 / 1100000000.)
            .collect();
        let mut dst = Vec::new();
        let clips = mix_pre_clamp(&sfx, &x, 0.75, 1.125, &mut dst);
        let mut out = vec![9.; dst.len()];
        assert_eq!(
            clips,
            k::game_music_mix(&sfx, &y, &mut out, 0.75, 1.125).unwrap() as u64
        );
        same(&dst, &out);
    }
    println!("2400 scheduler ticks and mixes matched");
}
