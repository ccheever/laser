fn specialize(
    plan: &mut exact_plan::Plan,
    code: Code,
    strings: &mut BTreeMap<StrId, StrId>,
) -> Option<Code> {
    use crate::windows_k as k;
    let mut ops = Vec::new();
    for op in exact_plan::bytecode::instructions(plan.code(code)) {
        let op = op.expect("compiled style bytecode");
        ops.extend([op.pc as u32, op.op as u32, op.args[0] as u32]);
    }
    let n = ops.len() / 3;
    let mut marks = vec![0; n];
    assert_eq!(k::web_grouped_operands(&ops, &mut marks).unwrap(), 0);
    let mut values = vec![0; 2 * n];
    for (i, mark) in marks.into_iter().enumerate() {
        if mark != 2 {
            continue;
        }
        let id = StrId(ops[3 * i + 2]);
        let mut text = [0; 256];
        let mut bits = [0; 2];
        let size = k::web_grouped_metric(plan.str(id).as_bytes(), &mut bits, &mut text).unwrap();
        let css = std::str::from_utf8(&text[..usize::try_from(size).unwrap()]).unwrap();
        if bits[0] >= 2 && !(bits[0] == 3 && n == 2) {
            let value = strings.entry(id).or_insert_with(|| {
                let number = plan.strings.len() as u32;
                plan.strings.push(css_length(css));
                StrId(number)
            });
            bits[1] = value.0 as u64;
        }
        values[2 * i..2 * i + 2].copy_from_slice(&bits);
    }
    let mut draft = vec![0; code.len as usize + 4 * n];
    let len = k::web_grouped_neutral(plan.code(code), &ops, &values, &mut draft).unwrap();
    k::observed("neutral");
    if len == 0 {
        return Some(code);
    }
    if len == -2 {
        return None;
    }
    let len = u32::try_from(len).unwrap();
    let offset = plan.code.len() as u32;
    plan.code.to_mut().extend_from_slice(&draft[..len as usize]);
    Some(Code { offset, len })
}

fn result_operands(
    ops: &[exact_plan::bytecode::Instruction],
) -> Vec<&exact_plan::bytecode::Instruction> {
    let words: Vec<_> = ops
        .iter()
        .flat_map(|op| [op.pc as u32, op.op as u32, op.args[0] as u32])
        .collect();
    let mut marks = vec![0; ops.len()];
    assert_eq!(
        crate::windows_k::web_grouped_operands(&words, &mut marks).unwrap(),
        0
    );
    ops.iter()
        .enumerate()
        .rev()
        .filter_map(|(i, op)| {
            (marks.get(i + 1) == Some(&1)
                && !matches!(op.op, Opcode::Return | Opcode::Jump | Opcode::DropLocal))
            .then_some(op)
        })
        .collect()
}
