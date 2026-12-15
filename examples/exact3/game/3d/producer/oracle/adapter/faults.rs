#[cfg(all(debug_assertions, not(exact_baked_shaders)))]
pub(crate) fn apply_shader_faults(faults:u64,text:&mut String){
    let mut dst=vec![0;text.len()*2+2048];
    let mut work=vec![0;dst.len()];
    let q=g3_native::g3_solids_fault_text(faults,text.as_bytes(),false,&mut dst,&mut work).unwrap();
    assert_eq!(q.status,0,"the seed {} finds its line",q.detail);
    dst.truncate(q.detail as usize);
    *text=String::from_utf8(dst).unwrap();
}
