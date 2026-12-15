// Shadow only calls in the copied test module. Keep the decoder and assertions intact.
fn validate(bytes: &[u8]) -> Result<Validation, String> {
    let result = super::validate(bytes);
    let frame = match &result {
        Ok(v) => json!([v.audio, v.waveforms]),
        Err(e) => json!(e),
    };
    println!(
        "VECTOR {}",
        json!(["ahap", std::str::from_utf8(bytes).unwrap(), frame])
    );
    result
}
#[test]
fn boundaries() {
    for input in [
        "{}",
        "[]",
        "null",
        "true",
        "0",
        "1.1",
        "\"s\"",
        "{\"Version\":1}",
        r#"{"Version":1,"Pattern":[{}]}"#,
        r#"{"Version":1,"Pattern":[{"Wrong":{}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":null}]}"#,
        r#"{"Version":1,"Pattern":null}"#,
        r#"{"Version":null,"Pattern":[]}"#,
        r#"{"Version":1,"Pattern":[],"extra":null}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"EventType":0,"Time":0}}]}"#,
    ] {
        let _ = validate(input.as_bytes());
    }
    let _ = validate(include_bytes!(concat!(
        env!("RUST_TREE"),
        "/apps/plant-life/haptics/harvest.ahap"
    )));
}
#[test]
fn extended() {
    let event = json!({"Event":{"Time":0,"EventType":"HapticTransient"}});
    for id in [
        "HapticIntensityControl",
        "HapticSharpnessControl",
        "HapticAttackTimeControl",
        "HapticDecayTimeControl",
        "HapticReleaseTimeControl",
        "AudioVolumeControl",
        "AudioPanControl",
        "AudioPitchControl",
        "AudioBrightnessControl",
        "AudioAttackTimeControl",
        "AudioDecayTimeControl",
        "AudioReleaseTimeControl",
        "\t\u{301}",
        "",
    ] {
        for val in [1.0, 1e39] {
            let _=validate(json!({"Version":1,"Pattern":[event,{"Parameter":{"ParameterID":id,"ParameterValue":val,"Time":0}}]}).to_string().as_bytes());
        }
    }
    for id in [
        "AudioVolume",
        "AudioPitch",
        "AudioBrightness",
        "AttackTime",
        "DecayTime",
        "ReleaseTime",
        "Sustained",
        "HapticIntensity",
        "HapticSharpness",
        "x",
    ] {
        for kind in ["AudioContinuous", "HapticTransient"] {
            let _=validate(json!({"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":kind,"EventDuration":1,"EventParameters":[{"ParameterID":id,"ParameterValue":1}]}}]}).to_string().as_bytes());
        }
    }
    for path in ["\u{2003}", "haptics/\\\"test,].wav", "\u{1f40d}", ""] {
        let e = json!({"Event":{"Time":0,"EventType":"AudioCustom","EventWaveformPath":path,"EventDuration":1,"EventWaveformLoopEnabled":true}});
        let _ = validate(
            json!({"Version":1,"Pattern":[e,e,event]})
                .to_string()
                .as_bytes(),
        );
    }
    for s in [
        r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"HapticTransient","EventWaveformLoopEnabled":false}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"HapticTransient","EventWaveformUseVolumeEnvelope":false}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"HapticTransient","EventWaveformPath":"x"}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"EventType":"HapticTransient","Time":0}},{"ParameterCurve":{"ParameterID":"AudioPanControl","Time":0,"ParameterCurveControlPoints":[{"Time":0,"ParameterValue":1},{"Time":0,"ParameterValue":2}]}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"EventType":"HapticTransient","Time":0}},{"ParameterCurve":{"ParameterID":"AudioPanControl","Time":0,"ParameterCurveControlPoints":[]}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"EventType":"AudioCustom","Time":0,"EventWaveformPath":"x"}},{"Event":{"EventType":"Tap","Time":0}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"HapticTransient"}}]}x"#,
        r#"{"Version":1,"Pattern":[{"Parameter":{"ParameterID":"AudioPanControl","Time":0,"ParameterValue":0}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"HapticTransient","EventParameters":[{"ParameterID":"AttackTime","ParameterValue":1e39}]}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"x\n\t\u0000\u0301"}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"HapticTransient"}}],}"#,
        r#"{"Version":1,"Pattern":[,]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"HapticTransient"}}],,"x":0}"#,
    ] {
        let _ = validate(s.as_bytes());
    }
}

#[test]
fn strict_curve_and_commas() {
    for input in [
        "{\"Version\":1,\"Pattern\":[], \t}",
        "{\"Version\":1,\"Pattern\":[],\t}",
        r#"{"Version":1,"Pattern":[{"ParameterCurve":{"Time":0,"ParameterID":null,"ParameterCurveControlPoints":[]}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"Time":0,"EventType":"HapticTransient","EventParameters":[{"ParameterID":"AttackTime","ParameterValue":0.5}]}}]}"#,
    ] {
        let _ = validate(input.as_bytes());
    }
}

#[test]
fn field_errors() {
    for value in [
        "true",
        "false",
        "null",
        "0",
        "18446744073709551615",
        "-9223372036854775808",
        "1e22",
        "\"s\"",
        "[]",
        "{}",
    ] {
        for entry in [
            value.to_string(),
            format!(r#"{{"Parameter":{{"Time":{value}}}}}"#),
            format!(
                r#"{{"ParameterCurve":{{"ParameterCurveControlPoints":[],"ParameterID":{value},"Time":0}}}}"#
            ),
        ] {
            let _ = validate(format!(r#"{{"Version":1,"Pattern":[{entry}]}}"#).as_bytes());
        }
    }
}
