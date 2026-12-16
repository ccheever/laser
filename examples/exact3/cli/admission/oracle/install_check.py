def replace(s,start,end,new):
    a=s.index(start)
    b=s.index(end,a)
    return s[:a]+new+s[b:]

def install(oracle,target,with_sites=False):
    adapter=oracle/'adapter'
    text=target.read_text()
    text=replace(text,'fn diag_id_for(', 'fn to_diag_fix(', (adapter/'input.rs').read_text()+'\n')
    text=replace(text,'    if request.flag("overlays-stdin") {','        session = match overlays::read(','''    let (mode, chosen)=check_input(request);
    if mode==0 {
        return Outcome::refused(vec![Diagnostic::new(ids::CLI_ARGUMENT_MALFORMED,chosen)]);
    }
    if mode==3 {
''')
    text=text.replace('if request.flag("grammar-textmate") {','if mode==1 {')
    text=text.replace('if request.flag("grammar-treesitter") {','if mode==2 {')
    text=replace(text,'    let target = request\n        .string("stdin-as")','    let path = request.cwd.join(target);','    let target = chosen.as_str();\n')
    text=text.replace('if request.flag("overlays-stdin") {','if mode==3 {')
    text=text.replace('if request.flag("stdin") {','if mode==4 {')
    text=replace(text,'fn read_bounded_stdin<','#[cfg(test)]',(adapter/'read.rs').read_text()+'\n')
    target.write_text(text)
    overlay=target.with_name('check_overlays.rs')
    text=overlay.read_text()
    vendor=oracle.parent/'vendor/session'
    def loan(name):
        return (vendor/name).read_text().replace('use session_bindings::ffi as k;', 'use crate::bridge::library as k;')
    keys='mod keys { use std::{fs,io,path::{Path,PathBuf}};\n'+loan('keys.rs')+'\n}\n'
    views=loan('views.rs').split('#[derive(Default)]\npub(crate) struct Observations')[0]
    overlay.write_text(text[:text.index('pub(super) fn read(')]+keys+'use std::sync::Arc;\n'+
                       views+(adapter/'overlays.rs').read_text())
    if not with_sites: return
    admit=target.with_name('check_admit.rs')
    text=admit.read_text()
    alias='pub(super) type Sites = BTreeMap<String, BTreeSet<AdmissionSite>>;'
    assert text.count(alias)==1
    text=text.replace(alias,(adapter/'site_map.rs').read_text())
    a=text.index('/// A target may supply')
    b=text.index('\n}',text.index('fn prop_id_by_key(',a))+2
    projection=(oracle.parent/'vendor/bytecode/tables.rs').read_text()
    bodies='\n'.join((adapter/(name+'.rs')).read_text() for name in ['admit','context','paths','guidance'])
    admit.write_text(text[:a]+'mod cli_projection {\nextern crate alloc;\n'+projection+'}\n'+bodies+text[b:])
    install_report(oracle,target)
    source=target.read_text()
    a=source.index('                admission_sites\n')
    b=source.index('                    .insert(id);',a)+len('                    .insert(id);')
    source=source[:a]+'                admission_sites.add(&key, Some(id));'+source[b:]
    a=source.index('                    |k| {',source.index('admit::push_admission_missing('))
    b=source.index('                    &mut findings,',a)
    assert 'exact_macos::format_refusal_guidance(k).1' in source[a:b]
    source=source[:a]+'                    |key| admit::platform_guidance(key,preview),\n'+source[b:]
    source=source.replace('Some(text) => session.check_path_source(&path, &text),','''Some(text) => check_provider("",true,|op,flags|{
                assert_eq!((op,flags),(34,0));
                let report=session.check_path_source(&path,&text);
                let refused=!report.ok;
                (report,refused)
            }),''')
    source=source.replace('let compiled = session.check_target(&path, platform, &mut report.files);','''let compiled = check_provider(host,false,|op,flags|{
                assert!(matches!((op,flags),(25,3)|(25,7)));
                let value=session.check_target(&path, platform, &mut report.files);
                let refused=value.is_err();
                (value,refused)
            });''')
    source=transfers(source,adapter)
    tests=source.index('#[cfg(test)]')
    target.write_text(source[:tests]+(adapter/'session.rs').read_text()+'\n'+source[tests:])

