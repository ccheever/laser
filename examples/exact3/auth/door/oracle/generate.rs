// Seeded projections, byte paths, header lists and source tables. Inputs here are
// synthetic. No transport, credential backend or external service runs.
use exact_auth_oauth::{AccountSnapshot, AccountState, AuthError, AuthOutcome};
use exact_plan::{builder::PlanBuilder, TypeKind};
extern crate self as ad_bindings;
include!(concat!(env!("AD_ABI"), "/door.rs"));
include!(concat!(env!("AD_SOURCE"), "/reader.inc"));
include!(concat!(env!("AD_SOURCE"), "/source.inc"));
mod holds {
    use exact_auth_door::{Committed, Fence, Unheld};
    use std::sync::{atomic::{AtomicU64, Ordering::SeqCst}, Arc};
    include!(concat!(env!("AD_SOURCE"), "/holding.inc"));

    struct Backing {
        live: Arc<AtomicU64>,
        opened: u64,
        revision: u64,
        pattern: u32,
    }
    impl Committed for Backing {
        fn holding(&self, revision: u64, wait: bool, run: &mut dyn FnMut()) -> Result<(), Unheld> {
            assert!(wait);
            assert_eq!(revision, self.revision);
            for index in 0..(self.pattern & 3) {
                let change = (self.pattern >> (index + 2)) & 1;
                self.live.store(self.opened ^ u64::from(change), SeqCst);
                run();
            }
            match (self.pattern >> 5) & 3 {
                0 => Ok(()),
                1 => Err(Unheld::Moved),
                2 => Err(Unheld::Busy),
                _ => Err(Unheld::Unreadable),
            }
        }
    }
    pub fn compare(i: u32) {
        let revision = (i as u64).wrapping_mul(0xb413_d6e1_a011_bb0f);
        let opened = !revision;
        let live = Arc::new(AtomicU64::new(opened));
        let backing = Arc::new(Backing { live: live.clone(), opened, revision, pattern: i });
        let fence = Fence::new(live.clone(), backing.clone(), revision);
        let mut expected = 0;
        let reference = fence.holding(|| { expected += 1; i });
        let passed = fence.passed();
        live.store(opened, SeqCst);
        let stamp = ad_bindings::ad_stamp(live.load(SeqCst), revision, 0).unwrap();
        let mut called = 0;
        let result = hold_once(&stamp, &live, &*backing, || { called += 1; i });
        let moved = ad_bindings::ad_passed(stamp.opened, live.load(SeqCst)).unwrap();
        assert_eq!((called, result, moved), (expected, reference, passed), "hold {i}");
    }
}
mod drain {
    include!(concat!(env!("AD_SOURCE"), "/filter.inc"));
}
mod headers {
    include!(concat!(env!("AD_SOURCE"), "/headers.rs"));
}
mod account {
    include!(concat!(env!("AD_SOURCE"), "/account.rs"));
}
#[allow(dead_code)]
mod reference {
    use exact_auth_oauth::{AuthError, AuthOutcome};
    use exact_engine_api::FailureKind;
    use std::sync::atomic::{AtomicU8, Ordering::SeqCst};
    include!("decisions/original.inc");
    pub fn flags(h: &[(String, String)], handle: Option<&str>) -> u32 {
        u32::from(credentialed(h))
            | (u32::from(handle.is_some_and(|s| h.iter().any(|(_, v)| v.contains(s)))) << 1)
    }
}
// Run stock first, then transfer its unchanged String to the adapter. Keeping
// just one backing allocation makes the 2^32-byte regression practical.
fn wide_header() {
    let mut rows = include_str!("wide-header.tsv").lines().skip(1);
    let row = rows.next().unwrap();
    assert!(rows.next().is_none());
    let fields = row.split('\t').collect::<Vec<_>>();
    let [name, byte, len, seal, "true", "None", "Ok"] = fields[..] else {
        panic!("bad wide header vector")
    };
    let len = len.parse::<usize>().unwrap();
    assert_eq!(byte.len(), 1);
    let input = vec![(name.to_owned(), byte.repeat(len))];
    let called = std::cell::Cell::new(false);
    let grant = |_: &str| {
        called.set(true);
        true
    };
    let read = |_: &str| {
        called.set(true);
        Ok(None)
    };
    let rust = exact_auth_door::fill(input, seal, grant, read).expect("Rust wide header");
    assert_eq!(rust[0].1.len(), len);
    assert!(!called.get());
    eprintln!("Rust returned Ok with {len} bytes");
    let k = headers::fill(rust, seal, grant, read).expect("K wide header");
    assert!(!called.get());
    assert_eq!(k.len(), 1);
    assert_eq!(k[0].0, name);
    assert_eq!(k[0].1.len(), len);
    assert!(k[0].1.bytes().all(|b| b == byte.as_bytes()[0]));
    // Reuse the literal as an account subject. Compare the typed field,
    // never the plan's u32 wire encoding. Drop each result before the next.
    let mut builder = PlanBuilder::new(0, 0);
    let string = builder.primitive(TypeKind::String);
    let record = builder.record("wide", &[("subject", string), ("state", string)]);
    let mut snapshot = AccountSnapshot {
        state: AccountState::SignedIn,
        issuer: String::new(),
        account_key: String::new(),
        subject: k.into_iter().next().unwrap().1,
        error: String::new(),
        generation: 1,
    };
    let mut measured = 0;
    for signed_in in [true, false] {
        snapshot.state = if signed_in {
            AccountState::SignedIn
        } else {
            AccountState::SignedOut
        };
        for linked in [false, true] {
            let record = if linked {
                account::account_value(builder.plan(), record, &snapshot)
            } else {
                exact_auth_door::account_value(builder.plan(), record, &snapshot)
            }
            .unwrap();
            let exact_plan::Value::Record(fields) = record else {
                panic!("record required")
            };
            assert_eq!(fields.len(), 2);
            let subject = fields[0].as_str().unwrap();
            assert_eq!(subject.len(), if signed_in { len } else { 0 });
            assert!(subject.bytes().all(|b| b == byte.as_bytes()[0]));
            assert_eq!(
                fields[1].text(),
                if signed_in { "signed-in" } else { "signed-out" }
            );
            measured = measured.max(subject.len());
        }
    }
    println!("[{len},{measured}]");
}

