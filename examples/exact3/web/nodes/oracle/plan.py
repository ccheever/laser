"""Compare the actual plan adapter entries with the original Rust readers."""
import json
import os
import re
from pathlib import Path

def check(work,root,run):
    artifacts=run('cargo','build','--locked','--offline','--message-format=json',
                  '-p','exact-plan','-p','exact-kernel-style',cwd=root)
    args=[]
    for line in artifacts.splitlines():
        if not line.startswith('{'): continue
        msg=json.loads(line)
        if msg['reason']!='compiler-artifact': continue
        name=msg['target']['name']
        for path in msg['filenames']:
            if path.endswith('.rlib'):
                args.extend(['-L','dependency='+str(Path(path).parent)])
                if name in ('exact_plan','exact_kernel_style'):
                    args.extend(['--extern',name+'='+path])
    def function(src,name):
        i=src.index('fn '+name+'(')
        return src[i:src.index('\n}',i)+2]+'\n'
    original=(root/'web/src/props.rs').read_text()
    adapter=Path('oracle/adapter/props.rs').read_text()
    src='''#[path="webnodes.rs"] mod webnodes_k;
mod plan_view;
use exact_kernel_style::PropId;
mod nodes_adapter { pub fn detail(_: &str) {} }
'''
    for name in ['binding','hatch_word']:
        src+=function(original,name).replace('fn '+name,'fn rust_'+name)
    src+=function(root.joinpath('web/src/route_split.rs').read_text(),'literal_value')
    faults={}
    for name in ['binding','direct_string','hatch_word']:
        body=function(adapter,name)
        src+=body
        wrong,n=re.subn(r'crate::webnodes_k::ffi::web_nodes_\w+\(.*?\.unwrap\(\);',
                        'crate::plan_view::NONE;',body,flags=re.S)
        assert n==1
        faults[name]=wrong.replace('fn '+name,'fn skip_'+name)
    src+=''.join(faults.values())+Path('oracle/plan.rs').read_text()
    (work/'plan_oracle.rs').write_text(src)
    (work/'plan_view.rs').write_bytes(Path('../shared/adapter/plan_view.rs').read_bytes())
    exe=work/'plan_oracle'
    run('rustc','--edition=2021','-O','-Awarnings',work/'plan_oracle.rs',*args,
        '-L',work,'-lstatic=nodes','-o',exe)
    result=json.loads(run(exe))
    assert result['code']>=1000000 and result['properties']>0
    result['refused']=[]
    for name in faults:
        failure=run(exe,name,reject=True)
        assert 'assertion `left == right` failed' in failure,failure
        result['refused'].append(name)
    return result
