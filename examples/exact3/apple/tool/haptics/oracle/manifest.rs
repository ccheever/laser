include!(concat!(env!("AH_WORK"), "/value.rs"));
// Runs only in the reference checkout alongside the original read body.
#[test]
fn haptic_vectors_generated_manifest() {
    mod k {
        include!(concat!(env!("AH_WORK"), "/abi/haptic.rs"));
    }
    let mut corpus = Vec::new();
    let mut state = 0x2e79140au32;
    let mut accepted = 0;
    let mut refused = 0;
    let mut dst = [0; 512];
    for i in 0..1_000_000 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let cue = exact_plan::HAPTIC_KINDS[(state as usize >> 8) % 10];
        let v = match state % 13 {
            0 => json!({"other":false}),
            1 => json!({"apple":{"haptics":{}}}),
            2 => json!({"apple":[true,null]}),
            3 => json!({"apple":{"haptics":false}}),
            4 => json!({"apple":{"haptics":{cue:false}}}),
            5 => json!({"apple":{"haptics":{cue:{"key":state}}}}),
            6 => json!({"apple":{"haptics":{cue:format!("bad/{i}.ahap")}}}),
            7 => json!({"apple":{"haptics":{cue:format!("haptics/{i}\\x.ahap")}}}),
            8 => {
                json!({"apple":{"haptics":{cue:format!("haptics/{}x.ahap",char::from_u32(state%32).unwrap())}}})
            }
            9 => json!({"apple":{"haptics":{cue:"","unknown":null}}}),
            10 => json!({"apple":{"haptics":{cue:"haptics/name.AHAP"}}}),
            11 => json!({"apple":{"haptics":{cue:format!("haptics/\u{7f}{i}.ahap")}}}),
            _ => json!({"apple":{"haptics":{format!("unknown{i}"):null}}}),
        };
        let bytes = format!("{{\"ignored\":[{},[null]],\n{}", state, &v.to_string()[1..]);
        let value: Value = serde_json::from_str(&bytes).unwrap();
        let expected = match Patterns::read(Path::new("."), &value) {
            Ok(p) => {
                accepted += 1;
                packed(&p)
            }
            Err(e) => {
                refused += 1;
                let mut result = vec![2];
                result.extend(e.as_bytes());
                result
            }
        };
        let (mut cells, mut text) = (Vec::new(), Vec::new());
        value_fields(&value, &mut cells, &mut text);
        if i < 1024 {
            field(&mut corpus, bytes.as_bytes());
            field(&mut corpus, &cells.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>());
            field(&mut corpus, &text);
            field(&mut corpus, &expected);
        }
        dst.fill(255);
        let n = k::at_haptics_for_value(&cells, &text, &[], &mut dst).unwrap();
        assert_eq!(n, expected.len() as i64, "{bytes}");
        assert_eq!(&dst[..n as usize], &expected, "{bytes}");
        dst.fill(255);
        let n = k::at_haptics_for_manifest(bytes.as_bytes(), &[], &mut dst).unwrap();
        assert_eq!(n, expected.len() as i64, "{bytes}");
        assert_eq!(&dst[..n as usize], &expected, "{bytes}");
    }
    std::fs::write(concat!(env!("AH_WORK"), "/manifest.corpus"), corpus).unwrap();
    println!("MANIFEST {accepted} {refused}");
}
