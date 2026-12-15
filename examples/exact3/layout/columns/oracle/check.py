from pathlib import Path
import os,json,platform,subprocess,shlex,sys
root=Path(os.environ['LANE_ROOT'])
s=root/'scratch'
rust=root/'rust'
laser=os.environ['LASER']
e=dict(rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',compiler_pin=(Path(os.environ['KPORT'])/'compiler-pin').read_text().strip(),host=platform.platform(),rung1={},rung2={},rung3={})
def run(r,*args,cwd=s,fail=False,**kw):
    cmd=shlex.join(map(str,args)).replace(str(root),'$LANE_ROOT').replace(laser,'$LASER')
    e['rung'+str(r)].setdefault('commands',[]).append(cmd)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,**kw)
    if bool(p.returncode)!=fail: raise RuntimeError(cmd+'\n'+p.stdout[-3000:])
    return p.stdout

def build_oracle():
    log=run(2,'cargo','build','--offline','--locked','--release','-p','exact-layout-columns','--message-format=json',cwd=rust)
    libs={a['target']['name']:Path(f) for line in log.splitlines() if line.startswith('{') for a in [json.loads(line)] if a['reason']=='compiler-artifact' for f in a['filenames'] if f.endswith('.rlib')}
    opts=['--edition=2024','-Copt-level=3','-Cpanic=abort',*sorted({'-Ldependency='+str(p.parent) for p in libs.values()})]
    for name in ['exact_layout','exact_layout_columns','exact_layout_block']:
        opts+=['--extern',name+'='+str(libs[name])]
    run(2,'rustc',*opts,Path('oracle/trace.rs').resolve(),'-o',s/'trace',cwd=rust)
    return run(2,s/'trace')

def replay(rows):
    test="""pub fn test_lc_admit() -> bool:
\tfacets no_gc, fuel
\tvar c: FixedArray[u32,4]=fixed_new()
"""
    for a,n,f,b,t,left,spent in map(str.split,rows.splitlines()):
        test+=f"""\tc[0]={a}
\tc[1]=0
\tc[2]={b}
\tc[3]=0
\tif lc_intrinsic_step(edit cursor: c.as_mut_slice(), children: {n}, flags: {f})!={t} or c[2]!={left} or c[3]!={spent}: return false
"""
    return test+'\treturn true\n'

def main():
    rows=build_oracle()
    Path('oracle/admission.txt').write_text(rows)
    e['rung2']['visits']=len(rows.splitlines())
    body='\n'.join(Path(x+'.lsrk').read_text() for x in ['vendor/layout/api/shared','vendor/layout/unit/lib','vendor/layout/api/core/budget','tracks','types','tree','input','lib','intrinsic','record','edges','scope','scan','pieces','cut','balance','positioned_flow','frame'])
    (s/'columns.lsrk').write_text(body)
    v=json.loads(run(1,laser,'verify','columns.lsrk','--lean','--json'))
    assert v['ok'] and v['lean_certify_ok']
    e['rung1'].update(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'])
    (s/'columns.lsrk').write_text(body+'\n'+Path('owner.lsrk').read_text())
    run(1,laser,'build','columns.lsrk','--lean','--release','--owner','LcSolver','--emit-abi','.','--static-lib','libcolumns.a')
    tests=body+'\n'+replay(rows)
    for mut in [False,True]:
        (s/'test.lsrk').write_text(tests.replace('(flags&15)==9','(flags&15)==8') if mut else tests)
        result=json.loads(run(2,laser,'test','test.lsrk','--json',fail=mut))
        print(result)
        if mut:
            assert result['failed']>0
            e['rung2']['mutations']=1
        else:
            assert result['ok'] and result['passed'] and len(result['arms'])==3
            e['rung2'].update({k:result[k] for k in ['passed','failed','arms']})
    from integration import install,suite
    work=install(s,rust)
    for name in ['exact-layout-columns','exact-layout-block']:
        e['rung3'][name]=suite(run,s,work,name,name=='exact-layout-columns')
try:
    main()
except Exception as err:
    e['failure']=str(err)
    raise
finally:
    Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
