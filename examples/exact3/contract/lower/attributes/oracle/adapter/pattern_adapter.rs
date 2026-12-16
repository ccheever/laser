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
            b's' => load(l, asm, scope, locals)?,
            b'g' => {
                expr::compile(l, asm, gate.unwrap(), scope, locals)?;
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
            b'Z' => crate::tagged_enums::emit_zero(l, asm, ty)?,
            _ => {
                let operand=match op {
                    b'v'|b'l'=>l.b.str(string.next().unwrap()).0,
                    b'P'|b'D'|b'r'=>l.resources[index].0,
                    b'M'|b'R'|b'm'=>l.mutations[index].0,
                    b'S'=>l.mutation_slots[index].0,
                    b'i'=>u32::from(field),
                    _=>0,
                };
                let mut bytes=[0;5];
                let n=cl_ffi::cl_match_leaf(*op,operand,&mut bytes).unwrap();
                assert!(n>0 && n as usize<=bytes.len());
                asm.attribute_append(&bytes[..n as usize]);
            }
        }
    }
    Ok(())
}
