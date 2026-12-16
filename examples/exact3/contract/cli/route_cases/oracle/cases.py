"""Attach recorders to public inputs without patching any CLI library."""
import json
import os
from pathlib import Path
import re

import shutil
import group_runner as g

groups = ['declarative_routing_1209', 'it/named_windows', 'it/navigation_bar', 'it/navigation_detent', 'it/navigation_split', 'it/page_transition', 'it/popover_surface', 'it/post_message', 'it/return_presses', 'it/routeless_header', 'it/search', 'it/search_tab', 'it/segments', 'it/sheet_page', 'it/status_bar', 'it/tips', 'multi_window_1212', 'pages']
w = g.work

common=g.repo.parent/'corpus_cases/oracle'

def devcompile(name):
    messages=[json.loads(line) for line in (w/'dev.log').read_text().splitlines() if line.startswith('{')]
    deps=('sha2','exact_forma','exact_motion','contract','contract_lower','contract_types','contract_syntax','exact_plan','exact_core_eval','serde_json','exact_core_engine','exact_core_link','exact_core_plan','exact_data_seam','exact_engine_api','exact_kernel_style','exact_origin_state','exact_plan_analysis','exact_plan_kernel_helpers','exact_plan_observe','exact_route')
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
    src=src.replace('../../../corpus/',str(g.rust/'contract/corpus')+'/')
    src=src.replace('contract::compile','crate::entry::compile')
    src=src.replace('contract::lean::lean','crate::entry::lean')
    src=src.replace('contract::bake(', 'crate::entry::bake(')
    (w/'additional.rs').write_text((common/'additional.rs').read_text()+'\n'+
                                   (g.oracle/'additional.rs').read_text())
    src=src.replace('contract_syntax::fmt::format(', 'crate::entry::format(')
    src=src.replace('../fixtures/',str(g.rust/'contract/cli/tests/fixtures')+'/')
    src=src.replace('../../../../semantics/',str(g.rust/'semantics')+'/')
    src=src.replace('contract_syntax::parse(', 'crate::entry::parse(')
    src=src.replace('contract::testing::compile_snapshot(', 'crate::entry::compile_snapshot(')
    src=src.replace('env!("CARGO_MANIFEST_DIR")',json.dumps(str(g.rust/'contract/cli')))
    src=src.replace('Plan::decode(&bad.encode())','crate::entry::page_decode(&bad.encode())')
    from supplement import probes
    extra,src=probes(src,group)
    names.extend(extra)
    src=src.replace('bytes[16..24].fill(0);','bytes[16..24].fill(0); println!(r"wire {:x}", Sha256::digest(&bytes));')
    dispatcher='\npub fn cases() {match std::env::args().nth(1).as_deref(){\n'
    for name in names:
        dispatcher+=f'Some("{name}")=>{{crate::case("{name}");{name}()}},\n'
    (w/'cases.rs').write_text(src+dispatcher+'_=>unreachable!()}}\n')
    body=(common/'observe.rs').read_text()
    root=g.rust/'contract/cli/tests/support/core_runner.rs'
    helpers=(g.rust/'contract/cli/tests/it/warnings.rs').read_text()
    helper=helpers[:helpers.index('\n}\n')+3].replace('contract::compile_warned','crate::entry::compile_warned')
    if group=='it/search_tab':
        start=helpers.index('pub(crate) fn tabs(')
        helper+=helpers[start:helpers.index('\n}\n',start)+3]
    (w/'warnings.rs').write_text(helper)
    (w/'observe.rs').write_text(f'#[path="{root}"] mod exact_runner;\nmod warnings;\n'+body)
    devcompile('observer')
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
                g.evidence.setdefault('reference_failures',{})[name]=re.sub(r"\(\d+\) panicked","(worker) panicked",g.clean(rows[rows.find("thread 'main'"):][:750]))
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
