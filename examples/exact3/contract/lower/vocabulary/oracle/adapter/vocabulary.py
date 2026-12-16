from pathlib import Path

def bypass(text,replace):
    for name,arg in [('accepts','prop as u32'),('default','row.bit() as u32'),
                     ('style_longhand','id.bit() as u32'),('screen_lock_note','name.as_bytes()'),
                     ('tag_note','name.as_bytes()'),('open_set','name.as_bytes(),crate::native::is_module_tag(name)')]:
        text=replace(text,'fn '+name+'(',f'schema_field(|dst| crate::cl_ffi::cl_vocab_{name}({arg},dst).unwrap())')
    text=text.replace('pub use exact_kernel_style::detents::{detent_out_of_order, detent_word};','')
    methods={
        'shorthand_rows':'schema_rows(name)',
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
        row.bit() as u32,u32::try_from(entries.len()).unwrap(),dst).unwrap()) {
        let (host,rest)=wire.split_once('\0').unwrap();
        let (scope,tail)=rest.split_once('\0').unwrap();
        entries.push(StyleHost{host,on:(!scope.is_empty()).then_some(scope),none:tail.as_bytes()[0]!=0,why:&tail[1..]});
    }
    entries''',
        'refusal':'''let span=Span::default();
    let tag=crate::lint::unknown_tag(name,span);
    let mut payload=vec![0;name.len()+4];
    let mut fields=[0;4];
    assert!(crate::cl_ffi::cl_vocab_hint_request(name.as_bytes(),&mut payload,&mut fields).unwrap());
    let request=std::str::from_utf8(&payload[..fields[1] as usize]).unwrap();
    let (target,key)=request.split_at(fields[0] as usize);
    let attr=crate::lint::unknown_attr(target,&Attr{
        name:key.into(),value:Expr::Bool(fields[2]!=0,span),span,written:fields[3]!=0,
    });
    let mut bytes=vec![0;tag.id.len()+tag.message.len()+attr.id.len()+attr.message.len()];
    vocabulary_result(name.len()+bytes.len()+64,|dst|
        crate::cl_ffi::cl_vocab_hints(name.as_bytes(),tag.id.as_bytes(),tag.message.as_bytes(),
        attr.id.as_bytes(),attr.message.as_bytes(),&[span.source_id,span.line,span.col,span.end_col,0],&mut bytes,dst).unwrap()).unwrap()''',
    }
    for name,body in methods.items():
        text=replace(text,'fn '+name+'(',body)
    return text+Path(__file__).with_suffix('.rs').read_text()

def constants(text,read):
    import json
    def quote(value): return json.dumps(value,ensure_ascii=False)
    def fields(name,n):
        items=read('tables.lsrk','CL_VOCAB_'+name).split('\0')
        assert not items.pop() and len(items)%n==0
        return zip(*[iter(items)]*n)
    def publish(name,value):
        nonlocal text
        start=text.index('=',text.index('pub const '+name+':'))+1
        end=text.index('\n];',start)+2 if value.endswith(']') else text.index(';\n',start)
        text=text[:start]+' '+value+text[end:]
    for name in ('TAG_NOTES','CONTEXTUAL'):
        rows=['('+quote(k)+','+quote(v)+')' for k,v in fields(name,2)]
        publish(name,'&['+',\n'.join(rows)+']')
    for name in ('BUTTON_DEFAULT_NOTE','BOX_TRANSFORM_REFUSAL','DATA_NOTE','MODULE_NOTE'):
        publish(name,quote(read('tables.lsrk','CL_VOCAB_'+name)))
    columns=['name','accepts','only','note']
    attrs=['CompileAttr{'+','.join(k+':'+quote(value) for k,value in zip(columns,row))+'}'
           for row in fields('COMPILE_ATTRS',4)]
    publish('COMPILE_ATTRS','&['+',\n'.join(attrs)+']')
    # Enum spellings are required by Rust const evaluation.
    variants=dict(zip([320,321,322,323,329,330,331],'Text Html Type Data Pictures Files Names'.split()))
    transfer=['('+quote(name)+',PropId::Transfer'+variants[int(i)]+')'
              for i,name in fields('TRANSFER_FIELDS',2)]
    publish('TRANSFER_FIELDS','['+','.join(transfer)+']')
    return text
