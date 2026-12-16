"""Keep the two original compile calls and the inline Rust test assertions."""
def apply(s, insert, replace):
    s = replace(s, 'use exact_plan::{Plan, RegionKind};',
                'use exact_plan::{Plan, RegionKind};\nuse cli_k::placement as k;')
    for suffix, args in [('', 'true, CaptureSites::Verification'),
                         ('_omitting_bindings','false, CaptureSites::Verification'),
                         ('_without_entry_maps','true, CaptureSites::None')]:
        s = replace(s, 'check_app(plan, app, '+args+')',
                    'let mode=k::cli_check_app_termination'+suffix+'().unwrap();\n'
                    '    check_app(plan,app,mode&256!=0,crate::collection::CAPTURES[(mode&255) as usize])')
    from pathlib import Path
    bridge = Path(__file__).with_name('entries.rs').read_text()
    s = insert(s, 'fn check_app(', '/// Check the built plan once.',bridge)
    s = insert(s,'    let (mapped, map) = crate::compile_path_for_verification','    Ok(map)',"""
    let (mapped, map) = crate::compile_path_for_verification(path)
        .map_err(|error| entry_text(3, "", &error.to_string()))?;
    if k::cli_check_termination(true,true,&plan.encode(),&mapped.encode()).unwrap()==1 {
        return Err(entry_text(4, "", ""));
    }""")
    s = replace(s, 'if check.has_warnings() {\n        let map',
                'if k::cli_check_termination(check.has_warnings(),false,&[],&[]).unwrap()==4 {\n        let map')
    s = insert(s, '        let termination = |warning:', '            let mut mapped', '''
        let classify=|w:&CompileError| k::cli_termination_warning(w.id.as_bytes(),Some(w.span)==root).unwrap();
        let old=out.iter().map(classify).collect::<Vec<_>>();
        let offset=u32::try_from(first).unwrap();
        if k::cli_compile_file_warned(capture.is_mapped(),true,offset,&old).unwrap()==4 {''')
    return insert(s, '                let mut index = 0;', '            }\n        }\n    }\n    result', '''
                let retry=mapped.iter().map(classify).collect::<Vec<_>>();
                let mut ids=vec![0;old.len()+retry.len()];
                let count=usize::try_from(k::cli_termination_gather(offset,&old,&retry,&mut ids).unwrap()).unwrap();
                let mut rows=out.drain(..).chain(mapped).map(Some).collect::<Vec<_>>();
                out.extend(ids[..count].iter().map(|&i|rows[i as usize].take().unwrap()));''')
