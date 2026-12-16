include!("lease_cases.inc");
use exact_apple_tool::interactive::*;
use serde_json::json;

fn main() {
    pins(); labels(); discovery(); private::run(); memory(); leases(); snapshot::run(); suite::run(); url::run(); observations::run(); floats::run(); core_fixture::run(); geometry_fixture::run();
    // These two inputs come from interactive_persists_remembered_and_parses_launch_pid.
    for text in [
        "org.exact.skeleton.demo.development.dev-interactive: 9876\n", "no pid",
        ":18446744073709551617",":-0",":+",": +4294967295\r",":٣",":00000000000000000000000000000004",
        ":\u{3000}1\u{3000}",":\u{feff}2",":\u{a0}3",":\u{1680}4",":\u{180e}5",":\u{200b}6",":\u{2028}7",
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
    for text in ["[", "{\"x\":1", "\"", "{\"x\"}", "[1 2]", "{\"x\":0 true}", "nux", "\"\\x\"",
                 "01", "1e400", "\"\\u00XZ\"", "\"\x01\"", "{0:1}", "\"\\uDC00\"", "[]0", "\"\\uD800x\""] {
        check(p,text);
    }
    for depth in [126,127,128,129] {
        check(p,&format!("{}0{}","[".repeat(depth),"]".repeat(depth)));
    }
    for x in [p.runtime,p.device_type] {
        println!("{}",json!(["constant",x==p.runtime,x]));
    }
}

fn labels() {
    for pid in [None,Some(0),Some(9876),Some(u32::MAX)] {
        println!("{}",json!(["log",pid,log_predicate(pid)]));
    }
    for suffix in ["","16","17-2-0","17-2-1","17-2-2","+17-+2","17-2-+","0017-02-0003",
        "17-2-4294967296-1","4294967295-4294967295-4294967295","-","17-","١-٢"," 17-2","17-1\0","+-1","0-0","15-5","17-9","17-10","26-5","1-2-3","1-2-0-7","01-+02-0003",
        "2-4-z","-1-2","2--4","4294967295-2-3","4294967296-3","2-4294967296","1-2-4294967296",
        "2-3SimRuntime.iOS-4-5","☃-7","1-2-3-4"] {
        let mut sim = HumanSimulator {udid:String::new(),name:"iPad".into(),runtime:format!("SimRuntime.iOS-{suffix}"),state:"Booted".into(),device_type:"type.iPhone-12".into()};
        if suffix.is_empty() { for name in ["iPad","iPhon","iPhone","iPhone X","Other"] {
            sim.name = name.into();
            println!("{}",json!(["model",sim.name,sim.device_type,sim.state,sim.is_iphone(),sim.is_booted()]));
            sim.device_type.clear();
            sim.state="booted".into();
        }}
        println!("{}",json!(["version",sim.runtime,parse_ios_version(&sim.runtime),sim.os_label()]));
    }
}

include!("sample.inc");
use std::collections::BTreeSet;

fn select(sims: &[HumanSimulator], q: Option<&str>, ids: &[&str], remembered: Option<&str>) {
    let set: BTreeSet<_> = ids.iter().map(|s| s.to_string()).collect();
    let index = |d: &HumanSimulator| sims.iter().position(|s| s==d).unwrap();
    let (tag, indices, message) = match select_simulator(sims,q,&set,remembered) {
        Selection::Chosen {device, matched_by_substring} => (if matched_by_substring {256} else {0}, vec![index(&device)], String::new()),
        Selection::Ambiguous(list) => (1, list.iter().map(index).collect(), String::new()),
        Selection::NotFound(s) => (2,vec![],s),
    };
    println!("{}",json!(["select",serde_json::to_string(sims).unwrap(),q,set,remembered,tag,indices,message]));
}

fn discovery() {
    let pool=BTreeSet::from(["OWNED-RENAMED".to_string()]);
    let sample=sample_inventory();
    for raw in [&sample[..],
        r#"{"devices":{"SimRuntime.iOS-17-2-1":[{"name":"exact3","udid":"x"},{"name":"exact3-","udid":"y"},{"name":"exact3-a","udid":"z"}]}}"#,
        r#"{"devices":{"a.SimRuntime.iOS-16-0":[{"name":"x","udid":"u"}],"z.SimRuntime.iOS-16-0":[{"name":"x","udid":"u"}]}}"#,
        r#"{"devices":{"z.SimRuntime.iOS-16-0":[{"name":"x","udid":"u"}],"a.SimRuntime.iOS-16-0":[{"name":"x","udid":"u"}]}}"#,
        r#"{"devices":{"SimRuntime.iOS-16-0":[{"name":"x","udid":"u","deviceTypeIdentifier":123,"state":false}]}}"#, "{}", "x", r#"{"devices":null}"#,
        r#"{"devices":{"SimRuntime.iOS-16-0":[{"name":"iPad","udid":"u1"},{"name":"x","udid":"2","isAvailable":false},{"udid":"3"},{"name":"4"},null]}}"#,
        r#"{"devices":{"SimRuntime.iOS-16-0":[{"name":"x\n☃","udid":"u\u0031","state":false,"deviceTypeIdentifier":4}],"SimRuntime.iOS-16-1":null}}"#] {
        let (tag, answer) = match parse_available_simulators(raw,&pool) {
            Ok(s) => (0,serde_json::to_string(&s).unwrap()), Err(e) => (2,e.to_string())
        };
        println!("{}",json!(["inventory",raw,pool,tag,answer]));
    }
    let sims=parse_available_simulators(&sample,&pool).unwrap();
    for q in [None,Some("  "),Some("U-17-9"),Some("air"),Some("16 pro"),Some("17"),Some("iPhone 16 Pro"),
              Some("u-a"),Some("  nowhere\u{a0}"),Some("iphone"),Some("17-9"),Some("U-")] {
        select(&sims,q,&[],None);
    }
    select(&[],Some("no"),&[],None);
    let mut pair=vec![sims[0].clone(),sims[1].clone()];
    pair[0].udid="A".into();
    pair[1].udid="B".into();
    pair[1].state="Booted".into();
    select(&pair,None,&[],None);
    select(&pair,None,&[],Some("B"));
    select(&pair,None,&["A"],Some("B"));
    select(&pair,None,&["A","B"],None);
    for last in [None,Some("A"),Some("B")] {
        let order: Vec<_>=sort_candidates(&pair,last).iter().map(|s|pair.iter().position(|d| d==s).unwrap()).collect();
        println!("{}",json!(["sort",serde_json::to_string(&pair).unwrap(),last,order]));
    }
    let mut duplicate=pair.clone();
    for sim in &mut duplicate {sim.udid="same".into();sim.state="Shutdown".into();sim.device_type="iPhone".into();}
    duplicate[0].name="Zulu".into();
    duplicate[1].name="Alpha".into();
    select(&duplicate,Some("this name is longer than the entire prefix that holds the first title in the decoded token store"),&[],None);
    select(&duplicate,None,&[],Some("same"));
    select(&duplicate,Some("same"),&[],None);
    for sim in &mut duplicate {sim.state="Booted".into();}
    select(&duplicate,None,&[],Some("same"));
    let mut seed=4141u32;
    for i in 0..24 {
        let mut items=vec![];
        for id in ["A","B","C","D"] {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut d=sims[((seed>>16) as usize)%sims.len()].clone();
            d.udid=id.to_string();
            if seed&16!=0 { d.name="Tab".into(); d.device_type.clear(); }
            d.state=if i<10 || seed&32!=0 {"Shutdown"} else {"Booted"}.into();
            items.push(d);
        }
        select(&items,if i%5==1 {Some("Tab")} else {None}, if i%3==1 {&["A","B"]} else {&[]}, if i%2==1 {Some("C")} else {None});
    }
}

mod private { include!("device_private.inc"); }

fn memory() {
    let tmp = tempfile::tempdir().unwrap();
    for text in ["UDID-42","", " \n\t", "\u{85}hello  ", "new\nline"] {
        write_remembered(tmp.path(),text).unwrap();
        let bytes=std::fs::read_to_string(tmp.path().join(".exact/simulator")).unwrap();
        println!("{}",json!(["memory",text,bytes,read_remembered(tmp.path())]));
    }
}

mod snapshot {
    include!("reader.inc");
    pub fn run() {
        reader::accepting_a_wrong_base_is_refused_by_the_same_apple_reader_comparison();
    }
}

mod suite {
    use exact_apple_tool::{root, launch::{distribution,BOUNDARY}, Result};
    use serde_json::{json,Value};
    use std::fs;
    type Check=std::result::Result<(),String>;
    include!("suite.inc");
    fn label_matches_scene(tree:&Value)->Check {
        let value=original_label(tree);
        let source=fs::read_to_string(root().join("apps/hello/app.contract")).unwrap();
        println!("{}",json!(["range",tree.to_string(),source,value.is_ok()]));
        value
    }
    pub fn run() {
        missing_or_shifted_development_ranges_are_refused();
        proxy_samples_are_interleaved_and_differences_are_paired();
    }
}

mod url {
    use serde_json::{json,Value};
    type Result<T>=std::result::Result<T,String>;
    fn check(ok:bool,detail:&str)->Result<()> {
        if ok { Ok(()) } else { Err(detail.to_string()) }
    }
    include!("url.inc");
}
mod observations { include!("observations.inc"); }
mod floats { include!("float.inc"); }
mod core_fixture { use serde_json::{Value,json}; type Check=Result<(),String>; include!("core.inc"); }
mod geometry_fixture { use serde_json::{Value,json}; type Check=Result<(),String>; include!("geometry.inc"); }
