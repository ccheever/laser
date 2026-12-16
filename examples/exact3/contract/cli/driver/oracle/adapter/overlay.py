"""Replace only the selected lib.rs bodies in the build tree."""
entries = {
    'compile': 'driver::text(src,None,None).0',
    'compile_at_tier': 'driver::text(src,Some(cli_k::cli_compile_at_tier),Some(tier)).0',
    'compile_inline': 'driver::text(src,Some(cli_k::cli_compile_inline),None).0',
    'compile_warned': 'driver::text(src,Some(cli_k::cli_compile_warned),None)',
    'compile_terminal': 'driver::text(src,Some(cli_k::cli_compile_terminal),None).0',
    'check_plan_target': '''let admitted=map.and_then(|m| m.admitted_manifest());
    let refusal=match cli_k::cli_check_plan_target(target.as_bytes(),admitted.is_some()).unwrap() {
        0=>None,
        1=>Manifest::web_account(plan,input),
        2=>Manifest::web_account_of(plan,Some(&admitted.unwrap().0.json),input),
        _=>unreachable!()
    };
    if let Some(e)=refusal { return Err(vec![e]); }
    module_targets::check_plan_target(plan,target,map,input)''',
    'compile_path_in': 'driver::path(cx,path,None,1,false).0.map(|v|v.0).map_err(first)',
    'compile_path_source': 'driver::path(&mut cx::CompileCx::empty(),path,Some(src),2,false).0.map(|v|v.0).map_err(first)',
    'compile_path_all_in': 'driver::path(cx,path,None,3,mapped).0',
    'compile_path_source_all': 'driver::path(&mut cx::CompileCx::empty(),path,Some(src),4,mapped).0',
    'compile_path_all_warned_in': 'driver::path(cx,path,None,if surfaces {6} else {5},mapped)',
    'compile_path_mapped_in': 'driver::path(cx,path,None,7,true).0.map(|(p,m)|(p,m.unwrap())).map_err(first)',
    'compile_path_for_verification_in': '''driver::path(cx,path,None,8,true).0.map(|(p,m)| {
        let m=m.unwrap();
        debug_assert_eq!(m.caller_record_count(),0);
        (p,m)
    }).map_err(first)''',
    'compile_path_source_mapped': 'driver::path(&mut cx::CompileCx::empty(),path,Some(src),9,true).0.map(|(p,m)|(p,m.unwrap())).map_err(first)',
    'compile_path_all_inline': 'driver::path(&mut cx::CompileCx::empty(),path,None,10,mapped).0',
}

def replace(source,name,body):
    key='fn '+name+'('
    assert source.count(key)==1, name
    start=source.index('{',source.index(key))
    end=source.index('\n}',start)
    return source[:start+1]+'\n    '+body+source[end:]

def overlay(source):
    source=source.replace("warnings.sort_by_key(warning_rank);","warnings=driver::publish(warnings);")
    for name,body in entries.items():
        source=replace(source,name,body)
    a=source.index('    for _ in 0..3 {',source.index('pub fn fix_uses('))
    b=source.index('    Ok((written, Vec::new()))',a)
    parts=source[a:b].replace('for _ in 0..3 {','let mut round=0; loop {')
    start=parts.index('            if !fix.unresolved')
    stop=parts.index('            let before',start)
    parts=parts[:start]+"""            let action=cli_k::cli_fix_uses(!fix.unresolved.is_empty(),!fix.lines.is_empty(),inside).unwrap();
            if action&1!=0 {refused.push(fix.error.clone());}
            if action&2==0 {continue;}
"""+parts[stop:]
    parts=parts[:parts.index('        if !wrote')]+"""        match cli_k::cli_driver_fix_pass(round,wrote).unwrap() {
            0=>break, 1=>return Ok((written,refused)), 2=>round+=1, _=>unreachable!()
        }
    }
"""
    source=source[:a]+parts+source[b:]
    a=source.index('        if consulted',source.index('pub fn rerun_if_changed('))
    b=source.index('            println!',a)
    c=source.index('        let Some(modules)',b)
    source=source[:a]+"""        let ext=consulted.extension().map_or(&[][..], |v|v.as_encoded_bytes());
        let action=cli_k::cli_rerun_if_changed(ext,managed).unwrap();
        if action!=0 {
"""+source[b:c].replace('if !managed {','if action==2 {')+source[c:]
    return source+'\nmod driver;\n'

def frame(source, adapter, src):
    providers=adapter.parents[2]/'bake/oracle/adapter'
    (src/'bake_loan.rs').write_bytes((providers/'plan.rs').read_bytes())
    shape=(providers/'shape.rs').read_text().replace('cli_MODULE_shape','cli_driver_shapes')
    extra=''.join(f'"bake-{n}-field" => "bake-{n}-field",\n' for n in ('delivery','viewport','page','transport'))
    shape=shape.replace("dst.resize(dst.len().checked_mul(2).unwrap(), 0);",
                        """let next=dst.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(next>dst.len());
            dst.resize(next,0);""")
    (src/'driver_shape.rs').write_text(shape.replace('_ => panic!',extra+'_ => panic!'))
    a=source.index('        if sources.get(i)',source.index('pub fn bake_with_warnings'))
    b=source.index('\n    }\n    b.finish()',a)
    source=source[:a]+(adapter/'frame.rs').read_text()+source[b:]
    a=source.index('    match first_frame(plan, Unanswered')
    b=source.index('\n}',a)
    source=source[:a]+'''    let reply=first_frame(plan, Unanswered, false);
    let unavailable=matches!(&reply,Err(BakeError::Runner(BakeRunError::Data {
        error: exact_data_seam::DataError::Unavailable(_), ..
    })));
    if cli_k::cli_check(reply.is_ok(), unavailable).unwrap() { Ok(()) }
    else { Err(reply.err().unwrap()) }'''+source[b:]
    a=source.index('    use exact_plan_analysis::',source.index('fn first_frame'))
    b=source.index('    surface::shape(plan)?;',a)
    source=source[:a]+'    driver_shape::shape(plan)?;\n'+source[b:]
    a=source.index('    if let Some(line) = runner.journal()')
    b=source.index('    lint(&mut runner',a)
    source=source[:a]+'''    for line in runner.journal() {
        let result=cli_k::cli_driver_trap(line.as_bytes()).unwrap();
        if result==0 { continue; }
        return Err(BakeError::Lint {
            id: "bake-binding-trap", message:line.to_string(),
            site: (result>1).then(||exact_plan::NodesId((result-2).try_into().unwrap())),
        });
    }
'''+source[b:]
    a=source.index('fn fact_shape(')
    b=source.index('\n}',a)+2
    a=source.rindex('/// The runner',0,a)
    return source[:a]+source[b:]+'\nmod bake_loan;\nmod driver_shape;\n'

def display(source,adapter,src):
    for name in ('display.rs','display_rows.rs'):
        (src/name).write_bytes((adapter/name).read_bytes())
    source=source.replace('self.pass == "warning"','cli_k::cli_compile_error_is_warning(self.pass.as_bytes()).unwrap()')
    source=replace(source,'format_compile_errors','display::display(errors)')
    a=source.index('        if let Some(file) = &self.file {',source.index('impl std::fmt::Display for CompileError'))
    b=source.index('\n    }',a)
    return source[:a]+'        f.write_str(&display::display(std::slice::from_ref(self)))'+source[b:]+'\nmod display;\nmod display_rows;\n'
