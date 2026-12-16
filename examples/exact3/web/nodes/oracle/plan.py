"""Compare the actual plan adapter entries with the original Rust readers."""
import json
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
#[path="adapter_plan_view.rs"] mod plan_view;
use exact_kernel_style::PropId;
use exact_plan::{Opcode, StrId, NodesId, EventKind, NodesRow};
use plan::Plan;
mod nodes_adapter { pub fn detail(_: &str) {} }
'''
    for name in ['binding','hatch_word']:
        src+=function(original,name).replace('fn '+name,'fn rust_'+name)
    src+=function(root.joinpath('web/src/route_split.rs').read_text(),'literal_value')
    ids=(root/'web/src/idref.rs').read_text()
    src+=ids[ids.index('fn parent_arms('):ids.index('pub(crate) fn site_scope')].replace('pub(crate) fn arms(', 'fn rust_arms(')
    src+=function(ids,'parent').replace('fn parent(', 'fn rust_parent(')
    src+=function((root/'web/src/nodes.rs').read_text(),'reads_control')
    host=(root/'web/src/plan.rs').read_text()
    src+=Path('oracle/paths.rs').read_text().replace('HANDLER_BODY',
        host[host.index('pub(crate) fn handler('):host.index('    fn cached_routes(')])
    adapter+=Path('oracle/adapter/idref.rs').read_text()+Path('oracle/adapter/controls.rs').read_text()
    faults={}
    for name in ['binding','direct_string','hatch_word','arms','parent','event_mask']:
        body=function(adapter,name)
        src+=body
        wrong,n=re.subn(r'crate::webnodes_k::ffi::web_nodes_\w+\(.*?\.unwrap\(\);',
                        'crate::plan_view::NONE;',body,flags=re.S)
        if name=='event_mask':
            wrong=body[:body.index('    crate::webnodes_k')]+'    0\n}\n'
        elif name=='arms':
            assert n==1
            wrong=wrong.replace('let n=crate::plan_view::NONE;', 'let n=0_i64;')
        else:
            assert n==1
        faults[name]=wrong.replace('fn '+name,'fn skip_'+name)
    src+=''.join(faults.values())+Path('oracle/plan.rs').read_text()
    (work/'plan_oracle.rs').write_text(src)
    (work/'adapter_plan_view.rs').write_bytes(Path('../shared/adapter/plan_view.rs').read_bytes())
    exe=work/'plan_oracle'
    run('rustc','--edition=2021','-O','-Awarnings',work/'plan_oracle.rs',*args,
        '-L',work,'-lstatic=nodes','-o',exe)
    result=json.loads(run(exe))
    assert min(result[k] for k in ('code','strings','types'))>=1_000_000
    assert min(result[k] for k in ('properties','paths','events'))>0
    result['refused']=[]
    for name in faults:
        failure=run(exe,name,reject=True)
        assert 'assertion `left == right` failed' in failure,failure
        result['refused'].append(name)
    return result
