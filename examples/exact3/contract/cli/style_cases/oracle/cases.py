"""Attach recorders to public inputs without patching any CLI library."""
import json
import os
from pathlib import Path
import re

import shutil
import group_runner as g

groups = ['it/borders', 'it/color_scheme', 'it/color_spaces', 'it/disabled_look', 'it/shadow_and_case', 'it/style_hosts', 'it/styles', 'it/styles_rows', 'it/theme']
w = g.work

common=g.repo.parent/'corpus_cases/oracle'

def stage_group(group,module):
    src = (g.rust/('contract/cli/tests/'+group+'.rs')).read_text()
    panic='an_unbound_resolve_beside_another_session_asserts'
    expected='no session bound while several live on this thread'
    if group=='it/theme':
        attr='#[cfg(debug_assertions)]\n#[should_panic(expected = "'+expected+'")]\n'
        assert src.count(attr)==1
        src=src.replace(attr,'')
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
    if group=='it/styles_rows':
        src=re.sub(r'std::process::Command::new\(env!\("CARGO_BIN_EXE_contract"\)\)\s*.args\((\["vocab"[^\]]+\])\)\s*\.output\(\)',r'crate::entry::vocab(&\1)',src)
        assert src.count('crate::entry::vocab(')==2
        src=src.replace('command.arg(file).output().unwrap()','crate::entry::formatting(file,canonical,command.arg(file).output().unwrap())')
    src=src.replace('contract_lower::warning_rank::information(', 'crate::entry::information(')
    from supplement import probes
    extra,src=probes(src,group)
    names.extend(extra)
    dispatcher='\npub fn cases() {match std::env::args().nth(1).as_deref(){\n'
    for name in names:
        if name==panic:
            dispatcher+=f'Some("{name}")=>{{crate::case("{name}"); let e=std::panic::catch_unwind({name}).expect_err("test did not panic as expected");let msg=e.downcast_ref::<String>().map(String::as_str).or_else(||e.downcast_ref::<&str>().copied()).unwrap();assert!(msg.contains("{expected}"),"{{msg}}")}},\n'
            continue
        dispatcher+=f'Some("{name}")=>{{crate::case("{name}");{name}()}},\n'
    (w/(module+'.rs')).write_text(src+dispatcher+'_=>unreachable!()}}\n')
    return names


def collect():
    from case_runner import build
    all_names=build(w,common,stage_group,groups,())
    results=[]
    for group in groups:
        names=all_names[group]
        dest=w/group
        dest.mkdir(exist_ok=True,parents=True)
        for i,name in enumerate(names):
            # Record the stock failure as well. A failed process must not
            # suppress the other tests or the already captured inputs.
            log=group.split('/')[-1]+'_'+str(i)
            rows=g.run(2,log,['./observer',name,group],exits=(0,-6,101))
            step=g.evidence['rungs']['2'][-1]
            status=step['exit']
            if status:
                g.evidence.setdefault('reference_failures',{})[name]=re.sub(r"\(\d+\) panicked","(worker) panicked",g.clean(rows[rows.find("thread 'main'"):][:750]))
            count=rows.count('call\t')
            assert count or 'vocab\t' in rows or 'info\t' in rows, name
            step.update(case=name,calls=count)
            for filename in ['calls','answers']:
                shutil.copyfile(w/(filename+'.bin'),dest/(filename+str(i)+'.bin'))
            shutil.copyfile(w/(log+'.log'),dest/(str(i)+'.log'))
            results.append([group,name,i,count,status])
    (w/'observed.json').write_text(json.dumps(results,indent=2))
    print(len(results),'test bodies',sum(r[3] for r in results),'calls')
    return results
