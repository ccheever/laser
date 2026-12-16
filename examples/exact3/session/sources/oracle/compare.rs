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
fn fallback(entry: &str) -> bool {
    if SKIP.load(Ordering::SeqCst) > 1000
        && std::env::var("SES_ORACLE_STOCK").as_deref() == Ok(entry)
    {
        eprintln!("stock fallback {entry}");
        return true;
    }
    false
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--substitute") {
        let name = std::env::args().nth(2).unwrap();
        let i = ses_bindings::ENTRIES
            .iter()
            .position(|v| *v == name)
            .unwrap();
        ses_probes::challenge(i, &name, 1000, "replaced", true);
        return;
    }
    let quick = std::env::args().nth(1).as_deref() == Some("--quick");
    if let Some(skip) = std::env::args().nth(1).filter(|_| !quick) {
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
        "./a.contract",
        "nested/../z.contract",
        "nested/.contract",
        "/outside.contract",
        "a.contract/.",
        "nested//a.contract",
        "nested/./a.contract",
        "😀.contract",
    ];
    let mut seed = 0x75b16f0de527a982;
    let mut manifests = 0;
    let corpus = manifest::cases();
    let mut iterations = 0;
    let mut stale = 0;
    let mut labels = 0;
    let mut aliases = 0;
    let mut slices = 0;
    let mut positions = 0;
    let mut paths = 0;
    let mut shifts = 0;
    let mut observations = 0;
    let mut invalid = 0;
    let mut imports = 0;
    let mut chains = 0;
    for i in 0..if quick { 2048 } else { 1_000_000 } {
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
        match i % 31 {
            0 => s.line = 0,
            1 => s.col = 0,
            2 => s.end_col = u32::MAX,
            3 => s.col = u32::MAX,
            _ => (),
        }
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
        let before = original.local_imports().unwrap();
        let after = adapted.local_imports().unwrap();
        assert_eq!(before, after, "imports {i}: {name:?}");
        assert!(
            before
                .keys()
                .map(|p| p.as_os_str())
                .eq(after.keys().map(|p| p.as_os_str())),
            "raw imports {i}: {name:?}"
        );
        imports += 1;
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
        assert_eq!(
            original.publication_contract_revision(),
            adapted.publication_contract_revision(),
            "label case {i}"
        );
        labels += 1;
        let path = std::path::Path::new(&a);
        let other = if i % 3 == 0 {
            path.join(".")
        } else if i % 3 == 1 {
            path.to_owned()
        } else {
            b.clone().into()
        };
        assert_eq!(
            path == other,
            ses_bindings::ses_sources_alias(
                path.as_os_str().as_encoded_bytes(),
                other.as_os_str().as_encoded_bytes()
            )
            .unwrap(),
            "alias {i}: {path:?} {other:?}"
        );
        aliases += 1;
        let end = if i % 16 == 0 {
            u32::MAX
        } else {
            i as u32 % (a.len() as u32 + 1)
        };
        let start = if i % 3 == 0 {
            0
        } else {
            i as u32 % (a.len() as u32 + 2)
        };
        assert_eq!(
            a.get(start as usize..end as usize).is_some(),
            ses_bindings::ses_sources_slice(a.as_bytes(), start, end).unwrap(),
            "slice {i}: {a:?} {start} {end}"
        );
        slices += 1;
        let line = if i % 4 == 0 { u32::MAX } else { i as u32 };
        let place = exact_core_engine::Place {
            file: a.clone(),
            line,
            col: end,
        };
        let mut dst = vec![0; a.len() + 22];
        let n = ses_bindings::ses_sources_position(a.as_bytes(), line, end, &mut dst).unwrap();
        assert_eq!(
            place.to_string().as_bytes(),
            &dst[..usize::try_from(n).unwrap()],
            "position {i}"
        );
        positions += 1;
        let split = i % raw.len();
        let ends = [split as u32, raw.len() as u32];
        assert_eq!(
            std::str::from_utf8(&raw[..split]).is_ok()
                && std::str::from_utf8(&raw[split..]).is_ok(),
            ses_bindings::ses_provenance_callers(&raw, &ends).unwrap(),
            "caller {i} {raw:?} {split}"
        );
        let mut frames = [ses_bindings::SesSrcFrame::default(); 2];
        let mut bytes = vec![0; raw.len()];
        let mut cursor = ses_bindings::SesSourceIndex::default();
        for (j, name) in [&raw[..split], &raw[split..]].into_iter().enumerate() {
            let code = ses_bindings::ses_sources_caller(
                &mut cursor,
                &mut frames,
                &mut bytes,
                name,
                end,
                start,
            )
            .unwrap();
            let valid = std::str::from_utf8(name).is_ok();
            assert_eq!(code, i32::from(valid), "frame {i} {raw:?} {split}");
            if !valid {
                assert_eq!((cursor.count, cursor.used), (0, 0));
                break;
            }
            let frame = frames[j];
            assert_eq!((frame.first, frame.last), (end, start));
            assert_eq!(cursor.count as usize, j + 1);
            let path = frame.path;
            assert_eq!(
                name,
                &bytes[path.start as usize..(path.start + path.size) as usize]
            );
        }
        chains += 1;
        paths += 1;
        let mut reader = ses_bindings::SesReader::default();
        let snap = seed;
        let locations = ses_bindings::SesLocations {
            development: 1,
            components: 0,
        };
        assert!(ses_bindings::ses_sources_reader(&mut reader, snap, 1, locations).unwrap());
        let message = i as u32 % 12 + 1;
        let column = if i % 5 == 0 { -1 } else { i64::from(end) };
        let action = ses_bindings::ses_sources_query(&mut reader, message, snap, column).unwrap();
        let mut started = ses_bindings::SesReader::default();
        let issued = ses_bindings::ses_sources_begin(
            &mut started,
            locations,
            message,
            snap,
            column >= 0,
            end,
        )
        .unwrap();
        assert_eq!(issued, action, "begin {i}");
        assert_eq!(
            (started.argument, started.method),
            (reader.argument, reader.method)
        );
        if message == 5 && column < 0 {
            assert_eq!(action, 0);
            assert_eq!(reader.serial, 0);
        } else {
            assert_eq!(action, if message == 11 { 2 } else { 1 });
            assert_eq!(
                reader.argument,
                if message == 5 { column as u64 } else { snap }
            );
            assert_eq!(
                ses_bindings::ses_sources_result(&mut reader, snap ^ 1, 1, end).unwrap(),
                -1
            );
            assert_eq!(
                ses_bindings::ses_sources_result(&mut reader, snap, 1, end).unwrap(),
                i64::from(end)
            );
        }
        observations += 1;
        let range = [0, a.len() as u32];
        let r = stock::Shift::new(name, &a, &b, range);
        let k = authored::Shift::new(name, &a, &b, range);
        let k = k.with_graph(Some((a.clone(), b.clone())));
        assert_eq!(k.advance_graph(&a), b);
        assert_eq!(k.advance_graph(&b), b);
        shifts += 1;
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
        serde_json::json!({"iterations":iterations,"chains":chains,"imports":imports,"stale":stale,"invalid_utf8":invalid,"named_manifests":manifests,"labels":labels,"aliases":aliases,"slices":slices,"positions":positions,"caller_paths":paths,"shift_graphs":shifts,"queries":observations})
    );
    ses_probes::missing_calls();
}
