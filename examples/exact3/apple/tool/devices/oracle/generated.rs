// One deterministic stream per entry. The oracle links the stock library,
// with unmodified private items copied out of its source by private.py.
use exact_apple_tool::{Failure, Result, interactive::*};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    process::{Child, Command},
    sync::mpsc::{Receiver, channel},
    time::Instant,
};
include!("private.inc");
include!("files.inc");
mod k {
    include!(env!("DEVICE_ABI"));
    #[link(name = "generated", kind = "static")]
    unsafe extern "C" {}
}

use k as device_ffi;
use std::sync::atomic::{AtomicUsize, Ordering};
static RANK_CALLS: AtomicUsize = AtomicUsize::new(0);
// Feed the original function and K the same ordered command outcomes.
mod installations {
    use super::*;
    static OUTCOMES: AtomicUsize = AtomicUsize::new(0);
    mod simulator {
        use super::*;
        pub fn simctl(args: &[&str]) -> std::result::Result<(), ()> {
            assert_eq!(args[0], "get_app_container");
            let bits = OUTCOMES.load(Ordering::Relaxed);
            OUTCOMES.store(bits >> 1, Ordering::Relaxed);
            (bits & 1 != 0).then_some(()).ok_or(())
        }
    }
    include!("installed.inc");

    pub fn verify(sims: &[HumanSimulator], bits: usize, out: &mut [u8]) {
        OUTCOMES.store(bits, Ordering::Relaxed);
        let expected = installed_on(sims, "org.test");
        let mut bytes = Vec::new();
        let mut hits = Vec::new();
        for (i, sim) in sims.iter().enumerate() {
            bytes.extend_from_slice(&(sim.udid.len() as u32).to_le_bytes());
            bytes.extend_from_slice(sim.udid.as_bytes());
            if bits & (1 << i) != 0 {
                hits.push(i as u32);
            }
        }
        let n = k::at_devices_installed_set(&bytes, cfg!(target_os = "macos"), &hits, out).unwrap();
        let mut encoded = Vec::new();
        for id in expected {
            encoded.extend_from_slice(&(id.len() as u32).to_le_bytes());
            encoded.extend_from_slice(id.as_bytes());
        }
        assert_eq!(
            out.get(..n as usize),
            Some(encoded.as_slice()),
            "{sims:?} {bits}"
        );
    }
}

mod fixtures {
    include!("generated_fixtures.inc");
}
mod adapter {
    use super::{k as device_ffi, *};
    include!("rows.inc");
    pub fn capacity() {
        let mut calls = 0;
        let failed = inventory_rows(0, |d| {
            calls += 1;
            assert_eq!(d.len(), 256);
            Ok(u64::MAX)
        });
        assert!(failed.is_err() && calls == 1);
        let mut sizes = Vec::new();
        let failed = inventory_rows(0, |d| {
            sizes.push(d.len());
            Ok((3u64 << 32) | (d.len() + 1) as u64)
        });
        assert!(failed.is_err());
        assert_eq!(sizes, [256, 257]);
        let devices = vec![json!({"name":"iPhone","udid":"a"}); 64];
        let input =
            json!({"devices":{(format!("SimRuntime.iOS-17-2-1-{}", "a".repeat(256))):devices}})
                .to_string();
        let result = parse_available_simulators(&input, &BTreeSet::new()).unwrap();
        assert_eq!(result.len(), 64);
        assert_eq!(
            result,
            super::parse_available_simulators(&input, &BTreeSet::new()).unwrap()
        );
    }
}
include!("value.inc");
fn check(raw: &str, actual: u64, out: &[u8], tag: u64, text: &str) {
    assert_eq!(
        (actual >> 32, out.get(..actual as u32 as usize)),
        (tag, Some(text.as_bytes())),
        "{raw:?} expected {text:?}, got {:?}",
        String::from_utf8_lossy(&out[..(actual as u32 as usize).min(out.len())])
    );
}

