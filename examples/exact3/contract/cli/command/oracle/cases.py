"""Attach recorders to public inputs without patching any CLI library."""
import json
import os
from pathlib import Path
import re

import shutil
import group_runner as g

groups=['it/ahead','it/build_refusals','it/build_warnings']
w = g.work

common=g.repo.parent/'corpus_cases/oracle'

def stage_group(group,module):
    src = (g.rust/('contract/cli/tests/'+group+'.rs')).read_text()
    names = re.findall(r'^#\[test\]\s*fn (\w+)\(',src,re.M)
    assert len(names)==src.count('#[test]') and names
    src = src.replace('#[test]','')
    src=src.replace('contract::compile','crate::entry::compile')
    (w/'additional.rs').write_text((common/'additional.rs').read_text()+'\n'+
                                   (g.oracle/'additional.rs').read_text())
    src=src.replace('../fixtures/',str(g.rust/'contract/cli/tests/fixtures')+'/')
    from helpers import stage
    src=stage(src,group,w,g)
    if group=='it/build_refusals':
        # The installed-tool test returns early when its tool pack is absent.
        # Independently replay all of its writes without claiming a tool run.
        part=src[src.index('let app = App::new("typescript-publication");'):src.index('let map = app.0.join(MAP);',src.index('let app = App::new("typescript-publication");'))]
        writes=re.findall(r'app\.write\((?:.|\n)*?\);',part)
        assert len(writes)==5
        decl=part[part.index('let source ='):part.index('app.write("app.ts", source);')]
        src+='\nfn probe_ts_inputs() {let app=App::new("typescript-inputs");'+decl+'\n'.join(writes)+'}\n'
        names.append('probe_ts_inputs')
    dispatcher='\npub fn cases() {match std::env::args().nth(1).as_deref(){\n'
    for name in names:
        dispatcher+=f'Some("{name}")=>{{crate::case("{name}");{name}()}},\n'
    (w/(module+'.rs')).write_text(src+dispatcher+'_=>unreachable!()}}\n')
    return names


def collect():
    from case_runner import build
    all_names=build(w,common,stage_group,groups,('serde','toml','contract_analyze'))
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
            assert count or any(line.startswith(('toml\t','cli\t','SKIP:')) for line in rows.splitlines()),name
            step.update(case=name,calls=count)
            for filename in ['calls','answers']:
                shutil.copyfile(w/(filename+'.bin'),dest/(filename+str(i)+'.bin'))
            shutil.copyfile(w/(log+'.log'),dest/(str(i)+'.log'))
            results.append([group,name,i,count,status])
    (w/'observed.json').write_text(json.dumps(results,indent=2))
    print(len(results),'test bodies',sum(r[3] for r in results),'calls')
    return results
