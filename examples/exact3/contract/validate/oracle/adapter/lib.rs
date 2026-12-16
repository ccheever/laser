use contract_syntax::{Expanded, File};
use exact_plan::Plan;
#[allow(dead_code)]
mod bindings;
include!("project.rs");
// A K slice length is a u32, so loans double up to u32::MAX and no further.
fn grow(n: usize) -> usize {
    let limit = u32::MAX as usize;
    assert!(n < limit, "K refused a loan of u32::MAX elements");
    n.saturating_mul(2).min(limit)
}
// Plan offsets (u32 offset + len in exact_plan) and the arena's created
// count panic or wrap on overflow as the build's overflow-checks setting
// says. K answers with the panic; only then, or before an arena call whose
// created count is at usize::MAX, is the setting asked, once per process,
// by an overflow under catch_unwind with the panic hook silenced. A wrapping
// build sets request cell 78, and K wraps where Rust does.
pub(crate) fn wraps() -> bool {
    use std::hint::black_box;
    static WRAPS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WRAPS.get_or_init(|| {
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let wrapped = std::panic::catch_unwind(|| black_box(black_box(u32::MAX) + black_box(1))).is_ok();
        std::panic::set_hook(hook);
        wrapped
    })
}
// The report ends at a panic: [u32::MAX, text] after the verdicts before it.
fn overflowed(bytes: &[u8]) -> bool {
    let mut s = bytes;
    while !s.is_empty() {
        let k = word(&mut s);
        if k == u32::MAX {
            return text(&mut s) == "attempt to add with overflow";
        }
        text(&mut s);
        match k {
            0 => drop((word(&mut s), word(&mut s))),
            _ => drop(text(&mut s)),
        }
    }
    false
}
fn run(input: &[u8]) -> Vec<u8> {
    let mut cap = 4096.max(input.len() * 2);
    loop {
        let mut d = vec![0; cap];
        let n = bindings::vl_run(input, &mut vec![0; cap], &mut d).unwrap();
        if n != u32::MAX {
            d.truncate(n as usize);
            return d;
        }
        cap = grow(cap);
    }
}
fn word(s: &mut &[u8]) -> u32 {
    let (a, b) = s.split_at(4);
    *s = b;
    u32::from_le_bytes(a.try_into().unwrap())
}
fn text(s: &mut &[u8]) -> String {
    let n = word(s) as usize;
    let (a, b) = s.split_at(n);
    *s = b;
    String::from_utf8(a.to_vec()).unwrap()
}
impl PlanValidationReport {
    fn issues(&self, op: u32) -> Vec<String> {
        let bytes = run(&report_input(self, op));
        let mut s = &bytes[..];
        let mut result = vec![];
        while !s.is_empty() {
            result.push(text(&mut s));
        }
        result
    }
    pub fn require_all_validated(&self) -> Result<(), Vec<String>> {
        let v = self.issues(1);
        if v.is_empty() {
            Ok(())
        } else {
            Err(v)
        }
    }
    pub fn mismatches(&self) -> Vec<String> {
        self.issues(2)
    }
}
pub fn validate_plan(f: &File, e: &Expanded, p: &Plan) -> PlanValidationReport {
    validate_plan_with_mode(f, e, p, true)
}
pub fn validate_plan_with_mode(
    _: &File,
    e: &Expanded,
    p: &Plan,
    hash_cons: bool,
) -> PlanValidationReport {
    let mut input = plan_input(e, p, hash_cons);
    let bytes = loop {
        let bytes = run(&input);
        if input[312] == 0 && overflowed(&bytes) && wraps() {
            input[312] = 1;
            continue;
        }
        break bytes;
    };
    let mut s = &bytes[..];
    let mut verdicts = vec![];
    while !s.is_empty() {
        let k = word(&mut s);
        if k == u32::MAX {
            panic!("{}", text(&mut s));
        }
        let body = text(&mut s);
        verdicts.push(match k {
            0 => BodyVerdict::Validated {
                body,
                instructions: word(&mut s) as usize,
                dag_nodes: word(&mut s) as usize,
            },
            1 => BodyVerdict::Mismatch {
                body,
                detail: text(&mut s),
            },
            2 => BodyVerdict::Unknown {
                body,
                reason: text(&mut s),
            },
            _ => panic!(),
        });
    }
    PlanValidationReport { verdicts }
}
