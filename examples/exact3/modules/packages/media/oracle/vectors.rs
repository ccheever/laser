use exact_module_door::streams::LossTolerantRecord;
use exact_pkg_media::*;
include!("common.rs");
fn main() {
    reducers();
    edges();
    let init = MediaReducer.initial_state();
    let mut resumed = ReducerState {
        session: json!([]),
        durable: json!({}),
    };
    step(
        "otherArray",
        &resumed,
        1,
        "other",
        0,
        Target::Ios,
        json!(null),
    );
    resumed.session = json!({"pcmCapacity":0,"pcmRing":[]});
    step(
        "resumeZero",
        &resumed,
        2,
        "pcmChunk",
        0,
        Target::Ios,
        json!(null),
    );
    let special = ReducerState {
        session: json!({"a":[],"recording":false,"rr":1,"other":{"a":"b"},"z":true}),
        durable: json!({"preserved":1}),
    };
    step(
        "overlay",
        &special,
        1,
        "startAudioRecording",
        0,
        Target::Ios,
        json!(null),
    );
    step(
        "invalidCap",
        &special,
        2,
        "configurePcmRing",
        0,
        Target::Ios,
        json!({"capacity":-1}),
    );
    let call = |label: &str, s: &ReducerState, name: &str, now: u64| {
        step(label, s, 1, name, now, Target::Ios, json!(null))
    };
    call("idle", &init, "stopAudioRecording", 5);
    call("photo", &init, "takePhoto", 1);
    let rec = call("record", &init, "startAudioRecording", 1000);
    call("already", &rec, "startAudioRecording", 1001);
    let idle = call("stop", &rec, "stopAudioRecording", 1250);
    call("again", &idle, "stopAudioRecording", 1300);
    call("rewind", &rec, "stopAudioRecording", 5);
    call("clamp", &rec, "stopAudioRecording", 601001);
    for now in [601000, 601001] {
        step(
            &format!("web{now}"),
            &rec,
            1,
            "stopAudioRecording",
            now,
            Target::Web,
            json!(null),
        );
    }
    let start = call("fresh", &init, "startAudioRecording", 0);
    for (i, boxes) in [
        json!(["ftyp", "moov", "mdat"]),
        json!(["ftyp", "mdat", "moov"]),
        json!([]),
        json!(["ftyp", "moov", "moof", "mdat"]),
    ]
    .into_iter()
    .enumerate()
    {
        let wrote = step(
            &format!("write{i}"),
            &start,
            2,
            "recordedBoxes",
            10,
            Target::Web,
            json!({"boxes":boxes}),
        );
        let stopped = call(&format!("boxes{i}"), &wrote, "stopAudioRecording", 20);
        call(&format!("reset{i}"), &stopped, "startAudioRecording", 30);
    }
    for (cap, count) in [(2, 5), (0, 2), (32, 33)] {
        let mut s = step(
            &format!("config{cap}"),
            &init,
            2,
            "configurePcmRing",
            0,
            Target::Ios,
            json!({"capacity":cap}),
        );
        for seq in 1..=count {
            let v = PcmChunk {
                seq,
                sample_rate_hz: 48000,
                channels: 1,
                duration_ms: 20,
                peak_permille: 500,
            };
            s = step(
                &format!("push{cap}_{seq}"),
                &s,
                2,
                "pcmChunk",
                0,
                Target::Ios,
                json!(v),
            );
            if seq == 32 {
                step("full", &s, 3, "pcmTap", 0, Target::Ios, json!(null));
            }
        }
        step(
            &format!("tick{cap}"),
            &s,
            3,
            "pcmTap",
            0,
            Target::Ios,
            json!(null),
        );
    }
    let s = step(
        "bad",
        &init,
        2,
        "pcmChunk",
        0,
        Target::Ios,
        json!({"channels":256}),
    );
    step("skip", &s, 3, "pcmTap", 0, Target::Ios, json!(null));
    for (i, data) in [
        json!([1, 48000, 1, 20, 400]),
        json!([1, 2]),
        json!([1, 2, 3, 4, 5, 6]),
        json!([u64::MAX, u32::MAX, 255, u32::MAX, 65535]),
        json!([1, 2, 256, 3, 4]),
        json!([1, 2, 3, 4, 65536]),
        json!([1, 2, 3, 4.5, 5]),
    ]
    .into_iter()
    .enumerate()
    {
        let queued = step(
            &format!("array{i}"),
            &init,
            2,
            "pcmChunk",
            0,
            Target::Ios,
            data,
        );
        step(
            &format!("drain{i}"),
            &queued,
            3,
            "pcmTap",
            0,
            Target::Ios,
            json!(null),
        );
    }
    capture();
}
fn capture() {
    let mut seed = 813u32;
    for cap in [0, 2, 4] {
        let mut c = CaptureSession::new(cap);
        println!("pub fn test_capture{cap}() -> bool:\n\tvar s: FixedArray[u64,37]=fixed_new()\n\tvar dst: FixedArray[u64,40]=fixed_new()");
        let call = |op: u32, t: u64, a: bool, v: bool, r: Result<(), MediaError>| {
            let k = match r {
                Ok(()) => 0,
                Err(MediaError::Destroyed) => 1,
                Err(MediaError::AlreadyRecording) => 2,
                Err(MediaError::NotRecording) => 3,
                Err(MediaError::InvalidConfig(_)) => 4,
                _ => panic!(),
            };
            println!("\tif med_capture(edit s: s.as_mut_slice(), op: {op}, now: {t}, audio: {}, video: {}, codec: 0)!={k}: return false",a as u32,v as u32);
        };
        call(0, cap.into(), false, false, Ok(()));
        call(2, 0, false, false, c.stop_recording(0).map(drop));
        for (a, v, t) in [(false, false, 0), (true, true, 1000), (true, false, 20)] {
            call(
                1,
                t,
                a,
                v,
                c.start_recording(a, v, AudioCodec::Rfc6716Voice, t),
            )
        }
        for seq in 1..=5 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let peak_permille = if cap == 2 { 420 } else { (seed % 1001) as u16 };
            c.push_pcm_chunk(PcmChunk {
                seq,
                sample_rate_hz: 48000,
                channels: 1,
                duration_ms: 20,
                peak_permille,
            })
            .unwrap();
            println!("\tif med_push(edit s: s.as_mut_slice(), seq: {seq}, rate: 48000, channels: 1, duration: 20, peak: {peak_permille})!=0: return false");
        }
        for limit in [if cap == 2 { 16 } else { 0 }, 1, 16] {
            let r = c.drain_pcm_tap(limit);
            println!("\tif med_drain(edit s: s.as_mut_slice(), limit: {limit}, edit dst: dst.as_mut_slice())!={}: return false",r.len());
            for (i, item) in r.into_iter().enumerate() {
                let words = match item {
                    LossTolerantRecord::Gap {
                        dropped_count,
                        first_lost_seq,
                        last_lost_seq,
                        delivery_seq,
                    } => vec![delivery_seq, dropped_count, first_lost_seq, last_lost_seq],
                    LossTolerantRecord::Item {
                        producer_seq,
                        delivery_seq,
                        value: v,
                    } => vec![
                        delivery_seq,
                        0,
                        producer_seq,
                        v.seq,
                        v.sample_rate_hz.into(),
                        v.channels.into(),
                        v.duration_ms.into(),
                        v.peak_permille.into(),
                    ],
                };
                for (j, w) in words.iter().enumerate() {
                    println!("\tif dst[{}]!={w}: return false", 8 * i + j)
                }
            }
        }
        let out = c.stop_recording(1500).unwrap();
        println!("\tif s[1]!=1: return false");
        call(2, 1500, false, false, Ok(()));
        println!("\tif s[4]!={}: return false", out.fragmented_mp4 as u32);
        println!(
            "\tif s[5]!={} or s[2]!={} or s[3]!={}: return false",
            out.duration_ms, out.has_audio as u32, out.has_video as u32
        );
        c.destroy();
        call(3, 0, false, false, Ok(()));
        call(2, 0, false, false, c.stop_recording(0).map(drop));
        println!("\treturn true");
    }
}
fn edges() {
    use native::{MediaEdge, UnboundMediaEdge};
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut edge = UnboundMediaEdge::default();
    for (i, e) in [
        edge.start_audio_recording(0, AudioCodec::Aac).unwrap_err(),
        edge.capture_photo().unwrap_err(),
    ]
    .into_iter()
    .enumerate()
    {
        let MediaError::Unavailable(s) = e else {
            panic!()
        };
        let n = s.len();
        let op = i * 2;
        println!("pub fn test_edge{i}() -> bool:\n\tvar dst: FixedArray[u8,{n}]=fixed_new()\n\tlet code=med_unbound(dead: false, op: {op})\n\tif med_text(code:, arg: b\"\", edit dst: dst.as_mut_slice())!={n}: return false\n\treturn base_compare(a: dst.as_slice(), b: b{s:?})==0");
    }
    let mut h = DefaultHasher::new();
    (123u32, 456u64, 789u64, 123456u64, 3u64).hash(&mut h);
    let name = format!("exact-media-audio-123-456-789-{:016x}.m4a", h.finish());
    let n = name.len();
    println!("pub fn test_filename() -> bool:\n\tvar dst: FixedArray[u8,{n}]=fixed_new()\n\tif med_filename(prefix: b\"audio\", ext: b\"m4a\", pid: 123, tag: 456, seq: 789, nanos: 123456, attempt: 3, a: 0, b: 0, edit dst: dst.as_mut_slice())!={n}: return false\n\treturn base_compare(a: dst.as_slice(), b: b{name:?})==0");
}
