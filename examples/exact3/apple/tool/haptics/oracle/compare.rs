mod ahap;
mod k {
    include!(concat!(env!("AH_WORK"), "/abi/haptic.rs"));
}
use std::hint::black_box;

fn rust(input: &[u8]) -> Vec<u8> {
    match ahap::validate(input) {
        Ok(v) => {
            let mut bytes = vec![v.audio as u8];
            for s in v.waveforms {
                bytes.extend((s.len() as u32).to_le_bytes());
                bytes.extend(s.as_bytes());
            }
            bytes
        }
        Err(s) => {
            let mut bytes = vec![2];
            bytes.extend(s.as_bytes());
            bytes
        }
    }
}
fn laser(input: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0; input.len() + 256];
    let mut n = k::at_ahap_validate(input, &mut bytes).unwrap();
    if n < 0 {
        bytes.resize((-n) as usize, 0);
        n = k::at_ahap_validate(input, &mut bytes).unwrap();
    }
    assert!(n > 0);
    bytes.truncate(n as usize);
    bytes
}

fn compare(input: &[u8]) -> bool {
    let a = rust(input);
    let b = laser(input);
    if a != b {
        panic!(
            "input {input:?}\n{}\nRust {:?}\nK {:?}",
            String::from_utf8_lossy(input),
            String::from_utf8_lossy(&a),
            String::from_utf8_lossy(&b)
        );
    }
    a[0] != 2
}
const MIXED: &[u8] = br#"{"Version":1,"Pattern":[
        {"Event":{"Time":0,"EventType":"HapticTransient"}},
        {"Event":{"Time":0,"EventType":"AudioCustom","EventWaveformPath":"haptics/tap.wav"}}
    ]}"#;

