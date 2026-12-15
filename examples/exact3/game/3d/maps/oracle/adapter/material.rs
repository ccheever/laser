fn material_text(text:&mut String) {
    let model = crate::text::shader!("model.wgsl");
    let sampling = crate::text::shader!("model_sampling.wgsl");
    let mut a=vec![0;text.len()*2+4096];
    let mut c=vec![0;a.len()];
    let mut dst=vec![0;a.len()*3+model.len()+sampling.len()];
    let n=g3_native::g3_model_draw_text(
        text.as_bytes(),model.as_bytes(),sampling.as_bytes(),&mut dst,&mut a,&mut c,
    ).unwrap();
    assert_ne!(n,u32::MAX);
    dst.truncate(n as usize);
    *text=String::from_utf8(dst).unwrap();
}
