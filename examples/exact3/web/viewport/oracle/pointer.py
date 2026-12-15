def pointer(code,read,swapped,capture):
    data=read('pointer.rs')
    import re
    if not capture:
        data=re.sub(r', \|\| (?:Ok\(reference_subscriber.*?\)\)|\{.*?\n        \})(?=\)\.unwrap)', '', data, flags=re.S)
    code=swapped(code,'subscriber',capture)
    code=swapped(code,'field',False)
    for name in ['style_rules','hide']:
        code=swapped(code,name,capture,'    ')
    a=code.index('            .map(|row| {')
    b=code.index('            .collect::<Vec<_>>();',a)
    code=code[:a]+'''            .map(|row|field_for(plan,row,true))
'''+code[b:]
    a=code.index('        let mut instructions =')
    b=code.index('        let steps = lower_eval',a)
    code=code[:a]+read('accept.rs')+code[b:]
    if not capture:
        code=code.replace('    resources: [Vec<Option<Value>>; 3],','')
        a=code.index('        let resources = POINTERS.map')
        b=code.index('        Self {',a)
        code=code[:a]+code[b:].replace('            resources,','',1)
        a=code.index('        struct PointerScope')
        b=code.index('        let bytes=self.plan.code')
        code=code[:a]+code[b:]
        a=code.index('        let steps = lower_eval')
        b=code.index('pub(crate) fn lower',a)
        code=code[:a]+read('evaluate.rs')+code[b:]
        code=code.replace('use exact_plan_analysis::{viewport::Pointer, viewport_reads::Reads};','use exact_plan_analysis::viewport::Pointer; use crate::vp::Reads;')
        a=code.index('            if binding.kind != BindingKind::Style')
        b=code.index('            let Some(values) =',a)
        code=code[:a]+"""
            let Some(style)=StyleId::from_bit(binding.id as u32) else {continue};
            let f=flags(&[binding.kind==BindingKind::Style,binding.written,
                styles::STYLES.iter().any(|(id,..)|*id==style),
                style==StyleId::TextColor,!plan.axes.is_empty()]);
            if !k::web_viewport_style_candidate(f).unwrap(){continue}
"""+code[b:]
        code=code.replace('            if fine != coarse || fine != none {\n                sheet.style_rules(site, [fine, coarse, none]);',
            '            let start=sheet.css.len();\n            sheet.style_rules(site,[fine,coarse,none]);\n            if sheet.css.len()!=start {')
    a=code.index('    let mut visibility =')
    b=code.index('    let [baked, ..]',a)
    if capture:
        check=code[a:code.index('    for (site, hidden)',a)].replace('&view','plan').replace('&inputs','inputs').replace('&sheet','sheet')
        check+='''
    for (i,&state) in mount.iter().enumerate() {
        let expected=visibility.iter().find(|v|v.0==i).map_or(0,|v|if v.1.is_some(){2}else{1});
        assert_eq!(state,expected);
    }
    for (i,&bits) in hidden.iter().enumerate(){
        assert_eq!(bits,hidden_sites.get(&(i as u32)).map_or(0,|h|flags(h)));
    }
'''
        data=data.replace('// CHECK_VISIBILITY',check)
    code=code[:a]+'    let visibility=visibility_plan(&view,&inputs,&mut sheet);\n'+code[b:]
    if not capture:
        code=swapped(code,'passive',False)
        code=swapped(code,'mount_visible_arms',False)
        code=code[:code.index('#[derive(Default)]')]+read('sheet.rs')+code[code.index("struct Inputs"):]
        code=code.replace('sheet.bindings.insert(id.0)','add(&mut sheet.bindings,id.0.into())')
        code=code.replace('sheet.styles.insert((site, style))','add(&mut sheet.styles,pair(site,style))')
        data=data.replace('self.nodes.insert(site)','add(&mut self.nodes,site.into())')
        a=code.index('                applied.ok()?;')
        b=code.index('            };',a)
        code=code[:a]+"""
                let f=flags(&[applied.is_ok(),!names.is_empty(),styles::root_value(&patch),styles::paired_shadow(&patch)]);
                let text=styles::declaration(&patch,style,&view).ok()?;
                let len=k::web_viewport_style(f,text.as_bytes()).unwrap();
                Some(text[..usize::try_from(len).ok()?].to_owned())
"""+code[b:]
        a=code.index('    for (id, value) in baked')
        b=code.index('\n}',a)+2
        code=code[:a]+read('bake.rs')+code[b:]
        data+=read('choices.rs')
        code=code.replace('derives: [Vec<Option<Value>>; 3],','derives: DeriveStore,')
        code=code.replace('derives: std::array::from_fn(|_| Vec::new()),','derives: DeriveStore::new(plan.derives.len()),')
        code=code.replace('fn read(&self, code: Code) -> Option<Choices>', 'fn read_encoded(&self, code: Code) -> Option<[Vec<u8>;3]>')
        code=re.sub(r'let derives=self.derives\[0\].*?;', 'let derives=self.derives.ready.as_slice();',code)
        a=code.index('    for row in &plan.derives {')
        b=code.index('    let mut replacements',a)
        code=code[:a]+"""
    for (id,row) in plan.derives.iter().enumerate() {
        let choices=row.owner.is_none().then(||inputs.read_encoded(row.body)).flatten();
        inputs.derives.push(id,choices);
    }
"""+code[b:]
        code=code.replace('let [baked, ..] = inputs.derives;', 'let baked=(0..plan.derives.len()).map(|i|inputs.derives.get(i,0).and_then(decode)).collect::<Vec<_>>();')
    return code+'\n'+data
