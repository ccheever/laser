"""Build a single Rust observer with one private module per source file."""
import json
from pathlib import Path
import group_runner as g

def devcompile(w, name, extra):
    messages=[json.loads(line) for line in (w/'dev.log').read_text().splitlines() if line.startswith('{')]
    deps=extra+('exact_forma','exact_motion','contract','contract_lower','contract_types','contract_syntax','exact_plan','exact_core_eval','serde_json','exact_core_engine','exact_core_link','exact_core_plan','exact_data_seam','exact_engine_api','exact_kernel_style','exact_origin_state','exact_plan_analysis','exact_plan_kernel_helpers','exact_plan_observe','exact_route')
    cmd=['--edition=2024','-Cstrip=debuginfo','observe.rs','-o',name]
    dirs=set()
    found={}
    for m in messages:
        if m.get('reason')!='compiler-artifact': continue
        for file in m['filenames']:
            if file.endswith(('.rlib','.so')):dirs.add(str(Path(file).parent))
            dep=m['target']['name']
            if dep=='serde' and 'alloc' not in m['features']:continue
            if dep in deps and file.endswith('.rlib'):found[dep]=file
    for dep in deps:
        cmd.extend(['--extern',dep+'='+found[dep]])
    for d in sorted(dirs):
        cmd.extend(['-L','dependency='+d])
    (w/'dev.args').write_text('\n'.join(cmd)+'\n')
    g.run(2,'compile_observer',['rustc','@dev.args'])


def build(w,common,stage,groups,extra=(),runner=None):
    names={}
    modules=[]
    arms=[]
    for i,group in enumerate(groups):
        module='observed_'+str(i)
        names[group]=stage(group,module)
        f=w/(module+'.rs')
        body=f.read_text()
        assert body.count('pub fn cases() {match std::env::args()')==1
        f.write_text(body.replace('pub fn cases() {match std::env::args()', 'pub fn cli_observed_case() {match std::env::args()'))
        modules.append(f'mod {module};')
        arms.append(f'Some("{group}")=>{module}::cli_observed_case(),')
    original=(common/'observe.rs').read_text()
    assert original.count('mod cases;')==1
    entry='fn dispatch(){match std::env::args().nth(2).as_deref(){' + ''.join(arms)+'_=>unreachable!()}}'
    body=original.replace('mod cases;', '\n'.join(modules+[entry])).replace('cases::cases();','dispatch();')
    root=runner or g.rust/'contract/cli/tests/support/core_runner.rs'
    support=f'#[path="{root}"] mod exact_runner;\nmod warnings;\n'
    helpers=(g.rust/'contract/cli/tests/it/warnings.rs').read_text()
    helper=helpers[:helpers.index('\n}\n')+3].replace('contract::compile_warned','crate::entry::compile_warned')
    if 'it/search_tab' in groups:
        start=helpers.index('pub(crate) fn tabs(')
        helper+=helpers[start:helpers.index('\n}\n',start)+3]
    (w/'warnings.rs').write_text(helper)
    if 'it/svg' in groups or 'it/styles_rows' in groups:
        original=(g.rust/'contract/cli/tests/it/diagnostics.rs').read_text()
        fixture=original[original.index('pub(super) struct App'):original.index('\n}\n',original.index('impl Drop for App'))+3]
        support+='mod diagnostics {use std::{path::PathBuf,process::{Command,Output}};\n'+fixture+'\n}\n'
    (w/'observe.rs').write_text(support+body)
    devcompile(w,'observer',extra)
    return names
