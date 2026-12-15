#![allow(dead_code)]
mod authored;
#[path = "../src/authored.rs"]
mod private;
include!("private_digest.rs");
mod fixture;
mod manifest;
mod provenance;
mod ses_bindings;
mod ses_probes;

use contract_syntax::Span;
use exact_session::authored as stock;
use exact_session_host::{
    revision_of,
    selection::{Identity, Place},
};
use std::sync::atomic::{AtomicUsize, Ordering};

static SKIP: AtomicUsize = AtomicUsize::new(0);

fn next(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 19) as u32
}
fn make(seed: &mut u64) -> String {
    let mut result = String::new();
    for _ in 0..next(seed) % 32 {
        let v = next(seed);
        result.push(match v % 12 {
            0 | 1 => '\n',
            2 => '\r',
            3 => '\0',
            4 => '\t',
            5 => 'é',
            6 => '💡',
            7 => char::from_u32(v % 0x110000).unwrap_or('λ'),
            _ => char::from_u32(v % 128).unwrap(),
        });
    }
    result
}
fn main() {
    if let Some(skip) = std::env::args().nth(1) {
        SKIP.store(skip.parse().unwrap(), Ordering::SeqCst);
        ses_probes::missing_calls();
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let app = "app.contract";
    std::fs::write(
        dir.path().join(app),
        "component App\n  view\n    text \"A\"\n",
    )
    .unwrap();
    let rs = stock::Sources::read(dir.path()).unwrap();
    let ks = authored::Sources::read(dir.path()).unwrap();
    let (mut original, mut adapted) = (rs.clone(), ks.clone());
    let names = [
        app,
        "app.forma",
        "a.contract",
        "é.forma",
        "nested/x",
        "ab.contract",
        "😀.contract",
    ];
    let mut seed = 0x75b16f0de527a982;
    let mut manifests = 0;
    let corpus = manifest::cases();
    let mut iterations = 0;
    let mut stale = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        if i % 512 == 0 {
            original = rs.clone();
            adapted = ks.clone();
        }
        let a = make(&mut seed);
        let b = make(&mut seed);
        let mut s = Span::default();
        s.line = 1 + next(&mut seed) % 12;
        s.col = 1 + next(&mut seed) % 24;
        s.end_col = 1 + next(&mut seed) % 24;
        let mut doc = match i % 7 {
            0 => format!(r#"{{"name":{}}}"#, serde_json::to_string(&a).unwrap()).into_bytes(),
            1 => format!(
                r#"{{"name":true,"other":[{{"name":"x"}}],"n\u0061me":{}}}"#,
                serde_json::to_string(&b).unwrap()
            )
            .into_bytes(),
            2 => format!(r#"{{"name":"keep","name":{a}}}"#).into_bytes(),
            3 => {
                let n = i % 131;
                format!(
                    r#"{{"name":"x","child":{}0{}}}"#,
                    "[".repeat(n),
                    "]".repeat(n)
                )
                .into_bytes()
            }
            4 => format!(r#"{{"name":"{a}","v":1e{}}}"#, i % 310).into_bytes(),
            _ => corpus[i % corpus.len()].to_vec(),
        };
        if i % 7 == 5 {
            doc.insert(next(&mut seed) as usize % (doc.len() + 1), i as u8);
        }
        let mut name_bytes = vec![0; doc.len()];
        let size = ses_bindings::ses_sources_manifest(&doc, &mut name_bytes).unwrap();
        let actual = usize::try_from(size)
            .ok()
            .map(|n| std::str::from_utf8(&name_bytes[..n]).unwrap());
        assert_eq!(
            manifest::expected(&doc).as_deref(),
            actual,
            "case {i} {doc:?}"
        );
        manifests += usize::from(actual.is_some());
        let name = names[next(&mut seed) as usize % names.len()];
        let rev = original.revision().to_owned();
        original.accept(name, &a);
        adapted.accept(name, &a);
        assert_eq!(
            original.revision(),
            adapted.revision(),
            "case {i} {name:?} {a:?}"
        );
        assert_eq!(
            original.text(name),
            adapted.text(name),
            "case {i} {name:?} {a:?}"
        );
        assert_eq!(
            original.verify(&rev, name),
            adapted.verify(&rev, name),
            "case {i} {name:?} {a:?}"
        );
        assert_eq!(
            stock::Shift::range(&a, s),
            authored::Shift::range(&a, s),
            "case {i} {a:?}"
        );
        let mut raw = a.as_bytes().to_vec();
        raw.push((i % 256) as u8);
        let ok = std::str::from_utf8(&raw).is_ok();
        invalid += u32::from(!ok);
        assert_eq!(
            ses_bindings::ses_shift_range(&raw, 1, 1, 1, &mut [0; 2]).unwrap(),
            ok,
            "case {i} {raw:?}"
        );
        assert_eq!(
            ses_bindings::ses_shift_new(&raw, b.as_bytes(), &mut [0; 32], &mut [0]).unwrap(),
            ok,
            "case {i} {raw:?}"
        );
        let range = [0, a.len() as u32];
        let r = stock::Shift::new(name, &a, &b, range);
        let k = authored::Shift::new(name, &a, &b, range);
        let reverse = i % 2 == 1;
        let text = if reverse { &b } else { &a };
        let start = next(&mut seed) % (text.len() as u32 + 8);
        let place = Place {
            file: name.into(),
            start,
            end: start + next(&mut seed) % 12,
        };
        let revision = revision_of(&[], text.as_bytes());
        let mut x = Identity {
            place,
            revision,
            use_id: None,
            call: None,
            enclosing: None,
            keys: vec![],
            anchor: None,
        };
        let mut y = x.clone();
        let (left, right) = if reverse {
            (r.revert(&mut x), k.revert(&mut y))
        } else {
            (r.apply(&mut x), k.apply(&mut y))
        };
        assert_eq!(left, right, "case {i} {a:?} {b:?} {start}");
        assert!(x == y, "case {i} {a:?} {b:?} {start}");
        stale += usize::from(left.is_err());
        let answer = original.resolve(&x);
        assert_eq!(answer, adapted.resolve(&x), "case {i} {name:?} {a:?} {b:?}");
        iterations += 1;
    }
    println!(
        "{}",
        serde_json::json!({"iterations":iterations,"stale":stale,"invalid_utf8":invalid,"named_manifests":manifests})
    );
    ses_probes::missing_calls();
}
