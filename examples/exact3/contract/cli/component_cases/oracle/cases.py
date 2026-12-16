"""Attach recorders to public inputs without patching any CLI library."""
import json
import os
from pathlib import Path
import re

import shutil
import group_runner as g

groups = ['compiled_components', 'compiled_components/generated_styles', 'compiled_components/reviewed', 'it/child_derive_costs', 'it/child_state_lifetime', 'it/compose', 'it/unused_components']
w = g.work

common=g.repo.parent/'corpus_cases/oracle'

def stage_group(group,module):
    src = (g.rust/('contract/cli/tests/'+group+'.rs')).read_text()
    names = re.findall(r'^ *#\[test\]\s*fn (\w+)\(',src,re.M)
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
    calls=names.copy()
    if group=='it/compose':
        body=src.split('fn a_view_when_and_a_state_as_name_the_contract_form()')[1].split('\n}')[0]
        probe=''
        for ident in ['state_as','count_as','derive_as']:
            tail=body[body.index('let '+ident+' ='):]
            probe+=tail[:tail.index('let error =')]+'let _=crate::entry::compile('+ident+');\n'
        src+='\nfn probe_state_annotations(){'+probe+'}\n'
        names.append('probe_state_annotations')
        calls.append('probe_state_annotations')
    if group=='compiled_components':
        src=src.replace('#[path = "support/core_runner.rs"]\npub(crate) mod exact_runner;', 'use crate::exact_runner;')
        src=src.replace('#[path = "compiled_components/reviewed.rs"]\nmod reviewed;', '#[path="reviewed.rs"] pub mod reviewed;')
        src=src.replace('contract::load_program(', 'crate::entry::load_program(')
        src=src.replace('Ok(plan) => Outcome::Accepted(plan),','Ok(plan) => {println!("paired\\t{}",plan.encode().iter().map(|b|format!("{b:02x}")).collect::<String>());Outcome::Accepted(plan)},')
        src=src.replace('Err(e) => Outcome::Refused(e.id),','Err(e) => {println!("refusal\\t{}",e.id);Outcome::Refused(e.id)},')
    if group.startswith('compiled_components/'):
        src=src.replace('std::fs::write(', 'crate::entry::observed_write(')
        for name,call in zip(names,calls):
            src=src.replace('fn '+name+'()', 'pub(crate) fn '+name+'()')
        prefix='crate::observed_0::reviewed::'
        if group.endswith('reviewed'):
            src=src.replace('mod checks {','pub mod checks {').replace('mod generated_styles;','pub mod generated_styles;')
            nested=src.split('#[path = "generated_styles.rs"]')[0].split('mod checks {')[1].split('\n}\n')[0]
            calls=[prefix+('checks::' if 'fn '+name+'()' in nested else '')+name for name in names]
        else:
            src=src.replace('use crate::{boot,','use crate::observed_0::{boot,').replace('crate::lower_both(', 'crate::observed_0::lower_both(')
            calls=[prefix+'generated_styles::'+name for name in names]
        (w/(group.split('/')[-1]+'.rs')).write_text(src)
        src=''
    if group=='it/child_derive_costs':
        fixture=(g.rust/'contract/cli/tests/it/diagnostics.rs').read_text()
        fixture=fixture[fixture.index('pub(super) struct App'):fixture.index('\n}\n',fixture.index('impl Drop for App'))+3]
        src=src.replace('use super::diagnostics::App;', 'use std::{path::PathBuf,process::{Command,Output}};\n'+fixture)
    dispatcher='\npub fn cases() {match std::env::args().nth(1).as_deref(){\n'
    for name,call in zip(names,calls):
        dispatcher+=f'Some("{name}")=>{{crate::case("{name}");{call}()}},\n'
    (w/(module+'.rs')).write_text(src+dispatcher+'_=>unreachable!()}}\n')
    return names


def collect():
    from case_runner import build
    all_names=build(w,common,stage_group,groups,('contract_analyze',))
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
