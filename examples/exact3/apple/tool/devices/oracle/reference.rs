use exact_apple_tool::interactive::*;
use serde_json::json;

fn main() {
    pins(); labels();
    // These two inputs come from interactive_persists_remembered_and_parses_launch_pid.
    for text in [
        "org.exact.skeleton.demo.development.dev-interactive: 9876\n", "no pid",
        "", "1", "a:", ":0", ":1", ":4294967295", ":4294967296", ":-1",
        ":+123\r\n", ":7\n:0", ":8\n:\n", "a:9:b", "a:b:10", ":12\n:13",
        ":\u{2003}00123\u{85}", ":\t", ":1 2", ":11\n:9999999999999999999999",
    ] {
        println!("{}", json!(["pid",text,parse_launch_pid(text)]));
    }
    let mut seed = 1177u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let text = format!("noise:1\nx:y: +{seed}\r\nno number");
        println!("{}", json!(["pid",text,parse_launch_pid(&text)]));
    }
}

fn pins() {
    use exact_apple_tool::{Failure, simulator::{pin, SimulatorPin}};
    let p = pin();
    let raw = include_str!("../tests/fixtures/simctl-inventory.json");
    let value: serde_json::Value = serde_json::from_str(raw).unwrap();
    let check = |pin: SimulatorPin<'_>, text: &str| {
        let (tag, answer) = match pin.validate(text) {
            Ok(v) => (0, v),
            Err(Failure::Environment(e)) => (1, e),
            Err(e) => (2, e.to_string()),
        };
        println!("{}",json!(["pin",text,pin.runtime,pin.device_type,tag,answer]));
    };
    check(p, raw);
    check(SimulatorPin { runtime: value["runtimes"][0]["identifier"].as_str().unwrap(), ..p }, raw);
    for key in ["missing","unavailable","device","supported","version","buildversion"] {
        let mut v = value.clone();
        let idx = v["runtimes"].as_array().unwrap().iter().position(|r| r["identifier"]==p.runtime).unwrap();
        match key {
            "missing" => { v["runtimes"].as_array_mut().unwrap().remove(idx); }
            "unavailable" => v["runtimes"][idx]["isAvailable"] = false.into(),
            "device" => v["devicetypes"].as_array_mut().unwrap().retain(|r| r["identifier"]!=p.device_type),
            "supported" => v["runtimes"][idx]["supportedDeviceTypes"].as_array_mut().unwrap().retain(|r| r["identifier"]!=p.device_type),
            _ => v["runtimes"][idx][key] = json!(null),
        }
        check(p, &v.to_string());
    }
    for text in ["{}", "null", "{", "[1,]", "", "{\n@}", r#"{"runtimes":[],"runtimes":null}"#] {
        check(p, text);
    }
    for x in [p.runtime,p.device_type] {
        println!("{}",json!(["constant",x==p.runtime,x]));
    }
}

fn labels() {
    for pid in [None,Some(0),Some(9876),Some(u32::MAX)] {
        println!("{}",json!(["log",pid,log_predicate(pid)]));
    }
    for suffix in ["","16","0-0","15-5","17-9","17-10","26-5","1-2-3","1-2-0-7","01-+02-0003",
        "2-4-z","-1-2","2--4","4294967295-2-3","4294967296-3","2-4294967296","1-2-4294967296",
        "2-3SimRuntime.iOS-4-5","☃-7","1-2-3-4"] {
        let mut sim = HumanSimulator {udid:String::new(),name:"iPad".into(),runtime:format!("SimRuntime.iOS-{suffix}"),state:"Booted".into(),device_type:"type.iPhone-12".into()};
        if suffix.is_empty() { for name in ["iPad","iPhone X","Other"] {
            sim.name = name.into();
            println!("{}",json!(["model",sim.name,sim.device_type,sim.state,sim.is_iphone(),sim.is_booted()]));
            sim.device_type.clear();
            sim.state="booted".into();
        }}
        println!("{}",json!(["version",sim.runtime,parse_ios_version(&sim.runtime),sim.os_label()]));
    }
}
