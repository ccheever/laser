fn name(dst: &mut Vec<u8>, s: &str) {
    dst.push(s.len().try_into().unwrap());
    dst.extend_from_slice(s.as_bytes());
}

// The build script supplies declaration order. K resolves every spelling,
// builds the descriptor program and must match the library it will link.
pub(super) fn write_check_code(
    w: &mut String,
    enums: &[(String, Vec<String>)],
    tables: &[&str],
    opcodes: &[super::Opcode],
) {
    let mut schema = vec![tables.len().try_into().unwrap()];
    for table in tables {
        name(&mut schema, table);
    }
    schema.push(enums.len().try_into().unwrap());
    for (key, entries) in enums {
        name(&mut schema, key);
        schema.extend(u16::try_from(entries.len()).unwrap().to_le_bytes());
    }
    schema.push(opcodes.len().try_into().unwrap());
    for op in opcodes {
        schema.push((op.format_extension.as_deref() == Some("resource_pages")) as u8);
        schema.push(op.operands.len().try_into().unwrap());
        for operand in &op.operands {
            name(&mut schema, operand);
        }
    }
    let expected = include_bytes!(concat!(env!("PLAN_CODE_LIB"), "/layout.bin"));
    let mut dst = vec![0; expected.len()];
    let n = plan_code_k::plan_write_check_code(&schema, &mut dst).unwrap();
    assert_ne!(n, 0);
    assert_eq!(&dst[..n as usize], expected);
    w.push_str(include_str!("validate.inc"));
}
