use super::apple_trace as reference;
use std::hint::black_box;
use std::time::Instant;
mod k {
    include!(env!("TRACE_BINDINGS"));
}

pub fn run() {
    let cases = include_str!("../checks/tests/apple_trace.rs");
    let mut ids: Vec<_> = cases.split('"').filter(|s| s.starts_with("apple-") && !s.contains('{')
        || *s == "copied/trace-fixture.toml#copy[0]").map(String::from).collect();
    ids.sort();
    ids.dedup();
    assert!(ids.iter().any(|s|s == "apple-first"));
    if std::env::args().nth(1).as_deref() == Some("bench") {
        for round in 0..10 {
            for index in 0..2 {
                let rust = (round + index) % 2 == 0;
                let start = Instant::now();
                let mut count = 0;
                for _ in 0..10000 {
                    for id in &ids {
                        let text = if rust {
                            reference::refresh_command(black_box(id))
                        } else {
                            let mut buf = vec![0; 80+id.len()*4];
                            let n = k::lo_trace_message(0, black_box(id.as_bytes()), &mut buf).unwrap();
                            buf.truncate(n as usize);
                            String::from_utf8(buf).unwrap()
                        };
                        count += black_box(text).len();
                    }
                }
                println!("{round},{},{count},{}", if rust {"rust"} else {"k"}, start.elapsed().as_nanos());
            }
        }
        return;
    }
    ids.extend(["", "a b", "quotes'\"\\$!", "^^^", "a\nb", "☃"].map(String::from));
    ids.extend((1..=127u8).map(|c|(c as char).to_string()));
    let mut seed = 0x74726163u32;
    for _ in 0..24 {
        let mut id = String::new();
        for _ in 0..16 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            id.push((1+(seed%127) as u8) as char);
        }
        ids.push(id);
    }
    for id in ids {
        for (kind, answer) in [reference::refresh_command(&id),reference::orphan(&id),reference::stale(&id)].iter().enumerate() {
            println!("{}",serde_json::json!([kind,id,answer]));
        }
    }
}
