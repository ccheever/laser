fn value_instruction(&self, expr: exact_plan::Code) -> Option<exact_plan::bytecode::Instruction> {
    let mut row = [0; 6];
    k::ses_edit_value(
        &edit_derives(self.plan),
        &self.plan.code,
        self.plan.code(expr),
        &mut row,
    )
    .unwrap()
    .then(|| exact_plan::bytecode::Instruction {
        pc: row[0].try_into().unwrap(),
        op: Opcode::from_wire(row[1].try_into().unwrap()).unwrap(),
        args: [row[2], row[3], row[4]],
        number: f64::from_bits(row[5]),
    })
}
