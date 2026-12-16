"""Refuse skips and replaced K responses one ABI entry at a time."""
import os,re,json,subprocess
from pathlib import Path

def instrument(code,keys):
    for key in keys:
        marker='    let st = unsafe { laser_'+key+'('
        assert code.count(marker)==1,key
        start=code.index(marker)
        end=code.index('    Ok(out_ret)',start)
        bad='1'
        if key in ['cl_styles_fold_next','cl_component_tier_compiles_frames','cl_component_tier_compiles_defs','cl_styles_fold_grow','cl_cx_stops','cl_styles_class_find','cl_package_line']:
            bad='Default::default()'
        if key in ['cl_entry_child','cl_entry_prepare','cl_entry_revisit']: bad='u32::MAX'
        if key=='cl_finish_lower_result': bad='4294967296'
        def change(kind):
            return f'''    if std::env::var("ENTRY_FAULT").as_deref()==Ok("{kind}_{key}") {{
        eprintln!("fault {kind}_{key}");
        return Ok({bad});
    }}
'''
        code=code[:start]+change('skip')+code[start:end]+change('replace')+code[end:]
    return code

def controls(root,keys,run,work):
    with (root/'lib.rs').open('a') as f:
        f.write((Path(__file__).parent/'probe.rs').read_text())
    text=run('cargo','test','--offline','--locked','-p','contract-lower','--lib',
             '--no-run','--message-format=json',cwd=root.parent)
    (exe,)=[json.loads(line)['executable'] for line in text.splitlines()
            if line.startswith('{') and json.loads(line).get('executable')]
    cmd=[exe,'--exact','entry_adapter_probes','--nocapture']
    os.environ.pop('ENTRY_TRACE',None)
    assert '1 passed' in run(*cmd,cwd=root.parent)
    refused=[]
    for key in keys:
        for kind in ('skip','replace'):
            name=kind+'_'+key
            p=subprocess.run(cmd,cwd=root.parent,env=dict(os.environ,ENTRY_FAULT=name),
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=30)
            (work/(name+'.log')).write_text(p.stdout)
            assert p.returncode and 'fault '+name in p.stdout and 'panicked at' in p.stdout,(name,p.stdout)
            refused.append(name)
    return refused
