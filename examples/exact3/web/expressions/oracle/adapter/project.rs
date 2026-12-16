pub(super) fn project_record(mut fields: Vec<Entry>, next: Option<&Instruction>) -> Checked<Entry> {
    let known = fields.iter().map(|f| u8::from(f.value.is_some())).collect::<Vec<_>>();
    let field = next.is_some_and(|op| op.op == Opcode::Field);
    let index = next.map_or(0, |op| op.args[0] as u32);
    match dataset_k::web_dataset_project(field, index, &known).unwrap() {
        -4 => Err("data attributes need a direct field read from a constructed record".into()),
        -5 => Err("construct only the selected field for a data attribute, or make the other fields constant".into()),
        i => Ok(fields.swap_remove(usize::try_from(i).unwrap())),
    }
}
