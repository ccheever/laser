"""Add observers only to test copies. The linked crate stays unmodified."""
import gzip, json, os, re, shutil
from pathlib import Path

def harvest(root,rust,work,compile_test,run,mode):
    tests=rust/'contract/cli/tests'
    os.environ.update(CARGO_MANIFEST_DIR=str(tests.parent),CARGO_BIN_EXE_contract=str(work.parent/'debug/contract'),
                      COMPONENT_LOG=str(work/'trace.jsonl'))
    (work/'trace.jsonl').write_text('')
    (work/'compiled_components').mkdir(exist_ok=True)
    (work/'support').mkdir(exist_ok=True)
    for f in (tests/'support').glob('*.rs'): shutil.copy(f,work/'support')
    modules=['child_state_lifetime','compose','child_derive_costs','unused_components']
    paths=['compiled_components.rs','compiled_components/reviewed.rs','compiled_components/generated_styles.rs']
    paths+=['it/'+s+'.rs' for s in modules]
    names=[]
    for rel in paths:
        text=(tests/rel).read_text()
        names.extend(re.findall(r'#\[test\]\s*fn (\w+)\(',text))
        if rel.startswith('it/'): rel=rel[3:]
        text=text.replace('contract::compile(', 'crate::compile(')
        text=text.replace('contract::compile_path_mapped(', 'crate::mapped(')
        text=text.replace('contract::compile_path_source_all(', 'crate::source_all(')
        text=re.sub(r'(?<!fn )compile_both_source\(', 'pair_source(',text)
        text=re.sub(r'(?<!fn )compile_both_path\(', 'pair_path(',text)
        if rel.endswith('generated_styles.rs'):
            text=text.replace('compile_both_source,','pair_source,')
            text=text.replace('crate::lower_both(&checked, None)', '''{
                let answer=crate::lower_both(&checked, None);
                crate::pair(&source,&answer);
                answer
            }''')
            text=text.replace('match (settled(compiled), settled(inline)) {','''let answers=(settled(compiled), settled(inline));
                if let (Ok(a), Ok(b))=&answers {
                    crate::record(serde_json::json!(["style",property,one,two,a.0,b.0,a.1==b.1,
                        a==b && a.0[0]!=a.0[1]]));
                }
                match answers {''')
        if rel=='compiled_components.rs':
            text=text.replace('let (compiled, inline) = match outcomes {','''let id=|o:&Outcome| match o {
                Outcome::Accepted(_)=>"",Outcome::Refused(id)=>*id,
            };
            let defs=match &outcomes.0 { Outcome::Accepted(p)=>p.component_defs.len(),_=>0 };
            record(json!(["compare",label,id(&outcomes.0),id(&outcomes.1),defs,tests.len()]));
            let (compiled, inline) = match outcomes {''')
            text+= (root/'oracle/harvest.rs').read_text()
            text+='\n'+''.join(f'mod {name};\n' for name in modules+['diagnostics'])
            rel='capture.rs'
        if rel=='child_state_lifetime.rs':
            text=text.replace('let k = r.kernel();','let k = r.kernel();\n    let values: Vec<String> =')
            text=text.replace('.collect()\n}', '''.collect();
    crate::record(serde_json::json!(["texts",id,values]));
    values
}''')
            text=text.replace('r.dispatch(view, Event::Press).map(|_| ())','''let result=r.dispatch(view, Event::Press).map(|_| ());
    crate::record(serde_json::json!(["press",id,result.is_ok()]));
    result''')
        if rel.endswith('reviewed.rs'):
            text=text.replace('    s\n}\n\nmod checks','    crate::record(serde_json::json!(["alias",links,s]));\n    s\n}\n\nmod checks')
            text=text.replace('let (default, warnings) = contract::compile_warned(&source);','''let (default, warnings) = contract::compile_warned(&source);
            crate::record(serde_json::json!(["warned",source,crate::observed(default.as_ref().unwrap()),warnings.len()]));''')
            text=text.replace('let report = contract::check_app_termination', '''crate::record(serde_json::json!(["widget",std::fs::read_to_string(&entry).unwrap(),
                crate::observed(&released["badges"].plan)]));
        let report = contract::check_app_termination''')
        (work/rel).write_text(text)
    helper=(tests/'it/diagnostics.rs').read_text()
    (work/'diagnostics.rs').write_text(helper[helper.index('use std::'):helper.index('#[test]')]+helper[helper.index('pub(super) struct App'):helper.index('pub(super) fn diagnostics')])
    deps='contract contract_types contract_syntax contract_lower contract_analyze exact_plan exact_core_link exact_core_plan exact_plan_analysis exact_data_seam exact_core_engine exact_kernel_style exact_engine_api exact_plan_kernel_helpers exact_origin_state exact_route exact_plan_observe serde_json'
    compile_test('capture',deps.split(),['--test'])
    listing=run('./capture','--list')
    selected=[s.split(': test')[0] for s in listing.splitlines() if s.endswith(': test') and s.split(': test')[0].split('::')[-1] in names]
    assert len(names)==len(selected),(len(names),len(selected))
    args=['--test-threads=1']
    stock=run('./stock_it',*args,*[mod+'::' for mod in modules],suite=True)
    stock+=run('./stock_compiled_components',*args,suite=True)
    result=run('./capture',*args,'--exact',*selected,suite=True)
    def verdicts(output):
        return sorted(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',output,re.M))
    assert len(verdicts(result))==len(names) and verdicts(stock)==verdicts(result)

    rows=[]
    for line in (work/'trace.jsonl').read_text().splitlines():
        line=line.replace(str(rust),'$RUST_TREE').replace(str(work),'$WORK')
        rows.append(json.loads(line))
    assert set(selected)=={name for name,_ in rows},set(selected)-{name for name,_ in rows}
    data=''.join(json.dumps(r,ensure_ascii=False,separators=(',',':'))+'\n' for r in rows).encode()
    recorded=root/'oracle/trace.jsonl.gz'
    if mode=='capture':
        (work/'results/oracle/trace.jsonl.gz').write_bytes(gzip.compress(data,mtime=0))
        return len(selected)
    assert gzip.decompress(recorded.read_bytes())==data,'trace differs, inspect scratch/trace.jsonl'
    return len(selected)