def install_report(oracle,target):
    source=target.read_text()
    adapter=(oracle/'adapter/report.rs').read_text()
    source=source.replace('fn to_diag_fix(',adapter+'\nfn to_diag_fix(')
    a=source.index('    match crate::bridge::library::xcli_check_id(')
    b=source.index(' {',a)
    source=source[:a]+'''    report_id('''+source[a+10:b]+''' as usize)
}

fn report_id(index:usize) -> Id {
    match index'''+source[b:]
    source=replace(source,'    let preview = request.host.is_none()', '            let mut session = contract::CompileSession::new();','''    let selection=k::xcli_check_platform(request.host.unwrap_or_default().as_bytes(),
                          request.host.is_some(),request.flag("strict"),report.ok).unwrap();
    let preview = selection==1;
    let admission_plan = match selection {
        1..=5 => {
            let host=match selection {
                1|5=>"preview",2=>"ios",3=>"macos",4=>"android",_=>unreachable!()
            };
''')
    source=replace(source,'        let id = diag_id_for(err);','        let file_key = err','')
    source=replace(source,'        if let Some(info) = &item.hole {','        findings.push(diag);','''        let (diag,line,hole)=issue(&request.cwd,item,&rel_file,report.files.get(&file_key).map(String::as_str));
        if let Some(h)=hole { holes.push(h) }
        text_lines.push(line);
''')
    source=source.replace('if overall_ok && request.host.as_deref() == Some("web") {','if selection==6 {')
    source=replace(source,'        if diagnostic.severity == exact_diag::Severity::Error {','        if let Some(range) = &mut diagnostic.range {','')
    source=replace(source,'            text_lines.push(format!(\n','        findings.push(diagnostic);','''        }
        let (errors,line)=report_line(target,request.host.unwrap_or_default(),&diagnostic);
        error_count+=errors;
        overall_ok &= errors==0;
        text_lines.push(line);
''')
    source=replace(source,'    let text = if overall_ok && findings.is_empty() {','\n}\n\n/// Maximum bytes','''    publish_report(target,request.host.as_deref(),overall_ok,error_count,holes,text_lines,findings)''')
    target.write_text(source)

def transfers(source, adapter):
    # Retain the provider calls, including the exact closure harvested by seams.py.
    bodies='\n'.join((adapter/(p+'.rs')).read_text() for p in ('loan','edits'))
    source=replace(source,'fn to_diag_fix(', 'pub fn run(',bodies+'\n')
    def change(old,new):
        nonlocal source
        assert source.count(old)==1,old
        source=source.replace(old,new)
    for host,op in [('ios',2),('macos',3)]:
        change(f'Collection(coll) if host == "{host}"',f'Collection(coll) if plan_ops(selection,true)[4]=={op}')
    change('let mut overall_ok = report.ok;', '''let mut state = k::XcliReportAccumulator {
        errors:error_count as u64, ok: report.ok.into(), ..Default::default()
    };''')
    change('    if selection==6 {','''    assert!(k::xcli_accumulate(&mut state,0,findings.len().try_into().unwrap(),
        text_lines.len().try_into().unwrap(),holes.len().try_into().unwrap(),error_count as u64).unwrap());
    if selection==6 {''')
    change('error_count+=errors;\n        overall_ok &= errors==0;',
           'assert!(k::xcli_target_finding(&mut state,errors as u64).unwrap());')
    change('        let app_dir = map.compiled_app_root();','''        let ops=plan_ops(selection,is_origin);
        error_count=state.errors as usize;
        let app_dir = map.compiled_app_root();''')
    change('if preview || !is_origin {','if ops[0]!=0 {')
    change('let column = if host == "ios" {','let column = if ops[1]!=0 {')
    change('let links = if preview {','let links = if ops[0]==1 {')
    change('is_origin && plan.needs_account_classification()', 'ops[3]!=0 && plan.needs_account_classification()')
    change('let admission_host = match host {','let admission_host = match ops[2] {')
    for host,op in [('ios',2),('macos',3),('android',4)]:
        change(f'"{host}" => AdmissionHost::',f'{op} => AdmissionHost::')
        change(f'if host == "{host}" {{',f'if ops[2]=={op} {{')
    change('''                    error_count += 1;
                    text_lines.push(format!("{target} ({host}): {err}"));''','''                    let (errors,line)=report_line(target,host,&Diagnostic::new(ids::CHECK_FINDING,err.to_string()));
                    error_count+=errors;
                    text_lines.push(line);''')
    source=replace(source,'        let engine_admitted = error_count == 0;', '            findings.push(admit::host_finding(','''        assert!(k::xcli_accumulate(&mut state,1,findings.len().try_into().unwrap(),
            text_lines.len().try_into().unwrap(),holes.len().try_into().unwrap(),error_count as u64).unwrap());
        let engine_admitted=state.ok!=0;
        let mut refuse = |message: String, key: Option<String>, hint: Option<String>, sites| {
            let ranges = admit::refusal_ranges(&ctx, key.as_deref(), &sites);
            let duplicate=admit::reported_host_style(&findings[..state.previous as usize], key.as_deref(), &ranges);
            let mut b=Loan::new();
            let rows:Vec<_>=sites.iter().copied().map(|id|b.words(&admit::site_id(id))).collect();
            let row=k::XcliRefusal {
                message:b.string(&message),
                key:key.as_deref().map_or(0,|s|b.string(s)),
                hint:hint.as_deref().map_or(0,|s|b.string(s)),
                sites:b.list(&rows),
            };
            match k::xcli_refuse(&mut state,row,&b.0,duplicate).unwrap() {
                1=>return, 2=>{}, _=>unreachable!(),
            }
''')
    change('        overall_ok = error_count == 0;', '''        let errors=state.errors;
        assert!(k::xcli_accumulate(&mut state,2,findings.len().try_into().unwrap(),
            text_lines.len().try_into().unwrap(),holes.len().try_into().unwrap(),errors).unwrap());''')
    change('overall_ok,error_count,holes,text_lines,findings)', 'state.ok!=0,state.errors as usize,holes,text_lines,findings)')
    return source
