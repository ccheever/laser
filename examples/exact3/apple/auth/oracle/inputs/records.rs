use crate::sheet::lit;
use crate::support::Double;
use exact_apple_auth::*;
use exact_secrets::{CredentialLease, LeasedBackend, SecretError, TypedBackend};
use std::cell::Cell;
use std::sync::Arc;
use std::sync::Mutex;

fn tag(e: &SecretError) -> u32 {
    match e {
        SecretError::UnavailableBeforeFirstUnlock(_) => 23,
        SecretError::Unavailable(_) => 24,
        SecretError::Io(_) => 25,
        SecretError::InvalidName(_) => 26,
        SecretError::InvalidData(_) => 28,
        SecretError::Busy => 29,
        _ => panic!("{e:?}"),
    }
}
fn message(e: SecretError) -> String {
    match e {
        SecretError::UnavailableBeforeFirstUnlock(m)
        | SecretError::Unavailable(m)
        | SecretError::Io(m)
        | SecretError::InvalidName(m)
        | SecretError::InvalidData(m) => m,
        _ => panic!("{e:?}"),
    }
}
pub fn keys() {
    let tests = include_str!("../../tests/keychain.rs");
    let token = tests
        .split_once("const TOKEN: &str = \"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let statuses = [
        INTERACTION_NOT_ALLOWED,
        MISSING_ENTITLEMENT,
        DUPLICATE_ITEM,
        -50,
        -25293,
        ITEM_NOT_FOUND,
        0,
        1,
        i32::MIN,
        i32::MAX,
    ];
    let mut i = 0;
    let app = "com.exact.notebook";
    let service = "exact.secrets";
    let name = "auth.access_token";
    let mut emit = |expr: String| {
        println!("pub fn test_aa_key_{i}() -> bool:\n\treturn {expr}");
        i += 1;
    };
    let mut seed = 12345u32;
    let random = (0..15).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as i32
    });
    for status in statuses.into_iter().chain(random) {
        for (op, key) in [("read", name), ("write", "a"), ("forget", "auth.slot.1")] {
            let e = refusal(status, op, key);
            emit(format!("aa_error_case(status: {status}, op: b{op:?}, name: b{key:?}, code: {}, expected: {})",tag(&e),lit(message(e).as_bytes())));
        }
        let e = read_answer(Err(status), name);
        emit(format!(
            "aa_read(ok: false, status: {status}, data: b\"\")=={}",
            e.err().map_or(22, |e| tag(&e))
        ));
    }
    for data in [
        token.as_bytes(),
        b"",
        b"a",
        b"\xff",
        b"\x00",
        b"\xc2",
        b"\xe0\x80\x80",
        b"\xed\xa0\x80",
        b"\xf4\x8f\xbf\xbf",
        b"\xf4\x90\x80\x80",
    ] {
        let answer = read_answer(Ok(data.to_vec()), name);
        emit(format!(
            "aa_read(ok: true, status: 0, data: {})=={}",
            lit(data),
            answer.as_ref().err().map_or(20, tag)
        ));
        if let Err(e) = answer {
            emit(format!(
                "aa_text_case(kind: 8, a: b{name:?}, b: b\"\", c: b\"\", expected: {})",
                lit(message(e).as_bytes())
            ));
        }
    }
    let root = tempfile::tempdir().unwrap();
    let ops = Double::default();
    for a in [
        app,
        "com.exact.notes",
        "",
        "..",
        ".",
        "../x",
        "a/b",
        ".hidden",
        "a\0b",
        "a",
        "💡",
    ] {
        for svc in [
            service,
            "Upper",
            "other",
            "",
            "..",
            "a",
            &"x".repeat(64),
            &"x".repeat(65),
        ] {
            let store = KeychainBackend::in_directory(ops.clone(), a, svc, root.path());
            // Both invalid inputs use InvalidName. The K continuation
            // distinguishes which of the two diagnostics Rust selected.
            let code = match store.as_ref().err() {
                Some(SecretError::InvalidName(s))
                    if s == "name the app by its bundle identifier" =>
                {
                    30
                }
                e => e.map_or(20, tag),
            };
            emit(format!(
                "aa_namespace(app: {}, service: {}, home: true, first: true)=={}",
                lit(a.as_bytes()),
                lit(svc.as_bytes()),
                code
            ));
            if let Ok(store) = store {
                let flight = store.flight_path("auth.flight.a");
                for (kind, value) in [
                    (1, lease_directory(a, svc)),
                    (2, flight.file_name().unwrap().to_str().unwrap().to_owned()),
                ] {
                    emit(format!("aa_text_case(kind: {kind}, a: {}, b: {}, c: b\"auth.flight.a\", expected: {})",lit(a.as_bytes()),lit(svc.as_bytes()),lit(value.as_bytes())));
                }
            }
        }
    }
    for key in [
        "Bad Name",
        "",
        "Bad/Name",
        ".",
        "auth.subject",
        "auth.slot.1",
        "auth.flight.a",
        "auth.flight.b",
    ] {
        let result = KeychainBackend::in_directory(ops.clone(), app, service, root.path())
            .unwrap()
            .read_typed(key);
        let action = result.err().map_or(3, |e| tag(&e));
        emit(format!(
            "aa_record_step(mode: 0, phase: 0, ok: true, status: 0, name: {})=={action}",
            lit(key.as_bytes())
        ));
    }
    for mode in [1, 2, 4, 5, 6, 7] {
        for failure in ["update", "delete", "add", "retry", "permit", "success"] {
            for status in statuses {
                let log = Arc::new(Mutex::new(Vec::new()));
                let double = Double::default();
                let probe = Trace(double.clone(), log.clone());
                let store =
                    KeychainBackend::in_directory(probe, app, service, root.path()).unwrap();
                let lease = store.try_lease().unwrap();
                log.lock().unwrap().clear();
                if failure == "retry" {
                    double.fail("update", ITEM_NOT_FOUND);
                    double.fail("add", DUPLICATE_ITEM);
                    double.fail("update", status);
                } else if failure != "permit" && failure != "success" {
                    double.fail(failure, status);
                }
                let allowed = failure != "permit";
                let value = if [2, 5, 7].contains(&mode) {
                    None
                } else {
                    Some(token)
                };
                let asks = Cell::new(0);
                let result = match mode {
                    1 | 2 => store.write_typed(name, value).map(|_| true),
                    4 | 5 => lease.write_credential(name, value).map(|_| true),
                    _ => lease.write_credential_if(name, value, &mut || {
                        asks.set(asks.get() + 1);
                        allowed
                    }),
                };
                let code = match result {
                    Ok(true) => 20,
                    Ok(false) => 21,
                    Err(e) => tag(&e),
                };
                let events = log.lock().unwrap();
                let mut calls = vec![];
                let mut ok = vec![];
                let mut codes = [0; 3];
                for (j, &(action, result)) in events.iter().enumerate() {
                    calls.push(action);
                    ok.push(result.is_ok() as u8);
                    codes[j] = result.err().unwrap_or(0);
                }
                emit(format!("aa_trace(mode: {mode}, allowed: {allowed}, asked: {}, calls: {}, ok: {}, first: {}, second: {}, third: {}, code: {code})",asks.get(),lit(&calls),lit(&ok),codes[0],codes[1],codes[2]));
                if failure == "success" || failure == "permit" {
                    break;
                }
            }
        }
    }
    // First-byte guard, valid neighbours and refusal order.
    for a in ["\0", "/x", "x", "x/", "x\0", "x.", ".x", "💡"] {
        for svc in ["z_.a_x0.", "!"] {
            let code = match KeychainBackend::in_directory(ops.clone(), a, svc, root.path()) {
                Ok(_) => 20,
                Err(SecretError::InvalidName(m)) if m == "name the app by its bundle identifier" => 30,
                Err(SecretError::InvalidName(_)) => 26,
                Err(e) => panic!("{e:?}"),
            };
            emit(format!("aa_namespace(app: {}, service: {}, home: true, first: true)=={code}",
                         lit(a.as_bytes()), lit(svc.as_bytes())));
        }
    }
}
struct Trace(Double, Arc<Mutex<Vec<(u8, Result<(), i32>)>>>);
impl Trace {
    fn log(&self, action: u8, r: Result<(), i32>) -> Result<(), i32> {
        self.1.lock().unwrap().push((action, r));
        r
    }
}
impl SecOps for Trace {
    fn copy(&self, item: Item) -> Result<Vec<u8>, i32> {
        self.0.copy(item)
    }
    fn add(&self, item: Item, data: &[u8]) -> Result<(), i32> {
        self.log(6, self.0.add(item, data))
    }
    fn update(&self, item: Item, data: &[u8]) -> Result<(), i32> {
        self.log(5, self.0.update(item, data))
    }
    fn delete(&self, item: Item) -> Result<(), i32> {
        self.log(4, self.0.delete(item))
    }
}
