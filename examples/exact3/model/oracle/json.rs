use exact_model::*;
use serde_json::to_string as text;
use std::fmt::Write;
fn main() {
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
    std::fs::write(std::env::var("S").unwrap() + "/json.cases", cases).unwrap();
}
