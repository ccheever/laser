"""Check the real adapter paths by returning an incorrect binding result."""
import re, shutil
from group_runner import run, work, oracle, evidence

def controls(modules):
    entries=[]
    links=[]
    for name in modules:
        links.append(f'#[path="probe_abi_{name}.rs"] pub mod {name};')
        code=(work/'abi'/(name+'.rs')).read_text()
        def intercept(m):
            entry=m[1]
            if name=='reader' and entry!='cli_package_query': return m[0]
            default={'cli_json_holds':'false','cli_is_json':'false','cli_capture_begin':'1',
                     'cli_placed':'-1'}.get(entry,'0')
            if entry=='cli_package_query':
                ops=[0,1,2,3,4,5,7,8,9]
                entries.extend(f'{entry}_{v}' for v in ops)
                return m[0]+'\n    if crate::skip(&format!("cli_package_query_{op}")) {return Ok(0);}'
            entries.append(entry)
            return m[0]+f'\n    if crate::skip("{entry}") {{return Ok({default});}}'
        code=re.sub(r'pub fn (cli_\w+)\([^{}]*?\{',intercept,code)
        (work/f'probe_abi_{name}.rs').write_text(code)
    assert len(entries)==19 and len(set(entries))==len(entries)
    (work/'probe_modules.rs').write_text('\n'.join(links))
    for module in ['json','permissions','reader','files','placed']:
        shutil.copyfile(oracle/f'adapter/{module}.rs',work/f'probe_{module}.rs')
    plan=(oracle/'placed.rs').read_text()
    fixture=plan[plan.index('    let property='):plan.index('    let binding=')]
    (work/'probe_plan.rs').write_text('''{use exact_kernel_style::PropId;
        use exact_plan::BindingKind;
    '''+fixture.replace('super::views::placed(','placed(')+'}')
    shutil.copyfile(oracle/'probe.rs',work/'probe.rs')
    args=(work/'readers.args').read_text().replace('readers.rs\n-o\nreaders\n','probe.rs\n-o\nprobe\n')
    args+='--extern\n'+(work/'files.args').read_text().splitlines()[-1]+'\n'
    (work/'probe.args').write_text(args)
    run(2,'compile_probe',['rustc','@probe.args'])
    run(2,'probe',['./probe'],SKIP_ENTRY='')
    for entry in entries:
        output=run(2,'skip_'+entry,['./probe'],exits=(101,),SKIP_ENTRY=entry)
        assert 'panicked at' in output
    evidence['binding_controls']=entries
