"""Attach recorders to public inputs without patching any CLI library."""
import json
import os
from pathlib import Path
import re

import shutil
import group_runner as g

groups = ['it/action_related', 'it/assignment_diagnostics', 'it/diagnostics', 'it/diagnostics/authored', 'it/inference_order', 'it/lint', 'it/spelling', 'read_after_write']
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
    src=src.replace('../../../../semantics/',str(g.rust/'semantics')+'/')
    src=src.replace('contract_syntax::parse(', 'crate::entry::parse(')
    src=src.replace('contract::testing::compile_snapshot(', 'crate::entry::compile_snapshot(')
    src=src.replace('env!("CARGO_MANIFEST_DIR")',json.dumps(str(g.rust/'contract/cli')))
    src=src.replace('contract::symbols_json(', 'crate::entry::symbols_json(')
    if group=='it/action_related':
        src=src.replace('let mut child = Command::new(', 'crate::entry::written("action-parameter.contract",&source); let mut child = Command::new(')
        src=src.replace('std::fs::write(&path, source).unwrap();','std::fs::write(&path, source).unwrap(); crate::entry::written(name,source);')
    if group=='it/assignment_diagnostics':
        src=src.replace('super::diagnostics::', 'super::observed_2::')
        assert groups[2]=='it/diagnostics'
    if group=='it/diagnostics':
        src=src.split('#[path = "diagnostics/authored.rs"]')[0].replace('Command::new(', 'Recorded::new(')
        src=src.replace('std::fs::write(&path, source).unwrap();','std::fs::write(&path, source).unwrap(); crate::entry::written(name,source);')
        src=src.replace('assert!(std::mem::size_of::<contract::CompileError>', 'println!("size\\t{}",std::mem::size_of::<contract::CompileError>()); assert!(std::mem::size_of::<contract::CompileError>')
        src+='\n'+(g.oracle/'process.rs').read_text()
    if group=='it/lint':
        ahead=(g.rust/'contract/cli/tests/it/ahead.rs').read_text().split('#[test]')[0]
        ahead=ahead.replace('contract::compile','crate::entry::compile')
        src=src.replace('super::ahead::','ahead::')+'\nmod ahead {\n'+ahead+'\n}\n'
    if group=='it/spelling':
        src=src.replace('fn check(name: &str, provenance: &str) {','fn check(name: &str, provenance: &str) {println!("name\\t{}\\t{}",crate::hex(name),crate::hex(provenance));')
        src=src.replace('if Property::from_author_name(p.name()) == Some(p) {','if Property::from_author_name(p.name()) == Some(p) {println!("motion\\t{}",crate::hex(p.name()));')
        src=src.replace('RENAMED_TOKENS.iter().take(13) {','RENAMED_TOKENS.iter().take(13) {println!("rename\\t{}\\t{}",crate::hex(old),crate::hex(new));')
    from supplement import probes
    extra,src=probes(src,group)
    names.extend(extra)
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
            assert count or any(line.startswith(('size\t','name\t','motion\t','rename\t','cli\t')) for line in rows.splitlines()),name
            step.update(case=name,calls=count)
            for filename in ['calls','answers']:
                shutil.copyfile(w/(filename+'.bin'),dest/(filename+str(i)+'.bin'))
            shutil.copyfile(w/(log+'.log'),dest/(str(i)+'.log'))
            results.append([group,name,i,count,status])
    (w/'observed.json').write_text(json.dumps(results,indent=2))
    print(len(results),'test bodies',sum(r[3] for r in results),'calls')
    return results