// Full packets on either side of the first nonzero fourth length byte.
// Portable tests also use truncated twins to avoid a huge wasm fixture.
fn wide_packets() {
    let mut compared = 0;
    for len in [(1usize << 24) - 1, 1 << 24] {
        let name = "n".repeat(len);
        assert_eq!(source_row(1, |_| &name, &name), Ok(0));
        let mut different = name.clone();
        different.replace_range(len-1.., "x");
        assert_eq!(source_row(2, |i| if i==0 { &different } else { &name }, &name), Ok(1));
        assert_eq!(source_row(1, |_| &different, &name),
                   Err(format!("the plan declares no source `{name}`")));
        assert_eq!(reader(&[&name], &name, "other"), 2);
        assert_eq!(reader(&[&name], &name, &name), 1);
        let mut packet = u32::try_from(len).unwrap().to_le_bytes().to_vec();
        packet.extend_from_slice(name.as_bytes());
        assert_eq!(ad_reader(&packet, name.as_bytes(), b"other").unwrap(), 2);
        assert_eq!(
            ad_lookup(&packet, name.as_bytes(), &mut [0; 64]).unwrap(),
            1
        );
        let mut builder = PlanBuilder::new(0, 0);
        let ty = builder.primitive(TypeKind::String);
        let rec = builder.record("fixture", &[(name.as_str(), ty)]);
        let plan = builder.plan();
        let o = AuthOutcome {
            ok: true,
            code: "ok",
            message: String::new(),
            retryable: false,
        };
        let rust = exact_auth_door::outcome_value(plan, rec, &o);
        assert!(rust.is_err());
        assert!(
            rust == account::outcome_value(plan, rec, &o),
            "field length {len}"
        );
        compared += 3;
    }
    for offset in [(1usize << 20) - 1, 1 << 20, (1 << 20) + 1] {
        let input = vec![("A".to_owned(), "v".repeat(offset) + "\x01Sx\x01")];
        let read = |_: &str| Ok(Some("filled".to_owned()));
        let rust = exact_auth_door::fill(input.clone(), "S", |n| n == "x", read);
        let linked = headers::fill(input, "S", |n| n == "x", read);
        assert!(rust.is_ok() && rust == linked, "delimiter offset {offset}");
        compared += 1;
    }
    println!("{compared}");
}

