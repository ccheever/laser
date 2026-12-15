use contract_syntax::{Expanded, File};
use exact_plan::Plan;
#[allow(dead_code)]
mod bindings;
include!("project.rs");
fn run(input: &[u8]) -> Vec<u8> {
    let mut cap = 4096.max(input.len() * 2);
    loop {
        let mut d = vec![0; cap];
        let n = bindings::vl_run(input, &mut vec![0; cap], &mut d).unwrap();
        if n != u32::MAX {
            d.truncate(n as usize);
            return d;
        }
        cap = cap.checked_mul(2).unwrap();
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
    let bytes = run(&plan_input(e, p, hash_cons));
    let mut s = &bytes[..];
    let mut verdicts = vec![];
    while !s.is_empty() {
        let k = word(&mut s);
        if k==u32::MAX {panic!("{}",text(&mut s));}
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
