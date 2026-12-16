
fn publish_rows(pool:&[u8],bindings:&mut Vec<BindingsRow>,kind:u32,ids:&[u32],code:Code,written:bool) {
    let mut dst=vec![0;ids.len().checked_mul(5).unwrap()];
    let count=cl_ffi::cl_attrs_publish(kind,ids,code.offset,code.len,written,&mut dst).unwrap();
    assert_eq!(count as usize,ids.len());
    admit_rows(pool, bindings, &mut dst);
}

fn admit_rows(pool:&[u8], bindings:&mut Vec<BindingsRow>, dst:&mut [u32]) {
    let count=cl_ffi::cl_attrs_admit(pool,dst).unwrap();
    assert_eq!(count as usize,dst.len()/5);
    for r in dst.chunks_exact(5) {
        bindings.push(BindingsRow {
            kind:[exact_plan::BindingKind::Prop,exact_plan::BindingKind::Style][r[0] as usize],
            id:u16::try_from(r[1]).unwrap(),
            expr:Code{offset:r[2],len:r[3]},
            written:r[4]!=0,
        });
    }
}

fn attribute_fragment(asm:&mut Asm,program:&[u8],local:u32,nl:u32,empty:u32) {
    let mut dst=[0;23];
    let n=cl_ffi::cl_attrs_fragment(program,asm.position(),local,nl,empty,&mut dst).unwrap();
    assert!(n>0 && n as usize<=dst.len());
    asm.attribute_append(&dst[..n as usize]);
}
