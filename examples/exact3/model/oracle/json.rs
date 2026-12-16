use exact_model::*;
use serde_json::to_string as text;
use std::fmt::Write;
fn main() {
    audit();
    let mut cases = String::new();
    macro_rules! emit {
        ($mode:expr,$data:expr,$answer:expr) => {
            writeln!(cases, "{} 0 0 {:?} {:?}", $mode, $data, $answer).unwrap()
        };
    }
    let mut keys = Vec::new();
    let base = InstanceKey::new(1, 10, vec!["row-a".into()], 1);
    for path in [
        vec!["row-a"],
        vec!["row-b"],
        vec!["a", "bc"],
        vec!["ab", "c"],
        vec![],
        vec!["", "é", "🚂", "\0\t\n\u{1f}\\\""],
    ] {
        keys.push(InstanceKey::new(
            1,
            10,
            path.into_iter().map(String::from).collect(),
            1,
        ));
    }
    keys.push(InstanceKey::new(1, 10, vec!["row-a".into()], 2));
    keys.push(InstanceKey::new(2, 99, vec!["durable-child".into()], 1));
    keys.push(InstanceKey::new(
        u64::MAX,
        u32::MAX,
        vec!["".into()],
        u64::MAX,
    ));
    for (site, segment) in [
        (21, Some("item-1")),
        (21, Some("item-2")),
        (22, None),
        (23, None),
    ] {
        let child = base.child(2, site, segment.map(String::from), 1);
        let suffix = InstanceKey::new(2, site, segment.into_iter().map(String::from).collect(), 1);
        emit!(
            15,
            format!("{} {}", text(&base).unwrap(), text(&suffix).unwrap()),
            text(&child).unwrap()
        );
        keys.push(child);
    }
    let mut rng = 0x1234_u64;
    for n in 0..32 {
        rng ^= rng >> 12;
        rng ^= rng << 25;
        rng ^= rng >> 27;
        keys.push(InstanceKey::new(
            rng,
            rng as u32,
            vec![format!("{n}é"), format!("{rng}")],
            !rng,
        ));
    }
    for k in keys {
        let raw = text(&k).unwrap();
        emit!(12, &raw, k.owner_key().to_string());
        emit!(13, &raw, k.create_command().to_text());
        emit!(16, &raw, &raw);
        for (a, b) in [
            (vec![], vec![]),
            (vec!["string"], vec!["number"]),
            (vec!["string", "number"], vec!["string", "number"]),
        ] {
            let data = format!(
                "{} {} {} {}",
                text(&base).unwrap(),
                raw,
                text(&a).unwrap(),
                text(&b).unwrap()
            );
            emit!(
                14,
                data,
                if base.reload_compatible_with_slots(&k, &a, &b) {
                    "1"
                } else {
                    "0"
                }
            );
        }
    }
    for kind in [
        Kind::OneShot,
        Kind::Subscription,
        Kind::Durable(Recovery::Idempotent),
        Kind::Durable(Recovery::Unknown),
    ] {
        let c = CapabilityInfo {
            ticket: u64::MAX,
            session: 100,
            generation: 2,
            owner: 1,
            kind,
        };
        emit!(17, text(&c).unwrap(), text(&c).unwrap());
        emit!(19, text(&kind).unwrap(), text(&kind).unwrap());
    }
    for r in [Recovery::Idempotent, Recovery::Unknown] {
        emit!(20, text(&r).unwrap(), text(&r).unwrap());
    }
    for v in Verdict::ALL {
        emit!(21, text(&v).unwrap(), text(&v).unwrap());
    }
    let src = Source {
        file: 1,
        start: 2,
        end: u32::MAX,
    };
    emit!(18, text(&src).unwrap(), text(&src).unwrap());
    let raw = r#"{"mount_incarnation":1, "use_or_slot_site":10, "parent_instance":1,"keyed_row_path":["\uD83D\uDE82"]}"#;
    emit!(
        16,
        raw,
        text(&serde_json::from_str::<InstanceKey>(raw).unwrap()).unwrap()
    );
    // Round 2. Keep the five published examples and exercise another
    // fifteen placements of isolated UTF-16 units in skipped values.
    let mut ignored = vec![
        (18, r#"{"file":1,"start":2,"end":3,"x":"\uD800"}"#.to_owned()),
        (18, r#"{"file":1,"start":2,"end":3,"x":{"\uDC00":1}}"#.to_owned()),
        (18, r#"{"file":1,"x":"\uD83DA","start":2,"end":3}"#.to_owned()),
        (16, r#"{"parent_instance":1,"use_or_slot_site":2,"keyed_row_path":["a"],"mount_incarnation":3,"x":"\uD800"}"#.to_owned()),
        (12, r#"{"x":{"y":[1,2,{"z":"\uDFFF"}]},"parent_instance":1,"use_or_slot_site":2,"keyed_row_path":["a"],"mount_incarnation":3}"#.to_owned())
    ];
    for value in [
        r#""\ud800X""#,
        r#""\uDFFF""#,
        r#""\uD800\uD800""#,
        r#"["\uDBFF\u1234"]"#,
        r#"{"\uDD00":{"\uD800":0}}"#,
    ] {
        for input in [
            format!(r#"{{"x":{value},"file":1,"start":2,"end":3}}"#),
            format!(r#"{{"file":1,"x":{value},"start":2,"end":3}}"#),
            format!(r#"{{"file":1,"start":2,"end":3,"x":{value}}}"#),
        ] {
            ignored.push((18, input));
        }
    }
    assert_eq!(ignored.len(), 20);
    for (mode, input) in ignored {
        let answer = match mode {
            12 => serde_json::from_str::<InstanceKey>(&input)
                .unwrap()
                .owner_key()
                .to_string(),
            16 => text(&serde_json::from_str::<InstanceKey>(&input).unwrap()).unwrap(),
            _ => text(&serde_json::from_str::<Source>(&input).unwrap()).unwrap(),
        };
        emit!(mode, input, answer);
    }
    // Deserialization shapes and refusal cases. Only status 48 is the
    // K contract for invalid JSON, independent of serde's diagnostic text.
    for (mode, input) in [
        (18, "[1;2,3]"),
        (16, r#"[1,2,["\uD800\xDC00"],3]"#),
        (16, r#"[1,2,["\u0080","\u07FF"],3]"#),
        (18, r#"{"file":1,"start":2,"end":3,"x":"\"\\\/\b\f\n\r\t"}"#),
        (18, r#"{"x":"abc\"#),
        (18, r#"{"x":"abc"#),
        (18, r#"{"file":1,"start":2,"end":3,"x":1E5}"#),
        (18, "[ 1 ,\t2 ,\r\n3 ]"),
        (18, r#"{"file":1,"start":2,"end":3,"x":"\u123"}"#),
        (18, r#"{"file":1,"start":2,"end":3,"x":"\uXX00"}"#),
        (18, r#"{"file":1,"start":2,"end":3,"x":"\x00"}"#),
        (18, r#"{"file":1,"start":2,"end":3,"x":{"\u000Z":1}}"#),
        (18, r#"{"file":1,"start":2,"end":3,"\uD800":1}"#),
        (18, "{\"file\":1,\"start\":2,\"end\":3,\"x\":\"\t\"}"),
        (
            16,
            r#"{"parent_instance":1,"use_or_slot_site":2,"keyed_row_path":["a"],"mount_incarnation":3,"extra":true}"#,
        ),
        (
            16,
            r#"{"extra":[1,{"a":null}],"parent_instance":1,"use_or_slot_site":2,"keyed_row_path":["a"],"mount_incarnation":3}"#,
        ),
        (16, r#"[1,2,["a"],3]"#),
        (12, r#"[1,2,["a"],3]"#),
        (
            17,
            r#"{"ticket":1,"session":2,"generation":3,"owner":4,"kind":"OneShot","class":"Ui"}"#,
        ),
        (17, r#"[1,2,3,4,"OneShot"]"#),
        (
            17,
            r#"{"ticket":1,"session":2,"generation":3,"owner":4,"kind":{"OneShot":null}}"#,
        ),
        (18, r#"[1,2,3]"#),
        (19, r#"{"OneShot":null}"#),
        (19, r#"{"Durable":{"Idempotent":null}}"#),
        (20, r#"{"Unknown":null}"#),
        (21, r#"{"Accepted":null}"#),
        (
            16,
            r#"{"parent_instance":01,"use_or_slot_site":2,"keyed_row_path":["a"],"mount_incarnation":3}"#,
        ),
        (
            16,
            r#"{"parent_instance":1,"use_or_slot_site":2,"keyed_row_path":["\x41"],"mount_incarnation":3}"#,
        ),
        (18, r#"{"file":1,"start":2,"file":3}"#),
        (18, r#"{"file":1,"file":1,"start":2,"end":3}"#),
        (
            18,
            r#"{"file":1,"start":2,"end":3,"more":{"s":[false,-2.4e-8,{},[],true,null,"\""]}}"#,
        ),
        (18, r#"{"file":1,"start":2,"end":3,"more":[1,]}"#),
        (18, r#"{"file":1,"start":2,"end":3,"more":01}"#),
        (18, r#"{"file":1,"start":2,"end":3,"more":{"invalid"}}"#),
        (18, r#"{"file":1,"start":2,"end":3,"more":tru}"#),
        (18, r#"{"file":1,"start":2,"end":3,"more":0.}"#),
        (18, r#"{"file":1,"start":2,"end":3,"more":1e-}"#),
        (18, r#"{"file":1,"start":2,"end":3,}"#),
        (18, r#"{"start":2,"end":3}"#),
        (18, "[1,2]"),
        (18, "[1,2,3,4]"),
        (18, "[1,2,3,]"),
        (18, "[1,2,3] []"),
        (18, "[1.0,2,3]"),
        (18, "[1e2,2,3]"),
        (18, "[-0,2,3]"),
        (18, "[+1,2,3]"),
        (18, "[4294967296,2,3]"),
        (16, "[18446744073709551616,2,[],3]"),
        (16, r#"[1,2,["\uD800"],3]"#),
        (16, r#"[1,2,["\uDC00"],3]"#),
        (16, r#"[1,2,["\uD800\u2010"],3]"#),
        (16, r#"[1,2,["\u00g0"],3]"#),
        (16, r#"[1,2,["a",],3]"#),
        (16, "[1,2,[\"\n\"],3]"),
        (19, r#"{"OneShot":false}"#),
        (19, r#"{"OneShot":null,"Subscription":null}"#),
        (19, r#"{"Durable":null}"#),
        (19, r#""Durable""#),
        (19, r#""One\u0053hot""#),
        (20, r#"{"Unknown":1}"#),
        (20, r#""unknown""#),
        (21, r#"{"Accepted":{}}"#),
        (21, "null"),
        (21, ""),
        (21, "\"Accepted\" garbage"),
        (21, "\"Accepted\"\u{000c}"),
    ] {
        macro_rules! canonical {
            ($ty:ty) => {
                serde_json::from_str::<$ty>(input).map(|v| text(&v).unwrap())
            };
        }
        let answer = match mode {
            12 => serde_json::from_str::<InstanceKey>(input).map(|v| v.owner_key().to_string()),
            16 => canonical!(InstanceKey),
            17 => canonical!(CapabilityInfo),
            18 => canonical!(Source),
            19 => canonical!(Kind),
            20 => canonical!(Recovery),
            _ => canonical!(Verdict),
        };
        let status = if answer.is_ok() { 0 } else { 48 };
        let wanted = answer.unwrap_or_else(|_| "Invalid protocol value.".to_owned());
        writeln!(cases, "{mode} 0 {status} {input:?} {wanted:?}").unwrap();
    }
    std::fs::write(std::env::var("S").unwrap() + "/json.cases", cases).unwrap();
}

// Round 3. Keep these Rust answers separate so earlier fixed corpora
// remain reproducible at their recorded pins.
fn audit() {
    let mut cases = String::new();
    let mut record = |mode, input: &str, failure, result: Result<String, String>| {
        let status = if result.is_ok() { 0 } else { failure };
        let answer = result.unwrap_or_else(|e| e);
        writeln!(cases, "{mode} 0 {status} {input:?} {answer:?}").unwrap();
    };
    for segment in [
        r"\uD7FF", r"\uD800", r"\uDBFF", r"\uDC00", r"\uDFFE", r"\uDFFF", r"\uE000",
        r"\uD800\uDBFF", r"\uD800\uDC00", r"\uD800\uDFFF", r"\uD800\uE000",
        r"\uDBFF\uDFFF", r"\udfff", r"\uD800",
    ] {
        let input = format!(r#"{{"parent_instance":1,"use_or_slot_site":2,"keyed_row_path":["{segment}"],"mount_incarnation":3}}"#);
        record(16, &input, 48, serde_json::from_str::<InstanceKey>(&input)
            .map(|v| text(&v).unwrap()).map_err(|_| "Invalid protocol value.".to_owned()));
    }
    for space in ['\u{2009}', '\u{200a}', '\u{200b}'] {
        let input = format!("call Agent{space}3 1");
        record(5, &input, 5, Command::from_text(&input).map(|v| v.to_text()));
    }
    let f = fixtures::Fixture::Durable;
    let mut model = f.model();
    for c in f.setup() { model.step(c); }
    let image = model.into_durable().to_text();
    let raw = String::from_utf8((0..image.len()).step_by(2)
        .map(|i| u8::from_str_radix(&image[i..i+2],16).unwrap()).collect()).unwrap();
    let (header, rows) = raw.split_once('\n').unwrap();
    let (prefix, next) = header.rsplit_once(' ').unwrap();
    assert_eq!(next, "2");
    for value in [1,2,3] {
        let input = format!("{prefix} {value}\n{rows}").bytes()
            .map(|b|format!("{b:02x}")).collect::<String>();
        record(4, &input, 39, DurableState::from_text(&input).map(|v|v.to_text()));
    }
    let fields: Vec<_> = raw.split('\n').collect();
    let encode = |s: &str| s.bytes().map(|b|format!("{b:02x}")).collect::<String>();
    let mut checkpoint = |field: usize, value: &str, failure| {
        let mut edited = fields.clone();
        edited[field] = value;
        let input = encode(&edited.join("\n"));
        record(4, &input, failure, DurableState::from_text(&input).map(|v|v.to_text()));
    };
    for header in ["", "wrong 2 100 2 2", "exact-durable", "exact-durable 2 100 2 2 extra"] {
        checkpoint(0, header, 32);
    }
    checkpoint(0, "exact-durable 2 100 1 2", 42);
    checkpoint(2, &encode("1 100 0 1 pending 0 1"), 35);
    for tickets in ["1 2", "2 1 2", "0 "] {
        checkpoint(3, &encode(&format!("exact-requests 2\n1 4 1 0 1 {tickets} 0 pending\n")), 40);
    }
    for (op,kind) in [(1,"recover"), (1,"one"), (2,"recover")] {
        checkpoint(4, &encode(&format!("{op} 0 1 0 {kind} 0 independent 0 1 0 1")), 43);
    }
    let valid = "1 0 1 0 recover 0 independent 0 1 0 1";
    checkpoint(4, &encode(&format!("{valid}\n{valid}")), 43);
    for image in [fields[..4].join("\n"), format!("{raw}\n")] {
        let input = encode(&image);
        record(4, &input, 31, DurableState::from_text(&input).map(|v|v.to_text()));
    }
    std::fs::write(std::env::var("S").unwrap() + "/audit.cases", cases).unwrap();
}
