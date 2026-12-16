//! A boolean field of a fixed publication answer can select a view arm.
//! Adapter: every decision is facts/baked_arms.lsrk. K reads the plan's
//! derive, resource and region rows, chooses the When regions a selected
//! resource's Boolean field decides, allocates the two reserved guard
//! derives in first-use order and writes their names and code bytes. Rust
//! only lays the rows out and replays K's bytes through exact-plan's
//! builder, which owns the plan (NEEDS.md, exact-plan).
use crate::facts_k::answer;
use exact_plan::bytecode::instructions;
use exact_plan::{asm::Asm, builder::PlanBuilder, Code, DerivesId, Opcode, Plan, RegionKind};

/// R9: a build with FACTS_BYPASS naming an entry skips K there and returns
/// the empty answer; the linked check requires the suites to fail.
fn bypass(entry: &str) -> bool {
    option_env!("FACTS_BYPASS") == Some(entry)
}

fn push(bytes: &mut Vec<u8>, words: &mut Vec<u32>, part: &[u8]) {
    words.extend([bytes.len() as u32, part.len() as u32]);
    bytes.extend_from_slice(part);
}

/// Derive rows (name, body) as byte spans of one pool.
fn derives(plan: &Plan, bytes: &mut Vec<u8>) -> Vec<u32> {
    let mut words = Vec::with_capacity(plan.derives.len() * 4);
    for d in plan.derives.iter() {
        push(bytes, &mut words, plan.str(d.name).as_bytes());
        push(bytes, &mut words, plan.code(d.body));
    }
    words
}

/// K's code bytes for one body, rebuilt with the builder's assembler. The
/// guard payload holds only Bool and LoadDerive; anything else, or bytes
/// that do not reassemble to K's, is a broken answer.
fn assemble(b: &mut PlanBuilder, bytes: &[u8]) -> Code {
    let mut asm = Asm::new();
    for step in instructions(bytes) {
        let step = step.expect("facts K wrote unreadable guard code");
        match step.op {
            Opcode::Bool => {
                asm.bool(step.args[0] != 0);
            }
            Opcode::LoadDerive => {
                asm.load_derive(DerivesId(step.args[0] as u32));
            }
            Opcode::Return => break,
            op => panic!("facts K wrote {op:?} in a guard body"),
        }
    }
    let code = b.code(asm);
    assert_eq!(b.plan().code(code), bytes, "guard code reassembles to K's bytes");
    code
}

pub(crate) fn mark(b: &mut PlanBuilder, selected: &[bool]) -> Vec<(usize, Code)> {
    if bypass("mark") {
        return Vec::new();
    }
    let plan = b.plan();
    let mut bytes = Vec::new();
    let derives = derives(plan, &mut bytes);
    let mut resources = Vec::with_capacity(plan.resources.len() * 2);
    for r in plan.resources.iter() {
        push(&mut bytes, &mut resources, plan.bytes(r.initial));
    }
    let mut regions = Vec::with_capacity(plan.regions.len() * 3);
    for r in plan.regions.iter() {
        regions.push((r.kind == RegionKind::When) as u32);
        push(&mut bytes, &mut regions, plan.code(r.subject));
    }
    let selected: Vec<u8> = selected.iter().map(|&s| s as u8).collect();
    let mut triples = vec![0u32; plan.regions.len() * 3];
    let n = answer(
        "web_baked_mark",
        web_facts_k::web_baked_mark(&bytes, &derives, &resources, &regions, &selected, &mut triples),
    );
    assert!(n >= 0, "facts K web_baked_mark refused the plan: {n}");
    let mut codes: [Option<Code>; 2] = [None, None];
    let mut marks = Vec::with_capacity(n as usize);
    for t in triples[..3 * n as usize].chunks(3) {
        let (region, test, id) = (t[0] as usize, t[1] as usize, t[2]);
        if codes[test].is_none() {
            let mut payload = vec![0u8; 64];
            let size = if bypass("guard") {
                0
            } else {
                answer("web_baked_guard", web_facts_k::web_baked_guard(test as u32, id, &mut payload))
            };
            if size <= 0 {
                // No guard bytes: the region keeps its subject.
                continue;
            }
            let payload = &payload[..size as usize];
            // Name, then the body (Bool, value, Return), then the subject
            // (LoadDerive, id, Return).
            let (name, codes_bytes) = payload.split_at(payload.len() - 9);
            let name = std::str::from_utf8(name).expect("facts K writes UTF-8 guard names");
            let ty = b.primitive(exact_plan::TypeKind::Bool);
            let body = assemble(b, &codes_bytes[..3]);
            let guard = b.derive(name, ty, body);
            assert_eq!(guard.0, id, "facts K allocated guard derive {id}");
            codes[test] = Some(assemble(b, &codes_bytes[3..]));
        }
        marks.push((region, codes[test].expect("guard code")));
    }
    marks
}

pub(crate) fn branch(plan: &Plan, subject: Code) -> Option<usize> {
    if bypass("branch") {
        return None;
    }
    let mut bytes = Vec::new();
    let derives = derives(plan, &mut bytes);
    let n = answer(
        "web_baked_branch",
        web_facts_k::web_baked_branch(plan.code(subject), &bytes, &derives),
    );
    (n >= 0).then_some(n as usize)
}
