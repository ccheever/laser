"""Replace function bodies only. Keep test modules and Rust signatures intact."""
def body(code, name, replacement):
    index=code.index('fn '+name)
    start=code.index('{',index)
    end=code.index('\n}',start)
    return code[:start+1]+'\n'+replacement+code[end:]


def publication(code):
    code=body(code,'header_flags', '''
    let declaration=site.declaration;
    let section=declaration!=exact_core_plan::lists::VIEW &&
        exact_core_plan::Site::section_header(plan,exact_plan::NodesId(declaration));
    fields_bindings::ce_header_flags(SELECT,row.layout.map_or(0, |l| l.appearance as u32),declaration,section).unwrap()''')
    code=body(code,'editor_flags', '''
    let tag=row.properties.owned(StringProperty::SemanticTag).unwrap().unwrap_or_default();
    fields_bindings::ce_editor_flags(tag.as_bytes(),row.layout.map_or(0, |l| l.appearance as u32),cfg!(exact_host_appkit)).unwrap()''')
    code=body(code,'sort_removals', '''
    let mut order=Order(Vec::new());
    exact_scene::each_side(&mut order);
    let (mut tables,mut keys):(Vec<_>,Vec<_>)=removals.iter().map(|r|(r.table,r.key)).unzip();
    assert_eq!(fields_bindings::ce_sort_removals(&order.0,&mut tables,&mut keys).unwrap(),0);
    for ((r,t),k) in removals.iter_mut().zip(tables).zip(keys) {
        *r=exact_scene::Removal::new(k,t);
    }''')
    split='''
    use exact_core::scene_delta::columns::Value;
    let held=row.properties.carried();
    let split=match held.as_ref().and_then(|s|s.get(PropId::NavigationSplit as u16)) {
        Some(Value::Str(s))=>s.try_string().unwrap(), _=>String::new()
    };
'''
    code=body(code,'is_split_placeholder',split+'''
    fields_bindings::ce_is_split_placeholder(split.as_bytes()).unwrap()''')
    code=body(code,'navigates',split+'''
    fields_bindings::ce_navigates(row.properties.string(StringProperty::NavigationKey).is_some(),
        row.properties.string(StringProperty::NavigationBack).is_some(),split.as_bytes()).unwrap()''')
    return code


def carried(code):
    code=body(code,'button_policy', '''
    use exact_core::scene_delta::columns::Value;
    use exact_core_plan::vocab::PropId;
    let set=properties.carried();
    let style=match set.as_ref().and_then(|s|s.get(PropId::ButtonStyle as u16)) {
        Some(Value::Str(s))=>Some(s.try_string().unwrap()),_=>None
    };
    fields_bindings::ce_button_policy(style.is_some(),style.as_deref().unwrap_or("").as_bytes(),
        properties.flag(PropId::Disabled as u16).unwrap_or(false)).unwrap()''')
    code=body(code,'markdown_text', '''
    let mut scratch=vec![0;4*(text.len()*160+4096)];
    let mut bytes=vec![0;text.len()*16+256];
    loop {
        let n=fields_bindings::ce_markdown_text(text.as_bytes(),&mut scratch,&mut bytes).unwrap();
        if n>=0 { bytes.truncate(n as usize); return String::from_utf8(bytes).unwrap(); }
        assert_eq!(n,-1);
        scratch.resize(scratch.len()*2,0);
        bytes.resize(bytes.len()*2,0);
    }''')
    for name,field,var in [('image_is_lazy','Loading','props'),('markdown(','Markup','properties')]:
        code=body(code,name,'''
    use exact_core::scene_delta::columns::Value;
    let set='''+var+'''.carried();
    let s=match set.as_ref().and_then(|s|s.get(exact_schema::PropId::'''+field+''' as u16)) {
        Some(Value::Str(s))=>s.try_string().unwrap_or_default(), _=>String::new()
    };
    fields_bindings::ce_'''+name.rstrip('(')+'''(s.as_bytes()).unwrap()''')
    code=body(code,'image_edges', '''
    use exact_core::scene_delta::columns::Value;
    let held=row.properties.carried();
    let s=match held.as_ref().and_then(|set|set.get(exact_schema::PropId::SafeAreaExtend as u16)) {
        Some(Value::Str(s))=>s.try_string()?, _=>String::new()
    };
    Ok(fields_bindings::ce_image_edges(row.layout.is_some_and(|l|l.direction==exact_core_plan::Direction::Rtl),s.as_bytes()).unwrap())''')
    code=body(code,'progress_valued_state', '''
    use exact_core::scene_delta::columns::Value;
    let value=props.owned(exact_core::scene_delta::StringProperty::Value)?;
    let held=props.carried();
    let max=match held.as_ref().and_then(|set|set.get(exact_schema::PropId::Max as u16)) {
        Some(Value::Str(s))=>s.try_string().unwrap_or_default(), _=>String::new()
    };
    let n=fields_bindings::ce_progress_valued_state(value.is_some(),value.as_deref().unwrap_or("").as_bytes(),max.as_bytes()).unwrap();
    Ok(u32::try_from(n).ok())''')
    return code
