from pathlib import Path as P
import os, sys, json, platform, subprocess, shutil, re, shlex
env=os.environ
work=P(env['TMPDIR'])
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
stage={'commands':[]}
report=dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform(), rung1=stage)

def run(*args, reject=False, **kw):
    cmd=shlex.join(str(a) for a in args)
    for key in ['TMPDIR','LASER','RUST_TREE','CARGO_TARGET_DIR']:
        if env.get(key): cmd=cmd.replace(env[key],'$'+key)
    stage['commands'].append(cmd)
    print(cmd[:150],flush=True)
    p=subprocess.run(args,text=True,capture_output=True,**kw)
    if bool(p.returncode)!=reject: raise RuntimeError(cmd+'\n'+p.stdout[-3000:]+p.stderr[-3000:])
    return p.stdout

def harvest():
    src=P(env['RUST_TREE'])/'web/src'
    for name,path,fn in [('each','resource','each_runtime'),('replace','events','replace_once')]:
        data=(src/(path+'.rs')).read_text()
        i=data.index('pub(crate) fn '+fn+'(')
        (work/(name+'.rs')).write_text(data[i:data.index('\n}',i)+2]+'\n')
    shutil.copy('oracle/hooks.rs',work)
    run('rustc','--edition=2021',work/'hooks.rs','-o',work/'hooks')
    vectors=run(work/'hooks')
    path=P('oracle/hooks.tsv')
    if mode=='harvest': path.write_text(vectors)
    assert path.read_text()==vectors

def lit(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in s)+'"'

def tests():
    for i,line in enumerate(P('oracle/hooks.tsv').read_text().splitlines()):
        flat,scoped,s,code,data=line.split('\t')
        s,data=map(bytes.fromhex,[s,data])
        code=int(code)
        n=code if code>=0 else len(s)+128
        test=f'''pub fn test_web_resources_each_{i}() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,{max(n,1)}]=fixed_new()
\tlet source={lit(s)}
\tlet got=web_resource_each_runtime(source:, flat: {flat}, scoped: {scoped}, edit dst: buf.as_mut_slice().take_mut({n}))
\tif got!={code}: return false
'''
        if code>0:
            test+=f'''\tif not buf.as_slice().eq_at(0,{lit(data)}): return false
\treturn web_resource_each_runtime(source:, flat: {flat}, scoped: {scoped}, edit dst: buf.as_mut_slice().take_mut({n-1}))==-1
'''
        else: test+='\treturn true\n'
        yield test
    yield '''pub fn test_web_resources_bad_input() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,1]=fixed_new()
\tif web_resource_each_runtime(source: b"\\xff", flat: 0, scoped: 0, edit dst: buf.as_mut_slice())!=-2: return false
\tif web_resource_each_runtime(source: b"", flat: 2, scoped: 0, edit dst: buf.as_mut_slice())!=-3: return false
\treturn web_resource_each_runtime(source: b"", flat: 0, scoped: 2, edit dst: buf.as_mut_slice())==-3
'''

def main():
    global stage
    for p in P('vendor/base/006').glob('*.lsrk'): shutil.copy(p,work)
    src=work/'webresources.lsrk'
    body='\n'.join(p.read_text() for p in sorted(P('.').glob('*.lsrk')))
    src.write_text(body)
    if mode in ('check','harvest','bench'):
        report['rustc']=run('rustc','--version').strip()
        harvest()
    if mode!='replay':
        for target in ['native64','wasm32']:
            result=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
            assert result['ok'] and result['lean_certify_ok'] and result['verification_mode']=='lean4'
            approved=result['lean_approved_sites']
            stage[target]=dict(approved=approved,residual=result['lean_total_sites']-approved)
        run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libresources.a')
        run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'resources.wasm')
    if mode=='bench':
        shutil.copy('oracle/bench.rs',work)
        run('rustc','--edition=2021','-O',work/'bench.rs','-L',work,'-lstatic=resources','-o',work/'bench')
        samples=run(work/'bench')
        print(samples)
        P('baseline.txt').write_text(samples)
        return
    stage=report['rung2']={'commands':[]}
    replay=work/'replay.lsrk'
    cases=list(tests())
    for file in sorted(P('oracle').glob('*.lsrk')):
        cases.extend('pub fn test_web_'+t for t in file.read_text().split('pub fn test_web_')[1:])
    replay.write_text(body+'\n'+'\n'.join(cases))
    result=json.loads(run(laser,'test',replay,'--json','--pilot-fuel','200000000'))
    assert result['ok'] and result['passed']==len(cases) and result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'],arms=result['arms'])
    print(result,flush=True)
    if mode=='replay': return
    bad=work/'fault.lsrk'
    bad.write_text(body.replace('hit!=n','hit==n',1)+'\n'+cases[3])
    assert not json.loads(run(laser,'test',bad,'--json','--pilot-fuel','200000000',reject=True))['ok']
    stage['mutations_refused']=1

try:
    main()
except Exception as e:
    report['failure']=str(e)
    raise
finally:
    if mode in ('check','harvest'): P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