fn main() {
    adapter::capacity();
    let mut seed = 0xf14dd38au32;
    let pin = exact_apple_tool::simulator::SimulatorPin {
        runtime: "R",
        device_type: "D",
    };
    let local = SimulatorPin {
        runtime: "R",
        device_type: "D",
    };
    let (send, lines) = channel();
    let events = Events {
        child: Command::new("true").spawn().unwrap(),
        lines,
    };
    let mut out = vec![0; 1 << 18];
    let mut triple = [0; 3];
    let mut pid = [0];
    let mut counts = [0u64; 5];
    let pool = BTreeSet::new();
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed;
        fixtures::run(x, &mut out);
        let byte = (i % 256) as u8;
        let ch = char::from(byte);
        let value = match i % 10 {
            0 => format!("org.exact:{x}\r\nz:\u{2003} +{x}"),
            1 => format!(":{x}\n:{ch}"),
            2 => format!(" {ch}:{x}"),
            3 => format!(":{x}0"),
            4 => format!("n: -{}", x >> 1),
            5 => format!(":{ch}{x}"),
            6 => format!(":{}\nnoise", x >> 2),
            7 => format!("{x}"),
            8 => format!(": +000{x}"),
            _ => format!(":0\nx:{x}\r"),
        };
        assert_eq!(
            k::at_parse_launch_pid(value.as_bytes()).unwrap(),
            parse_launch_pid(&value).unwrap_or(0),
            "{value:?}"
        );
        let status = k::at_simulator_start(value.as_bytes(), &mut pid, 0).unwrap();
        assert_eq!(
            (status == 0).then_some(pid[0]),
            parse_answer(&value).ok(),
            "{value:?}"
        );
        let version = format!(
            "SimRuntime.iOS-{}-{}-{}",
            x % 30,
            x >> 8,
            match i % 7 {
                5 => "1".to_owned(),
                6 => "0".to_owned(),
                0 => format!("{ch}{x}"),
                1 => format!("{x}-tail"),
                2 => format!("{x}0"),
                3 => String::new(),
                _ => x.to_string(),
            }
        );
        let valid = k::at_parse_ios_version(version.as_bytes(), &mut triple).unwrap();
        assert_eq!(
            valid.then_some((triple[0], triple[1], triple[2])),
            parse_ios_version(&version),
            "{version:?}"
        );
        let h = HumanSimulator {
            runtime: version,
            udid: value.clone(),
            state: if x & 8 != 0 {
                "Booted".into()
            } else {
                value.clone()
            },
            name: if i % 11 == 0 {
                "iPhone".into()
            } else {
                format!("{}{}", if x & 1 == 0 { "iPhone" } else { "" }, ch)
            },
            device_type: if x & 2 == 0 {
                "xxiPhone".into()
            } else {
                value.clone()
            },
        };
        assert_eq!(
            k::at_is_booted(h.state.as_bytes()).unwrap(),
            h.is_booted(),
            "{h:?}"
        );
        assert_eq!(
            k::at_is_iphone(h.name.as_bytes(), h.device_type.as_bytes()).unwrap(),
            h.is_iphone(),
            "{h:?}"
        );
        let n = k::at_os_label(h.runtime.as_bytes(), &mut out).unwrap();
        check(&h.runtime, n.into(), &out, 0, &h.os_label());
        let id = (i % 3 != 0).then_some(x);
        let n = k::at_log_predicate(id.is_some(), x, &mut out).unwrap();
        check(&value, n.into(), &out, 0, &log_predicate(id));
        let other = HumanSimulator {
            udid: format!("B{x}"),
            name: "iPhone 17 Pro".into(),
            runtime: "SimRuntime.iOS-17-1".into(),
            state: "Booted".into(),
            device_type: "device-Pro".into(),
        };
        let choices = [other.clone(), h.clone(), other];
        let sims = &choices[..i % 4];
        installations::verify(sims, (x >> 16) as usize, &mut out);
        let remembered = (x & 4 != 0).then_some(h.udid.as_str());
        let query = match i % 9 {
            0 => Some(h.udid.as_str()),
            1 => Some("  ipHONE "),
            2 => Some(""),
            3 => Some(h.name.as_str()),
            4 => Some("B"),
            5 => Some("impossible"),
            _ => None,
        };
        let installed = if x & 1 != 0 {
            BTreeSet::from([h.udid.clone()])
        } else {
            BTreeSet::new()
        };
        assert_eq!(
            adapter::sort_candidates(sims, remembered),
            sort_candidates(sims, remembered),
            "{sims:?} {remembered:?}"
        );
        assert_eq!(
            RANK_CALLS.load(Ordering::Relaxed),
            2 * i + 1,
            "sort skipped K on {sims:?}"
        );
        assert_eq!(
            adapter::select_simulator(sims, query, &installed, remembered),
            select_simulator(sims, query, &installed, remembered),
            "{sims:?} {query:?} {installed:?} {remembered:?}"
        );
        assert_eq!(
            RANK_CALLS.load(Ordering::Relaxed),
            2 * i + 2,
            "selection skipped K on {sims:?}"
        );
        let raw = match i % 17 {
            0 => format!(
                "{{\"devices\":{{\"SimRuntime.iOS-{}\":[{{\"udid\":\"{x}\",\"name\":\"iPhone\",\"state\":\"Booted\"}}]}}}}",
                x % 32
            ),
            1 => format!(
                "{{\"runtimes\":[{{\"identifier\":\"R\",\"version\":\"{x}\",\"buildversion\":\"B\",\"isAvailable\":true,\"supportedDeviceTypes\":[{{\"identifier\":\"D\"}}]}}],\"devicetypes\":[{{\"identifier\":\"D\"}}]}}"
            ),
            2 => format!(
                "{{\"devices\":null,\"devices\":{{\"R\":[{{\"udid\":\"U\",\"state\":\"Booted\",\"deviceTypeIdentifier\":\"{}\"}}]}}}}",
                if x & 2 == 0 { "D" } else { "X" }
            ),
            3 => format!("[\n{x},\"{ch}\"]"),
            4 => format!("[{x},\n{ch}]"),
            5 => format!("{{\"x\":\"\\u{:04x}\"}}", x % 65536),
            6 => format!("{{\"devices\":{{}},\"x\":{x},}}"),
            7 => format!(
                "{{\"runtimes\":[{{\"identifier\":\"R\",\"isAvailable\":false}}],\"x\":{x}}}"
            ),
            8 => format!("[\n{{\"a\":[null,true,false,{x}]}}]"),
            9 => format!("{{\"eventMessage\":\"{x}\""),
            10 => format!(
                "{{\"devices\":{{\"SimRuntime.iOS-17\":[{{\"udid\":\"{x}\",\"name\":\"exact3-a\"}},null]}}}}"
            ),
            11 => format!("{{\"a\":{x},\"a\":{x}}}"),
            12 => format!("{ch}{x}"),
            13 => String::new(),
            14 => format!("{{\"x\":-{}e{}}}", x, x % 400),
            15 if i < 4096 => {
                let depth = 125 + x as usize % 6;
                format!("{}{x}{}", "[".repeat(depth), "]".repeat(depth))
            }
            15 if i < 4200 => format!("\"{}\"", "a".repeat(65536)),
            _ => format!("{{\"devices\":{{}},\"runtimes\":[],\"x\":{x}}}"),
        };
        assert_eq!(
            native_value(raw.as_bytes()),
            serde_json::from_str::<Value>(&raw).map_err(|e| e.to_string()),
            "{raw:?}"
        );
        let second = json!([{"id":value},{"id":value},{"id":h.name},{"id":""}]).to_string();
        let path = std::path::Path::new(match i % 5 {
            0 => ".json",
            1 => "file.JSON",
            2 => "x.json",
            3 => "empty",
            _ => "..json",
        });
        let files = [
            (path, raw.as_str()),
            (std::path::Path::new("a.json"), second.as_str()),
        ];
        let mut frames = Vec::new();
        for (filename, data) in files {
            let n = k::at_read_pool_udids(
                filename.as_os_str().as_encoded_bytes(),
                data.as_bytes(),
                &mut out,
            )
            .unwrap();
            frames.extend_from_slice(&out[..n as usize]);
        }
        let n = k::at_pool_merge(&frames, &mut out).unwrap();
        let mut bytes = &out[..n as usize];
        let mut sorted = Vec::new();
        while !bytes.is_empty() {
            let n = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
            sorted.push(std::str::from_utf8(&bytes[4..4 + n]).unwrap());
            bytes = &bytes[4 + n..];
        }
        assert_eq!(
            sorted,
            ids_for(&files).into_iter().collect::<Vec<_>>(),
            "{files:?}"
        );
        let mut memory = format!("\\n {value}\\t").into_bytes();
        memory.extend_from_slice(&x.to_le_bytes());
        memory.push(byte);
        for trim in [true, false] {
            let n = k::at_simctl_output(&memory, trim, &mut out).unwrap();
            let text = String::from_utf8_lossy(&memory);
            assert_eq!(
                &out[..n as usize],
                if trim { text.trim() } else { &text }.as_bytes(),
                "{memory:?} trim {trim}"
            );
        }
        let n = k::at_read_remembered(&memory, &mut out).unwrap();
        assert_eq!(
            (n != 0).then(|| std::str::from_utf8(&out[..n as usize]).unwrap()),
            self::remembered(&memory).as_deref(),
            "{memory:?}"
        );
        let mut spans = [0; 2];
        let pair = format!("null{raw}");
        let ends = [4, pair.len() as u32];
        let read = k::at_devices_lease_read(raw.as_bytes(), &mut out).unwrap();
        if let Err(e) = serde_json::from_str::<Value>(&raw) {
            assert_eq!(&out[..read as usize], e.to_string().as_bytes(), "{raw:?}");
        } else {
            assert_eq!(read, 0, "{raw:?}");
        }
        let list = k::at_devices_lease_list(pair.as_bytes(), &ends, &mut spans, &mut out).unwrap();
        match serde_json::from_str::<Value>(&raw) {
            Ok(v) => {
                check(&pair, list, &out, 0, &format!("[null,{v}]"));
                assert_eq!(spans, [4, (4u64 << 32) | raw.len() as u64], "{raw:?}");
            }
            Err(_) => assert_eq!(list, u64::MAX, "{raw:?}"),
        }
        let code = k::at_lease_json(raw.as_bytes(), &mut out).unwrap();
        match serde_json::from_str::<Value>(&raw) {
            Ok(v) => check(&raw, code, &out, 0, &v.to_string()),
            Err(e) => check(&raw, code, &out, 1, &e.to_string()),
        }
        let actual = k::at_simulator_pin_validate(raw.as_bytes(), b"R", b"D", &mut out).unwrap();
        let (tag, text) = match pin.validate(&raw) {
            Ok(s) => (0, s),
            Err(Failure::Environment(s)) => (1, s),
            Err(e) => (2, e.to_string()),
        };
        counts[tag as usize] += 1;
        check(&raw, actual, &out, tag, &text);
        let actual = k::at_parse_available_simulators(raw.as_bytes(), &[], &mut out).unwrap();
        let reference = parse_available_simulators(&raw, &pool);
        assert_eq!(
            adapter::parse_available_simulators(&raw, &pool).map_err(|e| e.to_string()),
            reference
                .as_ref()
                .map(Clone::clone)
                .map_err(|e| e.to_string()),
            "{raw:?}"
        );
        let (tag, text) = match reference {
            Ok(v) => (0, serde_json::to_string(&v).unwrap()),
            Err(e) => (2, e.to_string()),
        };
        check(&raw, actual, &out, tag, &text);
        let actual =
            k::at_simulator_pin_booted(raw.as_bytes(), b"R", b"D", b"U", &mut out).unwrap();
        let (tag, text) = match serde_json::from_str(&raw) {
            Ok(v) => match local.validate_booted(&v, "U") {
                Ok(()) => (0, String::new()),
                Err(e) => (1, e.to_string()),
            },
            Err(e) => (2, e.to_string()),
        };
        check(&raw, actual, &out, tag, &text);
        let event = match i % 8 {
            7 => json!({"eventMessage":"Exact refused"}).to_string(),
            0 => json!({"eventMessage":format!("Exact refused {value}")}).to_string(),
            1 => json!({"eventMessage":format!("{value}alertItem")}).to_string(),
            2 => raw.clone(),
            _ => {
                json!({"subsystem":"org.exact.launch","processID":x,"eventMessage":raw}).to_string()
            }
        };
        send.send(event.clone()).unwrap();
        let answer = events.next(Instant::now(), "event");
        let mut code =
            k::at_events_next(event.as_bytes(), b"event", true, &mut pid, &mut out).unwrap();
        if code >> 32 == 3 {
            code = k::at_events_next(b"", b"event", false, &mut pid, &mut out).unwrap()
        }
        match answer {
            Ok(Seen::App(v, p)) => {
                assert_eq!(code >> 32, 0, "{event:?}");
                assert_eq!(pid[0], p);
                assert_eq!(
                    serde_json::from_slice::<Value>(&out[..code as u32 as usize]).unwrap(),
                    v,
                    "{event:?}"
                );
            }
            Ok(Seen::Refusal(s)) => check(&event, code, &out, 1, &s),
            Ok(Seen::SystemAlert(s)) => check(&event, code, &out, 2, &s),
            Err(e) => check(&event, code, &out, 4, &e.to_string()),
        }
        if byte >= 128 {
            let invalid = [b'"', byte, b'"'];
            assert!(std::str::from_utf8(&invalid).is_err());
            assert_ne!(
                k::at_parse_available_simulators(&invalid, &[], &mut out).unwrap() >> 32,
                0
            );
            assert_ne!(
                k::at_simulator_pin_validate(&invalid, b"R", b"D", &mut out).unwrap() >> 32,
                0
            );
            counts[3] += 1;
        }
        counts[4] += 1;
    }
    println!(
        "{}",
        json!({"rank_calls":RANK_CALLS.load(Ordering::Relaxed),"nested_leases":nested_leases(),"per_entry":counts[4],"invalid_utf8":counts[3],"pin_tags":&counts[..3],"seed":"f14dd38a","entries":["parse_launch_pid","start","parse_ios_version","is_booted","is_iphone","os_label","log_predicate","validate","parse_available_simulators","validate_booted","next","native_value","sort_candidates","select_simulator","available_rows","read_pool_udids","installed_set","read_remembered","simctl_output","lease_json","lease_read","lease_list","shown_presses","qualify_with"]})
    );
}

fn nested_leases() -> usize {
    use std::fmt::Write;
    let mut seed = 5512u64;
    let mut out = [0; 65536];
    let mut checked = 0;
    for n in 0..100000 {
        let mut raw = String::from("{");
        for k in 0..=n % 10 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            if k > 0 {
                raw.push(',');
            }
            let key = seed % 5;
            write!(
                raw,
                r#""k{key}":[true,{{"y":null,"q":{},"x":"\u263a\n"}},{}]"#,
                f64::from_bits(seed),
                seed
            )
            .unwrap();
        }
        raw.push('}');
        let mut result = k::at_lease_json(raw.as_bytes(), &mut out).unwrap();
        let expected = match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(v) => v.to_string(),
            Err(e) => {
                assert_eq!(result >> 32, 1);
                result = result as u32 as u64;
                e.to_string()
            }
        };
        assert_eq!(
            result,
            expected.len() as u64,
            "{raw:?} expected {expected:?}"
        );
        assert_eq!(
            std::str::from_utf8(&out[..result as usize]).unwrap(),
            expected,
            "{raw:?}"
        );
        checked += 1;
    }
    checked
}
