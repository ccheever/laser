"""Attach recorders to public inputs without patching any CLI library."""
import json
import os
from pathlib import Path
import re
import shutil
import group_runner as g

groups = ['audit_regressions','llp1245_wave2','llp1248_wave1','llp1249_record_updates','it/corpus']
w = g.work

def prepare(oracle=g.oracle):
    src = (oracle/'syntax/vectors.rs').read_text()
    (w/'vector.rs').write_text(src[:src.index('fn collect(')]+src[src.index('fn push('):src.index('fn main(')])
    src = (oracle/'syntax/compare.rs').read_text()
    (w/'abi.rs').write_text('#[path="abi/syntax.rs"] mod k;\nfn main(){\n'+src[src.index('    let data = std::fs::read("cases.bin")'):])
    shutil.copyfile(oracle/'syntax/wasm.js',w/'scan.js')
    os.environ['CARGO_BIN_EXE_contract'] = str(g.target/'release/contract')
    g.run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib',
                     '--bin','contract','--message-format=json'],cwd=g.rust)
    g.run(2,'dev',['cargo','test','--offline','--locked','--no-run','-p','contract',
                   '--test','it','--message-format=json'],cwd=g.rust)
    g.rustc('abi','compare','-Lnative=.','-lstatic=syntax')

def devcompile(name):
    messages=[json.loads(line) for line in (w/'dev.log').read_text().splitlines() if line.startswith('{')]
    deps=('contract','contract_lower','contract_types','contract_syntax','exact_plan','exact_core_eval','serde_json','exact_core_engine','exact_core_link','exact_core_plan','exact_data_seam','exact_engine_api','exact_kernel_style','exact_origin_state','exact_plan_analysis','exact_plan_kernel_helpers','exact_plan_observe','exact_route')
    cmd=['--edition=2024','observe.rs','-o',name]
    dirs=set()
    found={}
    for m in messages:
        if m.get('reason')!='compiler-artifact': continue
        for file in m['filenames']:
            if file.endswith(('.rlib','.so')):dirs.add(str(Path(file).parent))
            dep=m['target']['name']
            if dep in deps and file.endswith('.rlib'):found[dep]=file
    for dep in deps:
        cmd.extend(['--extern',dep+'='+found[dep]])
    for d in sorted(dirs):
        cmd.extend(['-L','dependency='+d])
    (w/'dev.args').write_text('\n'.join(cmd)+'\n')
    g.run(2,'compile_observer',['rustc','@dev.args'])


def compile_observer(group):
    src = (g.rust/('contract/cli/tests/'+group+'.rs')).read_text()
    names = re.findall(r'^#\[test\]\s*fn (\w+)\(',src,re.M)
    assert len(names)==src.count('#[test]') and names
    src = src.replace('#[test]','')
    for key in ['compile','check_path_source','snapshot::compile','lean::lean','native::app_text']:
        src=src.replace('contract::'+key,'crate::entry::'+{
            'snapshot::compile':'snapshot','lean::lean':'lean','native::app_text':'app_text'}.get(key,key))
    src=src.replace('use contract_syntax::fmt_slate::format_slate;', 'use crate::entry::format_slate;')
    src=src.replace('use contract_syntax::{parse, parse_source_partial_raw};','use crate::entry::{parse, parse_source_partial_raw};')
    src=src.replace('contract_syntax::parse(', 'crate::entry::parse(')
    shutil.copyfile(g.oracle/'additional.rs',w/'additional.rs')
    if group=='llp1245_wave2':
        src=src.replace('contract::source_graph(', 'crate::entry::source_graph(')
        for label in ['json','text']:
            at=f'assert_eq!({label}_out.status.code(), Some(1))'
            assert src.count(at)==1
            flag='true' if label=='json' else 'false'
            src=src.replace(at,f'crate::entry::build(&path2,&{label}_out,{flag});\n    '+at)
    if group=='it/corpus':
        src=src.replace('contract::bake(', 'crate::entry::bake(')
    dispatcher='\npub fn cases() {match std::env::args().nth(1).as_deref(){\n'
    for name in names:
        dispatcher+=f'Some("{name}")=>{{crate::case("{name}");{name}()}},\n'
    if group=='llp1248_wave1':
        entries=re.findall(r'\("(apps/[^"]+)", "([^"]+)"\)', src)
        extra=re.search(r'for \(idx, app_rel\) in \[(.+?)\]',src)[1]
        collections=re.findall(r'"(apps/[^"]+)"',extra)
        assert len(entries)==14 and len(collections)==2
        src+='\n'+(g.oracle/'supplement.rs').read_text()
        for app,entry in entries+[(app,'app.contract') for app in collections]:
            name='probe_'+app.replace('/','_').replace('-','_')
            names.append(name)
            excl=str(app in collections).lower()
            dispatcher+=f'Some("{name}")=>supplement("{app}","{entry}",{excl}),\n'
    (w/'cases.rs').write_text(src+dispatcher+'_=>unreachable!()}}\n')
    body=(g.oracle/'observe.rs').read_text()
    if group=='it/corpus':
        root=g.rust/'contract/cli/tests/support/core_runner.rs'
        (w/'observe.rs').write_text(f'#[path="{root}"] mod exact_runner;\n'+body)
        devcompile('observer')
    else:
        (w/'observe.rs').write_text(body)
        g.rustc('observe','observer',deps=('contract_syntax','exact_plan','contract_types',
                                          'exact_core_eval','serde_json','contract_lower'))
    return names


def collect():
    results=[]
    for group in groups:
        names=compile_observer(group)
        dest=w/group
        dest.mkdir(exist_ok=True,parents=True)
        for i,name in enumerate(names):
            # Record the stock failure as well. A failed process must not
            # suppress the other tests or the already captured inputs.
            log=group.split('/')[-1]+'_'+str(i)
            rows=g.run(2,log,['./observer',name],exits=(0,-6,101))
            step=g.evidence['rungs']['2'][-1]
            status=step['exit']
            if status:
                g.evidence.setdefault('reference_failures',{})[name]=re.sub(r"\(\d+\) panicked","(worker) panicked",g.clean(rows[-800:]))
            if 'unconverted\t' in rows:
                g.evidence.setdefault('unconverted',{})[name]=[
                    g.clean(line) for line in rows.splitlines() if line.startswith('unconverted\t')]
            count=rows.count('call\t')
            assert count, name
            step.update(case=name,calls=count)
            for filename in ['calls','answers']:
                shutil.copyfile(w/(filename+'.bin'),dest/(filename+str(i)+'.bin'))
            shutil.copyfile(w/(log+'.log'),dest/(str(i)+'.log'))
            results.append([group,name,i,count,status])
    (w/'observed.json').write_text(json.dumps(results,indent=2))
    print(len(results),'test bodies',sum(r[3] for r in results),'calls')
    return results