// Compare full frames before timing. Keep outputs black-boxed inside the loop.
fn scale() {
    for (case, max) in [("path", 1 << 20), ("marks", 200_000), ("waveforms", 50_000)] {
        for n in [max / 16, max / 4, max] {
            let event = match case {
                "path" => format!(r#"{{"Event":{{"Time":0,"EventType":"AudioCustom","EventWaveformPath":"haptics/{}"}}}}"#, "a".repeat(n)),
                "marks" => format!(r#"{{"Event":{{"Time":0,"EventType":"{}"}}}}"#, "\u{301}".repeat(n)),
                _ => vec![r#"{"Event":{"Time":0,"EventType":"AudioCustom","EventWaveformPath":"haptics/a"}}"#;n].join(","),
            };
            let src = format!(r#"{{"Version":1,"Pattern":[{event}]}}"#);
            let input = src.as_bytes();
            let reference = rust(input);
            assert_eq!(reference[0], if case=="marks" { 2 } else { 1 });
            assert!(reference == laser(input), "{case} {n}");
            let mut pairs = [[0u128; 5]; 2];
            for trial in 0..5 {
                for side in [trial%2,1-trial%2] {
                    let f = if side==0 {rust} else {laser};
                    let start = std::time::Instant::now();
                    let actual = f(black_box(input));
                    pairs[side][trial] = start.elapsed().as_nanos();
                    assert!(black_box(actual) == reference);
                }
            }
            println!("{case} {n} {} {} {:?} {:?}", input.len(), reference.len(), pairs[0], pairs[1]);
        }
    }
}

fn main() {
    if let Some(which) = std::env::args().nth(1) {
        if which == "scale" { return scale(); }
        let f = if which == "rust" { rust } else { laser };
        let reference = rust(MIXED);
        assert_eq!(f(MIXED), reference);
        let start = std::time::Instant::now();
        let mut count = 0;
        for _ in 0..20000 {
            let bytes = f(black_box(MIXED));
            assert_eq!(black_box(bytes), reference);
            count += 1;
        }
        println!("{} {count}", start.elapsed().as_nanos());
        return;
    }
    let mut x = 0x71541d83u32;
    let mut yes = 0;
    let mut no = 0;
    // The mutation trials use actual Rust frames from this generator, including
    // invalid bytes, depth limits and a deterministic sample of the grammar.
    let mut corpus = Vec::new();
    let mut check = |input: &[u8]| {
        if yes + no < 4096 {
            for bytes in [input, rust(input).as_slice()] {
                corpus.extend((bytes.len() as u32).to_le_bytes());
                corpus.extend(bytes);
            }
        }
        if compare(input) { yes += 1 } else { no += 1 }
    };
    for input in [
        "\n{}", "{\"Version\":1,\"Pattern\":[1\n,\n\x0c]}",
        r#"{"Version":1,"Pattern":[{"Event":{},"Parameter":{}}]}"#,
        r#"{"Version":1,"Pattern":[{"Event":{"Time":12345678901234567890,"EventType":"HapticTransient"}}]}"#,
    ] { check(input.as_bytes()); }
    for b in 0..=255 {
        let mut sample = br#"{"Version":1,"Metadata":"#.to_vec();
        sample.push(b);
        sample.extend_from_slice(br#","Pattern":[]}"#);
        check(&sample);
        check(&[b'[', b'"', b, b'"', b']']);
    }
    for n in [0, 1, 124, 125, 126, 127, 128, 129, 512] {
        check(
            format!(
                r#"{{"Version":1,"Metadata":{}0{},"Pattern":[]}}"#,
                "[".repeat(n),
                "]".repeat(n)
            )
            .as_bytes(),
        );
    }
    for _ in 0..1_000_000 {
        let mut pick = |choices: &[&'static str]| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            choices[((x >> 8) as usize) % choices.len()]
        };
        let kind = pick(&[
            "HapticContinuous",
            "HapticTransient",
            "AudioContinuous",
            "AudioCustom",
            "x",
            "HapticTransient",
            "AudioCustom",
        ]);
        let time = pick(&[
            "0", "1.0", "-1e-75", "-0", "-1", "2e38", "3.4e38", "3.5e38", "1.5", "1e-90", "9223372036854775808", "12345678901234567890",
        ]);
        let duration = pick(&["0", "1", "30", "30.0000001", "-1", "1e-50", "2e38", "0.01"]);
        let option = pick(&[
            "",
            r#","EventWaveformPath":"audio/,].wav""#,
            r#","EventWaveformPath":"\u2003 ""#,
            r#","EventWaveformLoopEnabled":true,"EventWaveformPath":"x""#,
            r#","EventWaveformUseVolumeEnvelope":false"#,
            "",
        ]);
        let id = pick(&[
            "Sustained",
            "HapticIntensity",
            "HapticSharpness",
            "AudioVolume",
            "AudioPan",
            "AttackTime",
            "Other",
        ]);
        let value = pick(&[
            "1", "0", "false", "null", "1e40", "-0.25", "true", "[]", "-1e-65", "18446744073709551615",
        ]);
        let more = pick(&["", ",", "\n,", ",\r\n", "\n,\n\x0c"]);
        let prefix = pick(&[
            "",
            r#"{"Parameter":{"Time":0,"ParameterID":"AudioVolumeControl","ParameterValue":1}},"#,
            r#"{"ParameterCurve":{"Time":0,"ParameterID":"AudioPanControl","ParameterCurveControlPoints":[]}},"#,
            "",
        ]);
        let seed = x;
        let s = format!(
            r#"{{"Metadata":[{{"seed":{seed}}}],"Pattern":[{prefix}{{"Event":{{"Time":{time},"EventType":"{kind}","EventDuration":{duration}{option},"EventParameters":[{{"ParameterID":"{id}","ParameterValue":{value}}}]{more}}}}}{more}],"Version":1{more}}}"#
        );
        if seed & (1 << 16) == 0 { check(format!("\n{s}").as_bytes()); } else { check(s.as_bytes()); }
    }
    std::fs::write("ahap.corpus", corpus).unwrap();
    println!("{} {yes} {no}", yes + no);
}
