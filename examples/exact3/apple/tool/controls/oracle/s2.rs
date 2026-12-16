// Appended to the stock test in scratch. Only Command is rebound.
// The process double records the arguments before returning scripted OS results.
use serde_json::{json, Value};
use std::{cell::RefCell, collections::BTreeMap, os::unix::process::ExitStatusExt};

#[derive(Default)]
struct Host {
    steps: Vec<Value>,
    sources: BTreeMap<String, String>,
    inventory: String,
    fault: usize,
    code: i32,
    override_text: String,
    raw: Option<Vec<u8>>,
}
thread_local! { static HOST: RefCell<Host> = RefCell::default(); }

struct Script(Vec<String>);
impl Script {
    fn new(name: &str) -> Self {
        assert_eq!(name, "xcrun");
        Self(Vec::new())
    }
    fn args(&mut self, values: impl IntoIterator<Item = impl AsRef<str>>) -> &mut Self {
        self.0
            .extend(values.into_iter().map(|s| s.as_ref().to_owned()));
        self
    }
    fn output(&self) -> std::io::Result<std::process::Output> {
        HOST.with_borrow_mut(|h| {
            let mut args = self.0.clone();
            let mut code = 0;
            let mut out = String::new();
            let mut err = String::new();
            match (args[0].as_str(), args[1].as_str()) {
                ("--sdk", _) => out = "\u{2003}/Test SDK \n".into(),
                ("swiftc", _) => {
                    let dir = Path::new(args.last().unwrap()).parent().unwrap().to_owned();
                    for arg in &mut args {
                        if arg.ends_with(".swift") {
                            let name = Path::new(arg)
                                .file_name()
                                .unwrap()
                                .to_str()
                                .unwrap()
                                .to_owned();
                            let source = fs::read_to_string(&arg).unwrap();
                            if let Some(previous) = h.sources.insert(name, source.clone()) {
                                assert_eq!(source, previous);
                            }
                        }
                        *arg = arg.replace(dir.to_str().unwrap(), "/tmp dir");
                    }
                }
                ("simctl", "list") => out.clone_from(&h.inventory),
                ("simctl", "boot" | "bootstatus" | "shutdown") => {}
                ("simctl", "spawn") => {
                    let file = Path::new(&args[3])
                        .file_name()
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .to_owned();
                    args[3] = format!("/tmp dir/{file}");
                    match file.as_str() {
                        "s2_textarea_bin" | "s2_textarea_core" => {
                            out = "ok S2_TEXTAREA_SIM_PASSED!\n".into()
                        }
                        "s2_textarea_unobserved" => {
                            err = "single-line field must deliver only the subscribed focus event"
                                .into()
                        }
                        "s2_textarea_seed_ime" => {
                            err = "IME markedTextRange != nil MUST block engine overwrite".into()
                        }
                        "s2_textarea_seed_ro" => {
                            err = "readonly textarea must set UITextView.isEditable = false".into()
                        }
                        _ => panic!(),
                    }
                    if !err.is_empty() {
                        code = 1;
                    }
                }
                _ => panic!(),
            }
            if h.raw.is_none() {
                if h.steps.len() + 1 == h.fault {
                    code = h.code;
                    if h.override_text != "keep" {
                        out.clear();
                        err.clone_from(&h.override_text);
                    }
                }
                h.steps.push(json!([args, code, out, err]));
            }
            if code == 2 {
                return Err(std::io::Error::other("scripted launch failure"));
            }
            Ok(std::process::Output {
                status: std::process::ExitStatus::from_raw(code << 8),
                stdout: if self.0[1] == "list" {
                    h.raw.clone().unwrap_or_else(|| out.into_bytes())
                } else {
                    out.into_bytes()
                },
                stderr: err.into_bytes(),
            })
        })
    }
}

