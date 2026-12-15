fn generate<'a>(
    i: usize,
    x: u64,
    name: &'a str,
    state: &mut ReducerState,
    v: Value,
    target: Target,
) -> (u32, &'a str, Value) {
    state.session["a"] = v.clone();
    state.session["z"] = json!(name);
    state.session["startedAtMs"] = json!(x.rotate_left(2));
    state.session["recording"] = json!(x & 2 != 0);
    state.session["recordedBoxes"] = if x & 4 == 0 {
        json!(["ftyp", "moof", name])
    } else {
        v.clone()
    };
    let ch = [0, 1, 255, 256, 257][(x as usize) % 5];
    let peak = [x & 65535, 65535, 65536][(x >> 45) as usize % 3];
    let chunk = match (x >> 20) % 6 {
        0 => v.clone(),
        1 => json!([x, 48000, ch, 20, peak]),
        2 => json!([v, 4, ch, 20, peak]),
        3 => json!([x, 1, 1, 20, 0, 1]),
        _ => {
            json!({"channels":ch,"duration_ms":20,"extra":v,"seq":x,"peak_permille":peak,"sample_rate_hz":48000})
        }
    };
    state.session["pcmRing"] = json!([{"chunk":chunk,"producerSeq":1}]);
    state.session["pcmCapacity"] = json!(x % 3);
    if x & 8 != 0 {
        state.session["pendingGap"] = match x % 3 {
            0 => json!({"first":1,"last":2}),
            1 => json!({"a":v,"last":2,"z":name}),
            _ => json!({}),
        }
    }
    let saved = state.session.clone();\n    if i % 1024 == 0 {
        state.session["nextDeliverySeq"] = json!(u64::MAX);
        state.session["pendingGap"] = match (i / 1024) % 3 {
            0 => json!({"first":2,"last":1}),
            1 => json!({"first":0,"last":u64::MAX}),
            _ => json!({}),
        };
    }
    // Every generated chunk reaches the decoder, including cases whose
    // main operation below only appends a chunk or touches recording state.
    let env = StepEnv {
        now_ms: x,
        target,
        provider: "default".into(),
        grants: Default::default(),
        binding: exact_module_door::Binding::Double,
    };
    let input = ReducerInput::StreamTick {
        stream_name: "pcmTap".into(),
    };
    let (next, effects) = MediaReducer.step(state, &input, &env);
    let expected = serde_json::to_vec(&(&next.session, &effects)).unwrap();
    let session = state.session.to_string();
    let mut dst = vec![0; expected.len() + 32];
    let n = k::med_profile_step(
        3,
        b"pcmTap",
        0,
        x,
        target.as_str().as_bytes(),
        session.as_bytes(),
        state.durable.to_string().as_bytes(),
        b"null",\n        false,
        &mut dst,
    )
    .unwrap_or_else(|e| panic!("PCM case {i} {session}: {e:?}")) as usize;
    assert_eq!(
        dst.get(..n),
        Some(expected.as_slice()),
        "PCM case {i} {session}"
    );
    state.session = saved;\n    match i % 9 {
        0 => (1, "startAudioRecording", v),
        1 => (1, "stopAudioRecording", v),
        2 => (1, "takePhoto", v),
        3 => (2, "configurePcmRing", json!({"capacity":v})),
        4 => (2, "pcmChunk", chunk),
        5 => (2, "recordedBoxes", json!({"boxes":v})),
        6 | 7 => (3, "pcmTap", v),
        _ => (1, name, v),
    }
}
