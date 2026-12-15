from pathlib import Path

def bypass(text,replace):
    for name,arg in [('accepts','prop as u32'),('default','row.bit() as u32'),
                     ('style_longhand','id.bit() as u32'),('screen_lock_note','name.as_bytes()'),
                     ('tag_note','name.as_bytes()'),('open_set','name.as_bytes(),crate::native::is_module_tag(name)')]:
        text=replace(text,'fn '+name+'(',f'schema_field(|dst| crate::cl_ffi::cl_vocab_{name}({arg},dst).unwrap())')
    methods={
        'codec':'vocabulary_result(256,|dst| crate::cl_ffi::cl_vocab_codec(row.bit() as u32,dst).unwrap()).unwrap()',
        'takes_roles':'crate::cl_ffi::cl_vocab_takes_roles(row.bit() as u32).unwrap()',
        'color_roles':'''let names=|css| schema_list(|dst| crate::cl_ffi::cl_vocab_color_roles(css,dst).unwrap());
    (names(false),names(true))''',
        'authored_names':'schema_list(|dst| crate::cl_ffi::cl_vocab_authored_names(row.bit() as u32,dst).unwrap())',
        'transition_properties':'schema_list(|dst| crate::cl_ffi::cl_vocab_transition_properties(dst).unwrap())',
        'collection_edge_refusal':'''vocabulary_result(8192+event.len(),|dst|
        crate::cl_ffi::cl_vocab_collection_edge_refusal(event.as_bytes(),dst).unwrap()).unwrap()''',
        'style_hosts':r'''let mut entries=Vec::new();
    while let Some(wire)=schema_field(|dst| crate::cl_ffi::cl_vocab_style_hosts(
        row.bit() as u32,entries.len() as u32,dst).unwrap()) {
        let (host,rest)=wire.split_once('\0').unwrap();
        let (scope,tail)=rest.split_once('\0').unwrap();
        entries.push(StyleHost{host,on:(!scope.is_empty()).then_some(scope),none:tail.as_bytes()[0]!=0,why:&tail[1..]});
    }
    entries''',
        'refusal':'''let span=Span::default();
    let tag=crate::lint::unknown_tag(name,span).message;
    let attr=crate::lint::unknown_attr("view",&Attr{
        name:name.into(),value:Expr::Bool(true,span),span,written:true,
    }).message;
    vocabulary_result(name.len()+tag.len()+attr.len()+64,|dst|
        crate::cl_ffi::cl_vocab_refusal(name.as_bytes(),tag.as_bytes(),attr.as_bytes(),dst).unwrap()).unwrap()''',
    }
    for name,body in methods.items():
        text=replace(text,'fn '+name+'(',body)
    return text+Path(__file__).with_suffix('.rs').read_text()
