"""Drive the exact diagnostic and target loops with typed compiler completions."""
import shutil, json
import install_check

def add_projection(path):
    text=path.read_text()
    start=text.index('    let mut error_count = report.error_count();')
    end=text.index('    if overall_ok && request.host.as_deref()' if '    if overall_ok && request.host.as_deref()' in text else '    if selection==6 {',start)
    rows=text[start:end]
    targets=text[text.index('    for mut diagnostic in target_findings'):text.index('    if let Some((host, plan, map, is_origin))')]
    tail=text[text.index('    let text = if overall_ok && findings.is_empty() {' if '    let text = if overall_ok && findings.is_empty() {' in text else '    publish_report(target,request.'):text.index('\n/// Maximum bytes')]
    prefix='''
pub(super) fn projection(request:&Request,report:contract::CheckReport,target_findings:Vec<Diagnostic>)->Outcome {
    let target=request.target.as_deref().unwrap();
    let path=request.cwd.join(target);
'''
    path.write_text(text+prefix+rows+targets+tail)
    return prefix+rows+targets+tail

def compare(run,oracle,w,capture=False):
    src=run.tree/'cli/src/ops'
    shutil.copy(oracle/'report_cases.rs',w)
    outputs=[]
    for name in ['stockreports','kreports']:
        for file in ['check','check_overlays','check_admit']:
            shutil.copy(src/(file+'.rs'),w)
        flags=[]
        if name=='kreports':
            install_check.install(oracle,w/'check.rs',with_sites=True)
            flags=['--cfg','typed','-L','.','-lstatic=manual']
        block=add_projection(w/'check.rs')
        if name=='stockreports':
            original=(src/'check.rs').read_text()
            ids=original[original.index('fn diag_id_for('):original.index('fn to_diag_fix(')]
            reference=(ids+block).replace('fn projection(', 'fn original_projection(').replace('diag_id_for(', 'reference_id(')
        else:
            with (w/'check.rs').open('a') as f:f.write(reference)
        run.link(w/'report_cases.rs',name,*flags)
        outputs.append(run.run(w/name,stdin=''))
        print(name,len(outputs[-1].splitlines()),flush=True)
    stock,actual=outputs
    if stock!=actual:
        for i,(a,b) in enumerate(zip(stock.splitlines(),actual.splitlines())):
            if a!=b:raise AssertionError((i,a,b))
        raise AssertionError('different lengths')
    if capture:(oracle/'reports.jsonl').write_text(stock)
    assert stock.encode()==(oracle/'reports.jsonl').read_bytes()
    run.report['report_cases']=len(stock.splitlines())

def generated(run,w):
    counts=json.loads(run.run(w/'kreports','generated'))
    assert counts['cases']==1000000 and all(0<n<1000000 for n in counts['features'])
    print('Generated reports',counts,flush=True)
    run.report['generated_reports']=counts
