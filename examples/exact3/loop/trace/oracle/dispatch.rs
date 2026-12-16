// Included in the instrumented hourly sibling, never the adapter.
use super::Command;
use serde_json::{json, Value};

fn verify_bits(expected: &Value, actual: &Value) {
    assert_eq!(expected, actual);
    match expected {
        Value::Number(n) if n.is_f64() => {
            assert_eq!(n.as_f64().unwrap().to_bits(), actual.as_f64().unwrap().to_bits())
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                verify_bits(x, &actual[i]);
            }
        }
        Value::Object(m) => {
            for (key, x) in m {
                verify_bits(x, &actual[key]);
            }
        }
        _ => {}
    }
}

pub fn dispatch_trials(count: u32) {
    let samples = [0u64, (-0.0f64).to_bits(), f64::INFINITY.to_bits(), f64::NEG_INFINITY.to_bits(),
        f64::NAN.to_bits(), 1, 0x8000000000000001, 0x3fe5555555555555, f64::MAX.to_bits()];
    let mut seed = 0xc44a77c052255525_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed
    };
    for i in 0..count {
        let mut observations=reference::parse(br#"[{"id":"old","command":"true","writes":[],"provisional":true}]"#).unwrap();
        if i % 5 == 0 {observations.clear();}
        let initial=serde_json::to_vec(&observations).unwrap();
        let table=decode(&initial).unwrap();
        let mut commands=vec![];
        for j in 0..(if i<9 {1} else if i==9 {0} else {1+next()%5}) {
            let mode=if i<9 {0} else if i<16 {i as u64-10} else {next()%6};
            let id=if j%2==0 {"old"} else {"added"};
            let mut c=Command::default();
            c.command=format!("echo {i} \"α\"");
            c.units=vec!["unit-one".into(),"two".into()];
            let mut timing=|| f64::from_bits(samples.get(i as usize).copied().unwrap_or_else(&mut next));
            c.seconds=timing();
            c.processor_seconds=timing();
            c.build_seconds=timing();
            c.status=if mode>=4 {"failed"} else {"passed"}.into();
            if mode==5 {c.log_tail=Some("log\nend".into());}
            if mode!=3 {c.apple_trace_request=Some(id.into());}
            if mode<=1 || mode==5 {
                let mut row=reference::parse(br#"[{"id":"x","command":"new","writes":["x","y"]}]"#).unwrap().pop().unwrap();
                row.id=id.into();
                if i%2==0 {
                    row.simctl=Some(vec!["boot".into(),"list".into()]);
                    row.slots=Some(i as usize);
                }
                row.recording=row.recording();
                c.apple_trace=Some(row);
            }
            commands.push(c);
        }
        let mut output=Output::default();
        let errors=output.publish(table,&commands);
        let elapsed=f64::from_bits(samples.get(i as usize).copied().unwrap_or_else(&mut next));
        let mut cursor=3;
        let actual=output.value(&mut cursor,elapsed);
        assert_eq!(cursor,3+output.result[2] as usize);
        // ORIGINAL_OUTCOMES
        assert_eq!(errors,failures.len() as u64,"case {i}");
        let expected_bytes=if failures.is_empty() {format!("{}\n",serde_json::to_string_pretty(&observations).unwrap())} else {String::new()};
        assert_eq!(expected_bytes.as_bytes(),output.file(),"case {i}");
        let expected=// ORIGINAL_REPORT
        verify_bits(&expected,&actual);
        if i<20 {
            // Only save the wire image after decoding it through the adapter
            // and comparing all fields and floating point bits to Rust.
            let mut expected_data=output.bytes.clone();
            let span=output.result[1];
            expected_data.truncate((span>>32) as usize+span as u32 as usize);
            println!("{}",json!([output.input,&output.result[..cursor],String::from_utf8(expected_data).unwrap(),expected]));
        }
    }
    eprintln!("dispatch trials {count}");
}
