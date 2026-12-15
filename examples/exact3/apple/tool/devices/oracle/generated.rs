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
mod k {
    include!(env!("DEVICE_ABI"));
    #[link(name = "devices", kind = "static")]
    unsafe extern "C" {}
}

use k as device_ffi;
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
            match i % 5 {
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
            name: format!("{}{}", if x & 1 == 0 { "iPhone" } else { "" }, ch),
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
        assert_eq!(native_value(raw.as_bytes()),serde_json::from_str::<Value>(&raw).map_err(|e|e.to_string()),"{raw:?}");
        let actual = k::at_simulator_pin_validate(raw.as_bytes(), b"R", b"D", &mut out).unwrap();
        let (tag, text) = match pin.validate(&raw) {
            Ok(s) => (0, s),
            Err(Failure::Environment(s)) => (1, s),
            Err(e) => (2, e.to_string()),
        };
        counts[tag as usize] += 1;
        check(&raw, actual, &out, tag, &text);
        let actual = k::at_parse_available_simulators(raw.as_bytes(), &[], &mut out).unwrap();
        let (tag, text) = match parse_available_simulators(&raw, &pool) {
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
        let event = match i % 7 {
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
        json!({"per_entry":counts[4],"invalid_utf8":counts[3],"pin_tags":&counts[..3],"seed":"f14dd38a","entries":["parse_launch_pid","start","parse_ios_version","is_booted","is_iphone","os_label","log_predicate","validate","parse_available_simulators","validate_booted","next","native_value"]})
    );
}
