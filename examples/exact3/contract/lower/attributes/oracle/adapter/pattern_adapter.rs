#[allow(clippy::too_many_arguments)]
fn play(
    l: &mut Lowerer<'_>,
    asm: &mut Asm,
    program: &[u8],
    index: usize,
    gate: Option<&Expr>,
    strings: &[String],
    field: u16,
    ty: &Ty,
    scope: &Scope,
    locals: &mut u16,
    load: &mut dyn FnMut(&mut Lowerer<'_>, &mut Asm, &Scope, &mut u16) -> Result<(), LowerError>,
) -> Result<(), LowerError> {
    let mut labels = [None; 6];
    let mut string = strings.iter();
    for op in program {
        let mut label = |i: usize| *labels[i].get_or_insert_with(|| asm.label());
        match op {
            b'T' => {
                asm.bool(true);
            }
            b'F' => {
                asm.bool(false);
            }
            b'!' => {
                asm.simple(Opcode::Not);
            }
            b'=' => {
                asm.simple(Opcode::Eq);
            }
            b's' => load(l, asm, scope, locals)?,
            b'v' | b'l' => {
                asm.str(l.b.str(string.next().unwrap()));
            }
            b'z' => {
                asm.field(0);
            }
            b'g' => {
                expr::compile(l, asm, gate.unwrap(), scope, locals)?;
            }
            b'P' => {
                asm.pending_resource(l.resources[index]);
            }
            b'D' => {
                asm.failed_resource(l.resources[index]);
            }
            b'M' => {
                asm.pending_mutation(l.mutations[index]);
            }
            b'R' => {
                asm.failed_mutation(l.mutations[index]);
            }
            b'S' => {
                asm.load_slot(l.mutation_slots[index]);
            }
            b'-' => {
                asm.simple(Opcode::Pop);
            }
            b'?' => {
                let id = label(0);
                asm.jump_if_false(id);
            }
            b':' => {
                let id = label(2);
                asm.jump_if_false(id);
            }
            b'~' => {
                let id = label(4);
                asm.jump_if_none(id);
            }
            b'1' | b'3' | b'5' => {
                let id = label((op - b'0') as usize);
                asm.jump(id);
            }
            b'a'..=b'f' => {
                let id = label((op - b'a') as usize);
                asm.place(id);
            }
            b'U' => {
                asm.simple(Opcode::Unwrap);
            }
            b'Z' => crate::tagged_enums::emit_zero(l, asm, ty)?,
            b'i' => {
                asm.field(field);
            }
            b'r' => {
                asm.failure_resource(l.resources[index]);
            }
            b'm' => {
                asm.failure_mutation(l.mutations[index]);
            }
            _ => panic!("invalid K assembly request"),
        }
    }
    Ok(())
}