// Build each input independently and drop the result before the next
// implementation runs. Both outputs must equal the same complete byte run.
fn handle_expansion(size: usize) {
    let handle = "\x01Sx\x01";
    let replacement = "value";
    for linked in [false, true] {
        let mut value = String::with_capacity(size);
        value.push_str(handle);
        value.extend(std::iter::repeat_n('v', size - handle.len()));
        let input = vec![("A".to_owned(), value)];
        let order = std::cell::Cell::new(0);
        let grant = |name: &str| {
            assert_eq!(name, "x");
            assert_eq!(order.replace(1), 0);
            true
        };
        let read = |name: &str| {
            assert_eq!(name, "x");
            assert_eq!(order.replace(2), 1);
            Ok(Some(replacement.to_owned()))
        };
        let output = if linked {
            headers::fill(input, "S", grant, read)
        } else {
            exact_auth_door::fill(input, "S", grant, read)
        }
        .unwrap();
        assert_eq!(order.get(), 2);
        assert_eq!(output.len(), 1);
        let (header, text) = &output[0];
        assert_eq!(header, "A");
        assert_eq!(text.len(), size + 1);
        assert!(text.starts_with(replacement));
        assert!(text.as_bytes()[replacement.len()..]
            .iter()
            .all(|&b| b == b'v'));
        eprintln!("linked={linked} expanded {size} into {} bytes", text.len());
    }
    println!("{}", size + 1);
}

