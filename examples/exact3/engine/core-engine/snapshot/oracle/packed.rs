// A native Step retains a handler pointer, not an opcode. Recover the
// source tag from the Rust PC and verify its handler before serializing.
fn packed_steps(bytes: &[u8], steps: &[exact_core_eval::Step]) -> Vec<u32> {
    use exact_plan::{Opcode, Stdlib};
    let mut result = Vec::new();
    for step in steps {
        let pc = step.pc;
        let op = Opcode::from_wire(bytes[pc]).unwrap();
        let mut dispatch = bytes[pc] as u32;
        let handler = if op == Opcode::Call {
            dispatch |= (bytes[pc + 1] as u32) << 8;
            exact_core_eval::calls::handler(Stdlib::from_wire(bytes[pc + 1]).unwrap())
        } else {
            exact_core_eval::handler(op)
        }
        .unwrap();
        assert!(std::ptr::fn_addr_eq(handler, step.run));
        result.extend([
            dispatch,
            pc as u32,
            step.operand as u32,
            (step.operand >> 32) as u32,
        ]);
    }
    result
}
