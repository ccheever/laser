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
        a=code.index('    for (id, value) in baked')
        b=code.index('\n}',a)+2
        code=code[:a]+read('bake.rs')+code[b:]
    return code+'\n'+data
