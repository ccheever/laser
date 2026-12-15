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
    overlay.write_text(text[:text.index('pub(super) fn read(')]+(adapter/'overlays.rs').read_text())
    if not with_sites: return
    admit=target.with_name('check_admit.rs')
    text=admit.read_text()
    text=replace(text,'        let hint = if key ==','        findings.push(host_finding(','''        let (hint,msg)=advice(ctx.host, key, count, !ranges.is_empty(),
                              admission_sites.contains_key(key), &guidance_for);
''')
    text=replace(text,'pub(super) fn host_finding(\n    ctx: &AdmissionContext', 'pub(super) fn refusal_ranges(', '')
    text=replace(text,'fn host_style(key: &str) ->','fn ranges_for_key(', '')
    text=replace(text,'/// A target may supply','/// Emit ranged', (adapter/'admit.rs').read_text()+'\n')
    a=text.index('fn style_id_by_key(')
    b=text.index('\n}',text.index('fn prop_id_by_key(',a))+2
    admit.write_text(text[:a]+(adapter/'paths.rs').read_text()+text[b:])
    install_report(oracle,target)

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