#[test]
fn capture_controls() {
    let fallback = r#"{"devices":{"iOS":[{"name":"iPhone","udid":"A","isAvailable":true}]}}"#;
    let borrowed = r#"{"devices":{"iOS":[{"state":"Booted","udid":"B","isAvailable":true}]}}"#;
    let mut cases = vec![
        (fallback, 0, 0, ""),
        (borrowed, 0, 0, ""),
        ("{}", 0, 0, ""),
        ("{", 0, 0, ""),
        ("null", 0, 0, ""),
        (r#"{"devices":null}"#, 0, 0, ""),
        (
            fallback,
            12,
            1,
            "note: Unable to boot device in current state: Booted!",
        ),
        (
            r#"{"devices":{"iOS.1":[{"isAvailable":true,"state":"Booted","udid":"A"}],"iOS.9":[{"isAvailable":true,"name":"iPhone","udid":"B"}]}}"#,
            0,
            0,
            "",
        ),
        (
            r#"{"devices":{"iOS.1":[{"isAvailable":true,"name":"iPhone","udid":"x"}],"iOS.9":[{"isAvailable":true,"name":"iPhone","udid":"a"},{"isAvailable":true,"name":"iPhone","udid":"b"}]}}"#,
            0,
            0,
            "",
        ),
        (
            r#"{"devices":{"iOS":[{"isAvailable":true,"state":"Booted","udid":"old"}],"iOS":[]}}"#,
            0,
            0,
            "",
        ),
        (
            r#"{"devices":{"iOS":[{"isAvailable":true,"state":"Booted","udid":""}]}}"#,
            0,
            0,
            "",
        ),
        (
            r#"{"devices":{"watchOS":[{"isAvailable":true,"state":"Booted","udid":"w"}],"iOS.2":null,"iOS.1":[{},{"isAvailable":1},{"isAvailable":true,"udid":23},{"isAvailable":true,"state":"Booted","udid":"\u03bb"},{"isAvailable":true,"state":"Booted","udid":"b"}]}}"#,
            0,
            0,
            "",
        ),
    ];
    for i in 1..=19 {
        cases.push((fallback, i, 2, ""));
        cases.push((fallback, i, 1, "bad"));
        if (14..=18).contains(&i) {
            cases.push((fallback, i, 0, "keep"));
            cases.push((fallback, i, 1, "keep"));
            cases.push((fallback, i, 0, "bad"));
        }
    }
    let mut rows = vec![];
    let mut sources = BTreeMap::new();
    for (inventory, fault, code, text) in cases {
        HOST.set(Host {
            inventory: inventory.into(),
            fault,
            code,
            override_text: text.into(),
            ..Host::default()
        });
        let ok = std::panic::catch_unwind(
            textarea_shared_protocol_ime_readonly_and_w1_seeds_on_simulator_1245_s2,
        )
        .is_ok();
        let h = HOST.take();
        assert!(fault <= h.steps.len());
        if rows.is_empty() {
            assert!(ok && h.steps.len() == 19);
            sources = h.sources;
        }
        rows.push(json!([h.steps, ok]));
    }
    let mut inputs = BTreeMap::new();
    for name in [
        "Field",
        "FieldEvents",
        "TextArea",
        "InsetTextField",
        "GrowingTextArea",
    ] {
        inputs.insert(
            name,
            fs::read_to_string(repo_root().join(format!("apple/swift/{name}.swift"))).unwrap(),
        );
    }
    inputs.insert("Harness", TEXTAREA_HARNESS_SWIFT.to_owned());
    fs::write(
        concat!(env!("AT_WORK"), "/s2.json"),
        json!([inputs, sources, rows]).to_string(),
    )
    .unwrap();
}

#[cfg(compare)]
mod k {
    include!(concat!(env!("AT_WORK"), "/s2_abi/s2.rs"));
}

#[cfg(compare)]
#[test]
fn compare_controls() {
    let mut seed = 1245u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    let mut counts = [0usize; 3];
    let samples = std::env::var("SAMPLES").unwrap().parse::<usize>().unwrap();
    for i in 0..samples {
        let mut raw = String::from("{\"devices\":{");
        for j in 0..1 + next() % 3 {
            if j > 0 {
                raw.push(',');
            }
            let os = ["iOS", "x-iOS", "macOS", r"i\u004fS"][next() % 4];
            raw.push_str(&format!("\"{os}{}\":", next() % 12));
            if next() % 10 == 0 {
                raw.push_str("null");
                continue;
            }
            raw.push('[');
            for d in 0..next() % 4 {
                if d > 0 {
                    raw.push(',');
                }
                let avail = ["false", "true", "true", "true", "0", "null"][next() % 6];
                let name = ["iPhone", "my iPhone 17", "iPad", ""][next() % 4];
                let state = ["Booted", "Shutdown", "", "booted"][next() % 4];
                let id = match next() % 8 {
                    0 => "false".to_string(),
                    1 => "\"\"".into(),
                    2 => r#""\uD83D\uDE00""#.into(),
                    _ => format!("\"λ{j}-{d}-{i}\""),
                };
                raw.push_str(&format!(
                    r#"{{"isAvailable":{avail},"name":"{name}","state":"{state}","udid":{id}}}"#
                ));
            }
            raw.push(']');
        }
        raw.push_str("}}");
        let mut raw = raw.into_bytes();
        match i % 10 {
            0 => {
                let idx = next() % raw.len();
                raw[idx] = (i / 10) as u8;
            }
            1 => raw.truncate(next() % raw.len()),
            2 => {
                let n = next() % 135;
                raw = [vec![b'['; n], raw, vec![b']'; n]].concat();
            }
            _ => {}
        }
        HOST.set(Host {
            raw: Some(raw.clone()),
            ..Host::default()
        });
        let lease = acquire_simulator();
        let mut buffer = vec![0; raw.len()];
        let answer = k::at_controls_s2_select(&raw, &mut buffer).unwrap();
        let (kind, bytes) = lease.as_ref().map_or((0, b"".as_slice()), |s| {
            (1 + usize::from(s.booted_by_us), s.udid.as_bytes())
        });
        assert_eq!(
            answer,
            ((kind as u64) << 32) | bytes.len() as u64,
            "{i} {raw:?}"
        );
        assert_eq!(&buffer[..bytes.len()], bytes, "{i} {raw:?}");
        counts[kind] += 1;
        compare_text(i, next());
    }
    assert!(counts.iter().all(|&v| v > 0));
    fs::write(
        concat!(env!("AT_WORK"), "/s2-counts.json"),
        json!(counts).to_string(),
    )
    .unwrap();
}

#[cfg(compare)]
fn compare_text(i: usize, number: usize) {
    let mode = (number % 3) as u32;
    let (anchor, replacement, suffix) = match mode {
        1 => ("if input.markedTextRange != nil {", "if false {", "\n"),
        2 => (
            "let canEdit = enabled && editable && !readonly",
            "let canEdit = enabled && editable",
            "\n\n",
        ),
        _ => (" \t\u{2003}", "", ""),
    };
    let mut raw = match i % 5 {
        0 => vec![],
        1 => format!("{anchor}{i}\n{anchor}").into_bytes(),
        2 => format!("\r\n{anchor}\u{3000}x{i}{anchor}").into_bytes(),
        3 => anchor.as_bytes()[..number % anchor.len()].to_vec(),
        _ => [vec![(i / 5) as u8], anchor.as_bytes().to_vec()].concat(),
    };
    if i % 997 == 0 {
        raw.resize(4096, b' ');
    }
    let expected = std::str::from_utf8(&raw).ok().and_then(|s| {
        if mode == 0 {
            return Some(s.trim().to_owned());
        }
        let original = format!("{s}{suffix}");
        let changed = original.replacen(anchor, replacement, 1);
        (original != changed).then_some(changed)
    });
    let mut dst = vec![0; raw.len() + 2];
    let n = k::at_controls_s2_text(mode, &raw, &mut dst).unwrap();
    assert_eq!(
        n,
        expected.as_ref().map_or(-1, |s| s.len() as i64),
        "{i} {mode} {raw:?}"
    );
    if let Some(answer) = expected {
        assert_eq!(&dst[..n as usize], answer.as_bytes(), "{i} {mode} {raw:?}");
    }
}
