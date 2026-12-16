#[cfg(not(adapted))]
use contract_syntax::TypeExpr;
#[cfg(not(adapted))]
use std::collections::BTreeSet;
use std::os::unix::ffi::OsStrExt;
include!("domain_inputs.rs");
include!("slot_sources.rs");

fn projected(slots: &IdSlots) -> BTreeMap<u32, Vec<String>> {
    #[cfg(not(adapted))]
    {
        slots.0.clone()
    }
    #[cfg(adapted)]
    {
        let mut answer = BTreeMap::new();
        for row in slots.rows.chunks_exact(4) {
            if row[1] == 1 {
                assert!(answer.insert(row[0], Vec::new()).is_none());
            } else {
                let start = row[2] as usize;
                let end = start + row[3] as usize;
                answer.get_mut(&row[0]).unwrap().push(
                    std::str::from_utf8(&slots.text[start..end])
                        .unwrap()
                        .to_owned(),
                );
            }
        }
        answer
    }
}

fn slots_case(name: &str, source: &str, variant: u32) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.contract");
    std::fs::write(&path, source).unwrap();
    let path = path.canonicalize().unwrap();
    let (mut plan, map) = contract::compile_path_mapped(&path).unwrap();
    let mut files = SourceFiles::new();
    if variant != 3 {
        files.insert(path, (source, contract_syntax::parse(source).unwrap()));
    }
    if variant == 1 {
        plan.slots[0].late = true;
    }
    if variant == 2 {
        plan.slots[0].persist = true;
    }
    let str_id = plan.strings.iter().count() as u32;
    plan.strings.push("save");
    let mut checks = Vec::new();
    for (op, arg) in [
        (Opcode::Str, str_id),
        (Opcode::LoadSlot, 0),
        (Opcode::LoadSlot, 99),
    ] {
        let offset = plan.code.len() as u32;
        plan.code.to_mut().push(op as u8);
        plan.code.to_mut().extend(arg.to_le_bytes());
        plan.code.to_mut().push(Opcode::Return as u8);
        checks.push(Code { offset, len: 6 });
    }
    checks.push(Code { offset: 0, len: 0 });
    let compiled = Compiled {
        plan: &plan,
        map: &map,
    };
    let domain = IdSlots::new(&compiled, &files);
    let inputs = DomainInputs::read(&compiled, &files, |p| p.file_name().unwrap().as_bytes());
    let derives: Vec<_> = plan
        .derives
        .iter()
        .flat_map(|r| {
            [
                r.body.offset,
                r.body.len,
                r.owner.map_or(u32::MAX, |x| x.0),
                u32::from(r.unsettled),
                r.ty.0,
            ]
        })
        .collect();
    let mut answers = Vec::new();
    for code in checks {
        let decoded = compiled.value_instruction(code);
        let (op, arg, text) = match decoded {
            Some(ins) if ins.op == Opcode::Str => (
                ins.op as u32,
                ins.args[0] as u32,
                plan.str(StrId(ins.args[0] as u32)),
            ),
            Some(ins) => (ins.op as u32, ins.args[0] as u32, ""),
            None => (u32::MAX, 0, ""),
        };
        for id in ["one", "other", "save"] {
            answers.push((op, arg, text, id, compiled.id_excludes(code, id, &domain)));
        }
    }
    println!(
        "{}",
        serde_json::json!([
            "domain",
            name,
            variant,
            inputs.slots,
            inputs.writes,
            inputs.states,
            inputs.strings,
            derives,
            inputs.text,
            &*plan.code,
            projected(&domain),
            answers
        ])
    );
}

fn domain_cases() {
    for (name, source, _) in slot_sources() {
        slots_case(name, &source, 0);
        if name == "immutable state" {
            for variant in 1..=3 {
                slots_case(name, &source, variant);
            }
        }
    }
}
