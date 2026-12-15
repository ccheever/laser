pub(crate) fn command(p:&Plan,bit:u32)->bool {
    exact_core_plan::any_command(p,|name,argc|ffi::cl_command(name.as_bytes(),argc).unwrap()&bit!=0)
}
pub(crate) fn paints(p:&Plan)->(u32,Vec<exact_plan::BindingsId>) {
    let q=layers(p);
    let mut ids=vec![0;p.bindings.len()];
    let result=ffi::cl_layers(&q.a,&q.text,&mut ids).unwrap();
    let end=(result>>32) as usize;
    (result as u32,ids[..end].iter().copied().map(exact_plan::BindingsId).collect())
}
pub(crate) fn clipboard(p:&Plan,value:&serde_json::Value)->Result<bool,String>{
    let mut counts=Vec::new();
    let required=exact_core_plan::clipboard_writer_required(p);
    exact_core_plan::any_command(p,|name,argc|{
        if exact_core_plan::clipboard_command(p,name){counts.push(u32::try_from(argc).unwrap_or(u32::MAX));}
        false
    });
    let bytes=serde_json::to_vec(value).unwrap();
    match ffi::cl_clipboard_writer(required,&counts,&bytes).unwrap(){
        0=>Ok(false),
        1=>Ok(true),
        2=>Err("copyText takes one text argument".into()),
        3=>Err("copyText(text) requires the clipboard.write grant in app.json".into()),
        _=>panic!("invalid serialized manifest")
    }
}
pub(crate) fn clipboard_link(p:&Plan)->&'static str{
    let module=p.modules.iter().any(|row|exact_core_plan::clipboard_module(p,row));
    let named=p.strings.iter().any(|name|name=="copyText");
    let shadowed=p.module_named("copyText").is_some();
    let mut counts=Vec::new();
    exact_core_plan::any_command(p,|name,argc|{
        if name=="copyText"{counts.push(u32::try_from(argc).unwrap_or(u32::MAX))}
        false
    });
    match ffi::cl_clipboard_link(module,named,shadowed,&counts).unwrap(){
        0=>"None",
        1=>"Some(exact_core_plan::admit_clipboard::<false>)",
        2=>"Some(exact_core_plan::admit_clipboard::<true>)",
        _=>unreachable!(),
    }
}
