"""Use the upstream K startup driver and its own unchanged Rust carrier."""
from pathlib import Path
import json, os, shutil

def build(work,laser,run,report):
    names=['store/api/store','engine/api/model']
    names+=['engine/origin-start/'+name for name in ['path','refused','account','launch','run']]
    file=work/'ost.lsrk'
    file.write_text('\n'.join(Path('vendor',n+'.lsrk').read_text() for n in names))
    if (work/'ost').exists(): shutil.rmtree(work/'ost')
    result=json.loads(run([laser,'build',file,'--release','--lean','--emit-abi',work/'ost',
                      '--static-lib',work/'libost.a','--json'],rung=1))
    assert result['verification_mode']=='lean4'
    a=result['lean_approved']
    report['provider_lean']=dict(approved=a,residual=result['lean_total']-a)

def carrier(work,libs,paths,run):
    dest=work/'libexact_origin_start.rlib'
    src=Path('vendor/engine/origin-start/oracle/adapter/lib.rs').resolve()
    args=['rustc','--edition=2021','--crate-type=rlib','--crate-name=exact_origin_start',
          src,'-o',dest,'-Lnative=.', '-lstatic=ost']
    for name in ('collection_api','collection_door','engine_api','partition_writer','plan','store_api'):
        key='exact_'+name
        args+=['--extern',key+'='+str(libs[key])]
    for d in sorted(paths): args+=['-L','dependency='+str(d)]
    run(args,env=dict(os.environ,OST_LIB=str(work/'ost')))
    libs['exact_origin_start']=dest
