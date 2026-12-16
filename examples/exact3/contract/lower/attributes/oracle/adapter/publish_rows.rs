
fn publish_rows(bindings:&mut Vec<BindingsRow>,kind:u32,ids:&[u32],code:Code,written:bool) {
    let mut dst=vec![0;ids.len().checked_mul(5).unwrap()];
    let count=cl_ffi::cl_attrs_publish(kind,ids,code.offset,code.len,written,&mut dst).unwrap();
    assert_eq!(count as usize,ids.len());
    for r in dst.chunks_exact(5) {
        bindings.push(BindingsRow {
            kind:[exact_plan::BindingKind::Prop,exact_plan::BindingKind::Style][r[0] as usize],
            id:u16::try_from(r[1]).unwrap(),
            expr:Code{offset:r[2],len:r[3]},
            written:r[4]!=0,
        });
    }
}
