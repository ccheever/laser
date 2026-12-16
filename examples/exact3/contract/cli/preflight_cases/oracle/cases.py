"""Attach recorders to public inputs without patching any CLI library."""
import json
import os
from pathlib import Path
import re

import shutil
import group_runner as g

groups = ['it/miswiring', 'it/refusal_remedies', 'preflight', 'preflight/regressions']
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

    src=src.replace('contract_syntax::parse(', 'crate::entry::parse(')
    src=src.replace('contract::testing::compile_snapshot(', 'crate::entry::compile_snapshot(')
    src=src.replace('env!("CARGO_MANIFEST_DIR")',json.dumps(str(g.rust/'contract/cli')))
    calls=names.copy()
    if group=='it/miswiring':
        body=src.split('fn a_template_location_names_its_path()')[1].split('\n}')[0]
        probe=body[body.index('let app ='):body.index('let refusal =')].rstrip()
        probe+=body[body.index('for (location, write)'):body.index('let e = refusal(location);')]+'''
        let _=crate::entry::compile(&app(location));let _=crate::entry::compile(&app(write));}'''
        for name in ['src','repaired','unconverted']:
            block=body[body.index('let '+name+' ='):]
            probe+=block[:block.index(';')+1]+'let _=crate::entry::compile(&'+name+');\n'
        probe+=body[body.index('for location in ['):body.rindex('let e = refusal(location);')]+'let _=crate::entry::compile(&app(location));}'
        src+='\nfn probe_locations(){'+probe+'}\n'
        names.append('probe_locations')
        calls.append('probe_locations')
    if group.startswith('preflight'):
        src=src.replace('crate::entry::compile_', 'contract::compile_')
        src=re.sub(r'include_str!\(\s*"([^"]+)"\s*\)', lambda m:'include_str!('+json.dumps(str((g.rust/'contract/cli/tests'/m[1]).resolve()))+')',src)
    if group=='preflight':
        src=src.split('#[path = "preflight/local.rs"]')[0]+'\n#[path="regressions.rs"] pub mod regressions;\n'
        src=src.replace('std::fs::write(self.0.join(name), text).unwrap();','crate::entry::written(name,text); std::fs::write(self.0.join(name), text).unwrap();')
        src=src.replace('        assert_eq!(\n            output.status.code(),','        crate::entry::command(args,&output);\n        assert_eq!(\n            output.status.code(),')
        assert src.count('crate::entry::command(')==1
        src=src.replace('    output.status\n}',r'''    println!("browser\t{}\t{}",output.status.code().unwrap(),crate::hex(&bindings.map_or_else(||"null".into(),Value::to_string)));
    output.status
}''')
    if group=='preflight/regressions':
        assert groups[2]=='preflight'
        src=src.replace('    assert!(caltrain','    crate::entry::written("caltrain.json",&caltrain.json.to_string()); assert!(caltrain',1)
        for name in names:
            src=src.replace('fn '+name+'()', 'pub(crate) fn '+name+'()')
        (w/'regressions.rs').write_text(src)
        src=''
        calls=['crate::observed_2::regressions::'+name for name in names]
    dispatcher='\npub fn cases() {match std::env::args().nth(1).as_deref(){\n'
    for name,call in zip(names,calls):
        dispatcher+=f'Some("{name}")=>{{crate::case("{name}");{call}()}},\n'
    (w/(module+'.rs')).write_text(src+dispatcher+'_=>unreachable!()}}\n')
    return names


def collect():
    from case_runner import build
    all_names=build(w,common,stage_group,groups,('libc','sha2'))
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
