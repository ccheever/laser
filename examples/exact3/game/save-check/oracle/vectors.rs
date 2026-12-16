#![allow(dead_code, unused_imports)]
use exact_game_core::{Content, Game, Identity, Sim};
use exact_game_save_check::Fixture;
use std::cell::RefCell;
thread_local! {static TRACE:RefCell<(u32,Vec<u8>)>=RefCell::new((0,vec![]));}
fn put(op: u32, status: u32, a: u64, b: u64, x: &[u8], y: &[u8], m: u64) {
    TRACE.with_borrow_mut(|(n, v)| {
        if op == 0 {
            *n += 1;
        }
        v.push(op as u8);
        v.push(status as u8);
        for value in [a, b, m] {
            v.extend(value.to_le_bytes());
        }
        for bytes in [x, y] {
            v.extend((bytes.len() as u32).to_le_bytes());
            v.extend(bytes);
        }
    });
}
fn simple(op: u32, a: u64, b: u64) {
    put(op, 0, a, b, &[], &[], 0)
}
fn check<G: Game>(fs: &[Fixture<'_>], source: Option<&Content>) -> Result<(), String> {
    let actual = exact_game_save_check::check::<G>(fs, source);
    let code = match &actual {
        Ok(()) => 0,
        Err(s) if s.contains("ordinary load refused") => 101,
        Err(s) if s.contains("no kept save") => 102,
        Err(s) if s.contains("ordinary and reported") => 103,
        Err(s) if s.contains("load report differs") => 104,
        Err(s) if s.contains("continued hash") => 105,
        Err(s) if s.contains("resaved identity") => 106,
        Err(s) if s.contains("resaved world") => 107,
        _ => 100,
    };
    simple(0, fs.len() as u64, 0);
    let mut detail = String::new();
    let mut hashes = (0, 0);
    'capture: {
        let mut ids = Vec::new();
        for f in fs {
            let Ok(id) = Sim::identity_of(f.save) else {
                detail = Sim::identity_of(f.save).unwrap_err().to_string();
                put(1, 1, 0, 0, &f.save[..f.save.len().min(28)], &[], 0);
                break 'capture;
            };
            put(1, 0, id.logic, id.content, &f.save[..28], &[], 0);
            ids.push(id);
        }
        for id in G::registration().continued_identities() {
            simple(2, id.logic, id.content);
            if !ids.contains(&id) {
                detail = format!("{id:?}");
                break 'capture;
            }
        }
        put(2, 2, source.is_some() as u64, 0, &[], &[], 0);
        for (f, id) in fs.iter().zip(ids) {
            let ordinary = match source {
                Some(c) => Sim::load_with::<G>(f.save, c),
                None => Sim::load::<G>(f.save),
            };
            let op = if source.is_some() { 3 } else { 4 };
            let Ok(s) = ordinary else {
                detail = ordinary.err().unwrap().to_string();
                put(op, 1, 0, 0, &[], &[], 0);
                break;
            };
            simple(op, 0, 0);
            let (mut t, r) = Sim::load_reported_with::<G>(f.save, source).unwrap();
            simple(5, 0, 0);
            put(6, 0, 0, 0, &s.save(), &t.save(), 0);
            if s.save() != t.save() {
                break;
            }
            simple(7, s.hash(), t.hash());
            if s.hash() != t.hash() {
                break;
            }
            put(
                8,
                0,
                0,
                0,
                format!("{r:?}").as_bytes(),
                format!("{:?}", f.report).as_bytes(),
                0,
            );
            if r != f.report {
                detail = format!("{r:?}");
                break;
            }
            simple(9, 0, 0);
            (f.drive)(&mut t);
            simple(10, t.hash(), f.hash);
            if t.hash() != f.hash {
                hashes = (t.hash(), f.hash);
                break;
            }
            let resaved = t.save();
            let target = G::registration().continuation_target(id);
            let dest = target.unwrap_or(id);
            put(
                11,
                if target.is_some() { 0 } else { 2 },
                dest.logic,
                dest.content,
                &[],
                &[],
                0,
            );
            let next = Sim::identity_of(&resaved).unwrap();
            put(12, 0, next.logic, next.content, &resaved[..28], &[], 0);
            if next != dest {
                detail = format!("{dest:?}");
                break;
            }
            let (again, report) = Sim::load_reported_with::<G>(&resaved, source).unwrap();
            simple(13, 0, 0);
            put(
                14,
                if source.is_some() { 3 } else { 0 },
                again.hash(),
                f.hash,
                &[],
                &[],
                report.records.iter().map(|r| r.migrated).max().unwrap_or(0),
            );
        }
    }
    put(
        255,
        code,
        hashes.0,
        hashes.1,
        detail.as_bytes(),
        actual.as_ref().err().map_or(&[], |s| s.as_bytes()),
        0,
    );
    actual
}
include!(env!("HARVEST"));
mod continued;
struct Plain;
impl Game for Plain {
    type Args = u32;
    fn registration() -> exact_game_core::Registration {
        exact_game_core::Registration::new()
    }
    fn setup(_: &mut exact_game_core::World, _: &u32) {}
    fn tick(_: &mut exact_game_core::World, _: &exact_game_core::Input, _: &u32) {}
}
fn main() {
    check::<Plain>(&[], None).unwrap();
    let mut seed = 0x5eedu32;
    for j in 0..5 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let s = Sim::new::<Plain>(
            seed,
            7,
            Identity {
                logic: 7,
                content: seed.into(),
            },
        )
        .unwrap();
        let bytes = s.save();
        let (mut t, report) = Sim::load_reported::<Plain>(&bytes).unwrap();
        t.step(2);
        let f = Fixture {
            save: &bytes,
            report,
            drive: |s| s.step(2),
            hash: t.hash(),
        };
        check::<Plain>(&[f.clone(), f.clone()], Some(&Content::default())).unwrap();
        let short = Fixture {
            save: &bytes[..[0, 1, 16, bytes.len() - 1, 32][j]],
            ..f
        };
        check::<Plain>(&[short], None).unwrap_err();
    }
    // Distinguish the version interval from a truncated identity.
    let mut cases = Vec::new();
    for version in [2u32, 3, 4, 5, 6] {
        let mut bytes = b"EXACT3GS".to_vec();
        bytes.extend(version.to_le_bytes());
        bytes.extend(13u64.to_le_bytes());
        bytes.extend(29u64.to_le_bytes());
        for len in [7, 8, 11, 12, 16, 27, 28] {
            use exact_game_core::{data::DecodeError, LoadError};
            let raw = &bytes[..len];
            let (code, detail, logic, content) = match Sim::identity_of(raw) {
                Ok(id) => (0u32, 0u32, id.logic, id.content),
                Err(LoadError::NotASave) => (1, 0, 0, 0),
                Err(LoadError::Version { saved }) => (2, saved, 0, 0),
                Err(LoadError::Decode(DecodeError::End { at })) => {
                    (3, u32::try_from(at).unwrap(), 0, 0)
                }
                other => panic!("{other:?}"),
            };
            cases.push(u8::try_from(len).unwrap());
            cases.extend(code.to_le_bytes());
            cases.extend(detail.to_le_bytes());
            cases.extend(logic.to_le_bytes());
            cases.extend(content.to_le_bytes());
            cases.extend(raw);
        }
    }
    println!(
        "gsc_prefix 35 {}",
        cases.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    harness::run();
    migrations::run();
    continued::cases(|fs| check::<continued::Continued>(fs, None));
    TRACE.with_borrow(|(n, v)| {
        println!(
            "gsc_trace {n} {}",
            v.iter().map(|b| format!("{b:02x}")).collect::<String>()
        )
    });
}
