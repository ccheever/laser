    let mut opcodes = [0u64; Opcode::ALL.len()];
    let mut calls = [0u64; Stdlib::ALL.len()];
    p.each_code(&mut |body| {
        scan.walk(p.code(body), |i| {
            let call = i.function.map_or(u32::MAX, |f| f as u32);
            assert_eq!(adm::cp_admission_instruction(i.op as u32, call, &mut opcodes, &mut calls).unwrap(), 0);
            if i.op == Opcode::Command {
                let name = p.str(i.string.unwrap());
                let copy = i.second == 1 && admits_clipboard(ClipboardSite::Command(name));
                match adm::cp_admission_command(name.as_bytes(), SELECT, i.second, copy, writer, controls(),
                    native_tables::uikit_scene(host, links.style_column)).unwrap() {
                    0 => (),
                    1 => mapped(format!("command.{name}"), 1),
                    2 => mapped("command.copyText".into(), 1),
                    3 => mapped("command.openURL.reply".into(), 1),
                    _ => unreachable!(),
                }
            }
            if DATA && i.op == Opcode::StoreSlot && mutation_slots.contains(&SlotsId(i.operand as u32)) {
                mapped("mutations.assigned".into(), 1);
            }
            if i.op == Opcode::Send {
                let (true, Some(sources)) = (DATA, sources.as_ref()) else {
                    mapped("resources.unlinked".into(), 1);
                    return;
                };
                let name = i.string.unwrap();
                let kind = sources.kind(p.str(name));
                let m = p.mutations.get(i.operand as usize);
                let signature = p.sources.iter().find(|s| Some(s.name) == i.string);
                let flags = adm::cp_admission_send(kind.as_bytes(), i.operand, i.third, name.0, SELECT,
                    signature.map_or(0, |s| s.params.len), signature.is_some(),
                    signature.zip(m).is_some_and(|(s, row)| s.ty == row.ty),
                    m.is_some_and(|row| row.then.is_some()),
                    m.is_some_and(|row| row.mode == exact_plan::MutationMode::Queue),
                    links.data.is_some_and(|d| d.sends), links.data.is_some_and(|d| d.calls),
                    links.data.is_some_and(|d| d.schedule)).unwrap();
                for (bit, key) in ["send.operand-range", "send.signature", "send.scheduled",
                    "send.unlinked", "send.call-unlinked", "send.schedule-unlinked"].into_iter().enumerate() {
                    if flags & (1 << bit) != 0 { mapped(key.into(), 1); }
                }
                for prefix in ["send", "completion"] {
                    let key = format!("{prefix}.{kind}");
                    if flags & 64 != 0 { site(AdmissionSite::Send(name), &key); }
                    mapped(key, 1);
                }
            }
        });
    });
