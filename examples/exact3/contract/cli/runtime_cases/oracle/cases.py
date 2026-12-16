"""Attach recorders to public inputs without patching any CLI library."""
import json
import os
from pathlib import Path
import re

import shutil
import group_runner as g

groups = ['behavior', 'behavior/conditional_attribute_selection', 'behavior/duo_lab', 'it/calls', 'it/calls/values', 'it/fns', 'it/function_graph']
w = g.work

common=g.repo.parent/'corpus_cases/oracle'

def stage_group(group,module):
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
    src=src.replace('../../../../../semantics/',str(g.rust/'semantics')+'/')
    src=src.replace('../../../../semantics/',str(g.rust/'semantics')+'/')
    src=src.replace('contract_syntax::parse(', 'crate::entry::parse(')
    src=src.replace('contract::testing::compile_snapshot(', 'crate::entry::compile_snapshot(')
    src=src.replace('env!("CARGO_MANIFEST_DIR")',json.dumps(str(g.rust/'contract/cli')))
    if group=='behavior':
        src='use crate::exact_runner;\n'+src[src.index('fn conditional_description_uses_the_runner'):]
    if group=='behavior/duo_lab':
        src=src.replace('contract::tests(', 'crate::entry::tests(')
        src=src.replace('let cases = crate::entry::tests(', 'println!("digest\\t{}",digest);let cases = crate::entry::tests(')
    if group=='behavior/conditional_attribute_selection':
        src=re.sub(r'(let table = map.selection_table\(.*?;)',r'\1 crate::entry::selection(&table);',src)
    if group=='it/calls':
        src=src.replace('mod values;', '').replace('struct NoData;', 'pub(crate) struct NoData;')
        for helper in ['boot','press','text_of']:
            src=src.replace('fn '+helper+'(', 'pub(crate) fn '+helper+'(')
    if group=='it/calls/values':
        assert groups[3]=='it/calls'
        src=src.replace('use super::{boot', 'use crate::observed_3::{boot')
    dispatcher='\npub fn cases() {match std::env::args().nth(1).as_deref(){\n'
    for name in names:
        dispatcher+=f'Some("{name}")=>{{crate::case("{name}");{name}()}},\n'
    (w/(module+'.rs')).write_text(src+dispatcher+'_=>unreachable!()}}\n')
    return names


def collect():
    from case_runner import build
    from support import instrument
    all_names=build(w,common,stage_group,groups,('sha2',),runner=instrument(g.rust,w))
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
            assert count, name
            step.update(case=name,calls=count)
            for filename in ['calls','answers']:
                shutil.copyfile(w/(filename+'.bin'),dest/(filename+str(i)+'.bin'))
            shutil.copyfile(w/(log+'.log'),dest/(str(i)+'.log'))
            results.append([group,name,i,count,status])
    (w/'observed.json').write_text(json.dumps(results,indent=2))
    print(len(results),'test bodies',sum(r[3] for r in results),'calls')
    return results
