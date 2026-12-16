// These hooks are installed after the generated bindings check the C status.
// The normal comparison sees unmodified output. A second call changes one
// byte at that boundary and must deliver that byte to the public caller.
use super::{AgentManifest, Plan, adapted};
use std::cell::RefCell;

#[derive(Default)]
struct Trace {
    starts: usize,
    prepared: usize,
    committed: usize,
    finishes: usize,
    hashes: usize,
    errors: usize,
    answer: Vec<u8>,
    marked: bool,
}

thread_local! {
    static TRACE: RefCell<Trace> = RefCell::default();
    static TOTAL: RefCell<[[usize; 2]; 2]> = RefCell::default();
    static FAULT: Option<String> = std::env::var("CLI_MANIFEST_FAULT").ok();
}

pub fn fault(name: &str) -> bool {
    FAULT.with(|f| f.as_deref() == Some(name))
}

pub fn accepted(which: &str, n: i64) {
    if n >= 0 {
        TRACE.with_borrow_mut(|t| match which {
            "start" => t.starts += 1,
            "prepare" => t.prepared += 1,
            "commit" => t.committed += 1,
            "finish" => t.finishes += 1,
            _ => unreachable!(),
        });
    }
}

pub fn answer(error: bool, bytes: &mut [u8]) {
    TRACE.with_borrow_mut(|t| {
        if error {
            t.errors += 1;
        } else {
            assert_eq!(bytes.len(), 64);
            t.hashes += 1;
        }
        if t.marked {
            assert!(bytes[0].is_ascii() && bytes[0] != b'!');
            bytes[0] = b'!';
        }
        t.answer.extend_from_slice(bytes);
    });
}

fn reject(why: &str) -> ! {
    eprintln!("manifest witness rejected {why}");
    std::process::exit(8);
}

fn observed(p: &Plan, marked: bool) -> Result<AgentManifest, String> {
    TRACE.set(Trace {
        marked,
        ..Default::default()
    });
    let mut got = adapted::agent_manifest(p);
    if fault("discard") {
        got = super::reference::agent_manifest(p);
    }
    let t = TRACE.take();
    if t.starts != 1 {
        reject("missing start");
    }
    let bytes = match &got {
        Ok(m) => {
            if t.prepared != p.tools.len()
                || t.committed != t.prepared
                || (t.finishes, t.hashes, t.errors) != (1, 1, 0)
            {
                reject("incomplete transaction");
            }
            m.manifest_digest.as_bytes()
        }
        Err(e) => {
            if t.committed >= p.tools.len()
                || t.prepared != t.committed
                || (t.finishes, t.hashes, t.errors) != (0, 0, 1)
            {
                reject("incomplete refusal");
            }
            e.as_bytes()
        }
    };
    if t.answer != bytes || (marked && bytes.first() != Some(&b'!')) {
        reject("discarded answer");
    }
    got
}

pub fn call(p: &Plan) -> Result<AgentManifest, String> {
    let got = observed(p, false);
    let index = usize::from(got.is_err());
    let challenge = TOTAL.with_borrow_mut(|counts| {
        let [seen, marked] = &mut counts[index];
        *seen += 1;
        if *seen <= 32 || *seen % 1024 == 0 {
            *marked += 1;
            true
        } else {
            false
        }
    });
    if challenge {
        let mut changed = observed(p, true);
        let (original, returned) = match (&got, &mut changed) {
            (Ok(m), Ok(n)) => (&m.manifest_digest, &mut n.manifest_digest),
            (Err(e), Err(f)) => (e, f),
            _ => reject("changed result kind"),
        };
        returned.replace_range(..1, &original[..1]);
        assert_eq!(got, changed);
    }
    got
}

pub fn report() {
    let [[ok, marked_ok], [err, marked_err]] = TOTAL.take();
    println!("witness {ok} {err} {marked_ok} {marked_err}");
}
