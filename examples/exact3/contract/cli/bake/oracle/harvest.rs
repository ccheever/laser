use contract::BakeError;
use exact_plan::Plan;

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut buf = String::new();
    for x in bytes {
        write!(buf, "{x:02x}").unwrap();
    }
    buf
}

fn vector(kind: &str, data: &[u8], answer: &[u8]) {
    println!("{kind}\t{}\t{}", hex(data), hex(answer));
}

fn shape(kind: &str, p: &Plan, verdict: Result<(), BakeError>) {
    let answer = match verdict {
        Ok(()) => String::new(),
        Err(BakeError::Lint { site: None, id, message }) => format!("{id}\0{message}"),
        err => panic!("{err:?}"),
    };
    vector(kind, &plan::pack(p), answer.as_bytes());
}

fn compile(s: &str) -> Plan {
    contract::compile(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn midi_cases() {
    // src is extracted from sent_messages_answer_their_own_fields_only.
    for extra in ["", "  velocity: number\n"] {
        let p = compile(&src(extra));
        shape("midi", &p, midi::shape(&p));
    }
    let mut seed = 0x7d45_u32;
    for name in ["inputs", "outputs", "sent", "state"] {
        for ty in ["number", "string[]", "Item[]"] {
            for member in ["id: string, name: string, manufacturer: string, state: string",
                           "output: string, data: number[], timeStamp: number", "bad: bool, later: string"] {
                let code = format!("type Item = {{ {member} }}\ntype M = {{ {name}: {ty} }}\ncomponent A\n  resource port = exactMIDI() as shape M\n  view\n    text \"m\"\n");
                let p = compile(&code);
                shape("midi", &p, midi::shape(&p));
                if ty == "Item[]" && name != "state" {
                    let mut q = p.clone();
                    let t = q.resources[0].ty;
                    let f = q.type_(t).fields.iter().next().unwrap();
                    let id = q.field(f).ty;
                    q.types[id.0 as usize].elem = None;
                    shape("midi", &q, midi::shape(&q));
                }
            }
        }
        for _ in 0..4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let p = compile(&src(&format!("  data{seed}: number\n")));
            shape("midi", &p, midi::shape(&p));
        }
    }
    for s in [RELEASE, REFRESH, "component A\n  view\n    text \"none\"\n"] {
        let p = compile(s);
        shape("midi", &p, midi::shape(&p));
    }
}

fn main() {
    midi_cases();
    activity_cases();
}

fn activity_cases() {
    for member in [
        "id: string, kind: string, state: string, activityState: string, token: string?",
        "kind: string", "id: bool", "token: string", "token: number?", "other: number",
        "state: string, other: string",
    ] {
        for fields in ["activities: Item[], linked: bool", "activities: string[]",
                       "activities: string", "linked: string, activities: Item[]",
                       "frequentPushesEnabled: bool"] {
            let code = format!("type Item = {{ {member} }}\ntype M = {{ {fields} }}\ncomponent A\n  resource live = exactActivities() as shape M\n  view\n    text \"m\"\n");
            let mut p = compile(&code);
            shape("activities", &p, activities::shape(&p));
            for ty in &mut p.types {
                if ty.kind == exact_plan::TypeKind::Option { ty.elem = None; }
            }
            if member.contains('?') { shape("activities", &p, activities::shape(&p)); }
        }
    }
    for s in [RELEASE, REFRESH] {
        let p = compile(s);
        shape("activities", &p, activities::shape(&p));
    }
}