// Product::opener copies these three f32 fields without arithmetic.
// Exercise each bit pattern in each position, then use mixed mantissas.
fn viewport_bits(i: u32) {
    use exact_engine_api::Viewport;
    const SPECIAL: [u32; 8] = [
        0, 0x8000_0000, 0x7f80_0000, 0xff80_0000,
        0x7fc0_3456, 0xffa0_0071, 1, 0x8000_0001,
    ];
    let input = |slot: u32| {
        let bits = if i < 8 {
            SPECIAL[((i + slot) % 8) as usize]
        } else {
            i.wrapping_mul(0x9e37_79b9).rotate_left(slot * 9)
        };
        f32::from_bits(bits)
    };
    let view = Viewport { width: input(0), height: input(1), font: input(2) };
    let reference = [view.width, view.height, view.font].map(f32::to_bits);
    let mut job = [0; 7];
    let session = (i as u64) << 32;
    for op in [5, 1, 2] {
        let next = ad_opener(
            &mut job, session, !session, view.width.to_bits(), view.height.to_bits(),
            view.font.to_bits(), false, i & 1 != 0,
        ).unwrap();
        assert_eq!(next, op);
    }
    assert_eq!(&job[1..3], &[session, !session]);
    let observed = [job[3], job[4], job[5]]
        .map(|word| f32::from_bits(u32::try_from(word).unwrap()).to_bits());
    assert_eq!(observed, reference, "viewport {i}");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("handle-expansion") {
        return handle_expansion(std::env::args().nth(2).unwrap().parse().unwrap());
    }
    if std::env::args().nth(1).as_deref() == Some("wide-packets") {
        return wide_packets();
    }
    if std::env::args().nth(1).as_deref() == Some("wide-header") {
        return wide_header();
    }
    let mut seed = 0xace31u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 8
    };
    let choose = |r: u32| {
        [
            "",
            "\x01",
            "\0",
            "a",
            "S",
            "other",
            "\r",
            "\n",
            "π",
            "\x01Sa\x01",
            "\x01Sother\x01",
            "\x01S",
            "\x01a\x01",
            "\x01\x01",
            "字",
            "\t",
        ][r as usize % 16]
    };
    let mut counts = [0u32; 13];
    for i in 0..1_000_000 {
        let mut value = String::new();
        for _ in 0..draw() % 9 {
            value.push_str(choose(draw()));
        }
        let seal = match draw() % 5 {
            0 => "",
            1 => "π",
            2 => "\x01",
            _ => "S",
        };
        let answer = match draw() % 6 {
            0 => Err(AuthError::Locked),
            1 => Ok(None),
            2 => Err(AuthError::TokenHttp(429)),
            _ => Ok(Some(choose(draw()).to_owned())),
        };
        let h = vec![
            (choose(draw()).to_owned(), value.clone()),
            ("X".to_string(), "\x01Sa\x01".to_string()),
        ];
        let run = |k: bool| {
            let calls = std::cell::RefCell::new(vec![]);
            let grant = |n: &str| {
                calls.borrow_mut().push((1, n.to_owned()));
                n == "a"
            };
            let read = |n: &str| {
                calls.borrow_mut().push((2, n.to_owned()));
                answer.clone()
            };
            let r = if k {
                headers::fill(h.clone(), seal, grant, read)
            } else {
                exact_auth_door::fill(h.clone(), seal, grant, read)
            };
            (r, calls.into_inner())
        };
        assert_eq!(
            run(false),
            run(true),
            "header {i} {h:?} {seal:?} {answer:?}"
        );
        counts[0] += 1;
        let mut builder = PlanBuilder::new(0, 0);
        let ty = builder.primitive(TypeKind::String);
        let mut fields = vec![];
        for _ in 0..draw() % 8 {
            let names = if i % 2 == 0 {
                [
                    "subject",
                    "state",
                    "error",
                    "subject",
                    "error",
                    "state",
                    "error",
                    value.as_str(),
                ]
            } else {
                [
                    "code",
                    "message",
                    "ok",
                    "retryable",
                    "code",
                    "message",
                    "ok",
                    value.as_str(),
                ]
            };
            fields.push((names[draw() as usize % 8], ty));
        }
        let rec = builder.record("fixture", &fields);
        let plan = builder.plan();
        let state = [
            AccountState::SignedIn,
            AccountState::SignedOut,
            AccountState::Locked,
            AccountState::Unavailable,
        ][draw() as usize % 4];
        assert_eq!(
            account::state_name(state),
            exact_auth_door::state_name(state)
        );
        let s = AccountSnapshot {
            state,
            issuer: String::new(),
            account_key: String::new(),
            subject: value.clone(),
            error: choose(draw()).into(),
            generation: 1,
        };
        let o = AuthOutcome {
            ok: draw() % 2 == 0,
            code: "ok",
            message: value.clone(),
            retryable: draw() % 2 == 0,
        };
        assert_eq!(
            exact_auth_door::account_value(plan, rec, &s),
            account::account_value(plan, rec, &s),
            "account {i} {fields:?} {s:?}"
        );
        counts[1] += 1;
        assert_eq!(
            exact_auth_door::outcome_value(plan, rec, &o),
            account::outcome_value(plan, rec, &o),
            "outcome {i} {fields:?} {o:?}"
        );
        counts[2] += 1;
        let handle = (draw() % 4 != 0).then(|| choose(draw()));
        let mut cursor = AdNames::default();
        let mut reply: Option<(&str, &str)> = None;
        loop {
            let (name, bytes) = reply.unwrap_or(("", ""));
            let request = ad_classify(
                &mut cursor,
                u64::try_from(h.len()).unwrap(),
                reply.is_some(),
                name.as_bytes(),
                bytes.as_bytes(),
                handle.is_some(),
                handle.unwrap_or("").as_bytes(),
            )
            .unwrap();
            if request == 0 {
                break;
            }
            assert_eq!(request, 1);
            let header = &h[cursor.row as usize];
            reply = Some((header.0.as_str(), header.1.as_str()));
        }
        assert_eq!(
            cursor.phase,
            reference::flags(&h, handle),
            "scan {i} {h:?} {handle:?}"
        );
        counts[3] += 1;
        let names = [choose(draw()), "a", value.as_str(), choose(draw())];
        let grants = &names[..draw() as usize % 5];
        let wanted = names[draw() as usize % 4];
        let oauth = choose(draw());
        let mut packet = Vec::new();
        for g in grants {
            packet.extend_from_slice(&u32::try_from(g.len()).unwrap().to_le_bytes());
            packet.extend_from_slice(g.as_bytes());
        }
        let expected = if !grants.contains(&wanted) {
            0
        } else if wanted == oauth {
            1
        } else {
            2
        };
        assert_eq!(
            ad_reader(&packet, wanted.as_bytes(), oauth.as_bytes()).unwrap(),
            expected,
            "reader {i} {grants:?} {wanted:?} {oauth:?}"
        );
        assert_eq!(reader(grants, wanted, oauth), expected, "direct grant {i}");
        counts[4] += 1;
        use std::os::unix::ffi::OsStrExt;
        let mut base = match draw() % 5 {
            0 => vec![],
            1 => b"/\xff".to_vec(),
            2 => b"/tmp//".to_vec(),
            _ => vec![b'/'],
        };
        base.extend_from_slice(value.as_bytes());
        let mut key = "a".repeat(64);
        if draw() % 2 == 0 {
            key.replace_range(draw() as usize % 65.., choose(draw()));
        }
        let path = std::path::Path::new(std::ffi::OsStr::from_bytes(&base));
        let expected = exact_origin_start::AccountDirectory::new(path, &key)
            .ok()
            .and_then(|dir| Some(dir.path().parent()?.join("kept.exkp")));
        let mut dest = [0; 256];
        let n = ad_kept_path(&base, key.as_bytes(), &mut dest).unwrap() as usize;
        assert_eq!(
            (n != 0).then_some(&dest[..n]),
            expected.as_ref().map(|p| p.as_os_str().as_bytes()),
            "path {i} {base:?} {key:?}"
        );
        counts[5] += 1;
        let row = ad_lookup(&packet, wanted.as_bytes(), &mut dest).unwrap();
        let reference = grants.iter().position(|&s| s == wanted)
            .ok_or_else(|| format!("the plan declares no source `{wanted}`"));
        assert_eq!(source_row(grants.len(), |i| grants[i], wanted), reference,
                   "borrowed row {i} {grants:?} {wanted:?}");
        match grants.iter().position(|&s| s == wanted) {
            Some(index) => assert_eq!(
                row,
                i64::try_from(index).unwrap() + 1,
                "row {i} {grants:?} {wanted:?}"
            ),
            None => {
                let msg = format!("the plan declares no source `{wanted}`");
                assert_eq!(
                    row,
                    -i64::try_from(msg.len()).unwrap(),
                    "missing {i} {grants:?} {wanted:?}"
                );
                assert_eq!(&dest[..msg.len()], msg.as_bytes(), "reason {i} {wanted:?}");
            }
        }
        counts[6] += 1;
        let name = ["exactAccount", "exactSignIn", "exactSignOut", wanted][draw() as usize % 4];
        let mut name = name.to_owned();
        if draw() % 2 == 0 {
            name.push_str(choose(draw()));
        }
        let tag = match name.as_str() {
            "exactAccount" => 1,
            "exactSignIn" => 2,
            "exactSignOut" => 3,
            _ => 0,
        };
        assert_eq!(
            ad_source(&name.as_bytes()[..name.len().min(13)]).unwrap(),
            tag,
            "source {i} {name:?}"
        );
        counts[7] += 1;
        let (stage, state, prior) = (draw() % 6, draw() % 4, draw() % 4);
        let (refused, changed, revision) = (draw() % 2 == 1, draw() % 5 == 1, draw() % 7 == 1);
        let moving = match stage {
            1 | 2 | 5 => state != 1 || wanted != oauth || changed || revision,
            0 if refused => state != prior || changed || revision,
            0 => state == 1 || state != prior || value != oauth || changed || revision,
            3 => false,
            _ => true,
        };
        assert_eq!(ad_moving(stage,state,prior,refused,changed as u64,0,revision as u64,0,
            wanted.as_bytes(),oauth.as_bytes(),value.as_bytes(),oauth.as_bytes()).unwrap(),moving,
            "move {i} {stage} {state} {prior} {refused} {changed} {revision} {wanted:?} {oauth:?} {value:?}");
        counts[8] += 1;
        let retries = draw() % 103;
        let own = refused && changed && wanted == oauth;
        let expected = if !own {
            0
        } else if retries < 100 {
            i32::try_from(retries).unwrap() + 1
        } else {
            -1
        };
        assert_eq!(
            ad_refused(
                refused,
                changed,
                wanted.as_bytes(),
                oauth.as_bytes(),
                retries
            )
            .unwrap(),
            expected,
            "retry {i} {refused} {changed} {wanted:?} {oauth:?} {retries}"
        );
        counts[9] += 1;
        // Keep exactly the original stable retain order across several loans.
        let current = (i / 5 % 4) as u64;
        let slots: Vec<_> = (0..i % 132).map(|j| (j, ((j ^ i) % 4) as u64)).collect();
        let mut kept = slots.clone();
        kept.retain(|item| item.1 == current);
        assert_eq!(drain::select_current(slots, current, |item| item.1), kept, "retain {i}");
        counts[10] += 1;
        holds::compare(i as u32);
        counts[11] += 1;
        viewport_bits(i as u32);
        counts[12] += 1;
    }
    println!("{counts:?}");
}
