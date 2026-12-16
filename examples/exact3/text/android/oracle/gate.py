import json, os, platform, subprocess, sys, re, hashlib
from pathlib import Path

out = Path(os.environ['TMPDIR'])
tree = Path(os.environ.get('RUST_TREE', '.'))
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
e = dict(ok=False, host=platform.platform())
def run(*args, cwd=out, **kw):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True,**kw)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout

def rust():
    log = run('cargo','build','--release','--offline','--locked','-p','exact-text-android','-p','exact-text','--message-format=json',cwd=tree)
    libs = {d['target']['name']:Path(f) for d in map(json.loads,log.splitlines())
            if d['reason']=='compiler-artifact' for f in d['filenames'] if f.endswith('.rlib')}
    return ['rustc','--edition=2024','-O','-Cpanic=abort',*[f'-Ldependency={p.parent}' for p in libs.values()],
            *[f'--extern={n}={libs[n]}' for n in ('exact_text_android','exact_layout','exact_text')]]

def harvest():
    run(*rust(),Path('oracle/make.rs').resolve(),'-o','make')
    data=run(out/'make')
    path=Path('oracle/clusters.jsonl')
    if mode=='harvest': path.write_text(data)
    assert path.read_text()==data

def suite():
    code=''
    for n,row in enumerate(Path('oracle/clusters.jsonl').read_text().splitlines()):
        rtl,v,w=json.loads(row)
        code+=f'\npub fn test_ta_cluster_{n}() -> bool:\n\tvar g: FixedArray[u32, {max(1,len(v))}]=fixed_new()\n'
        for i,x in enumerate(v): code+=f'\tg[{i}]={x}\n'
        code+=f'\tlet n=ta_monotone(edit glyphs: g.as_mut_slice().take_mut({len(v)}), rtl: {str(rtl).lower()})\n'
        code+=f'\treturn n=={len(v)}'+''.join(f' and g[{i}]=={x}' for i,x in enumerate(w))+'\n'
    return code

def test(code):
    src=out/'replay.lsrk'
    src.write_text(code)
    r=json.loads(run(laser,'test',src,'--json'))
    assert r['ok'] and r['passed'] and r['entry_errors']==0 and len(r['entries'])==1
    assert r['entries'][0]['status']=='complete' and len(r['entries'][0]['tests'])==r['passed']
    assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    return {k:r[k] for k in ('arms','passed','failed')}

def main():
    src=Path('clusters.lsrk').read_text()
    if mode=='replay': print(test(src+suite())); return
    path=out/'android.lsrk'
    path.write_text(src)
    e['rung1']={'commands':['laser verify android.lsrk --lean --json','laser build android.lsrk --release --lean --emit-abi . --static-lib libandroid.a']}
    v=json.loads(run(laser,'verify',path,'--lean','--json'))
    assert v['ok'] and v['lean_certify_ok']
    a,t=v['lean_approved_sites'],v['lean_total_sites']
    e['rung1'].update(approved=a,residual=t-a)
    run(laser,'build',path,'--release','--lean','--emit-abi',out,'--static-lib',out/'libandroid.a')
    if mode=='build': return
    version=run(laser,'--version').strip()
    e.update(compiler=version,compiler_pin=re.search(r'git=(\w+)',version)[1],
             exact3_pin=os.environ['EXACT3_PIN'],rustc=run('rustc','--version',cwd=tree).strip())
    assert e['compiler_pin']==os.environ['K_PIN']
    harvest()
    tests=suite()
    e['rung2']=dict(commands=['cargo build --release --offline --locked -p exact-text-android -p exact-text',
                                'rustc -O oracle/make.rs && ./make','laser test replay.lsrk --json'],**test(src+tests))
    mutant=out/'mut.lsrk'
    mutant.write_text(src.replace('if not rtl:', 'if rtl:')+tests)
    m=subprocess.run([laser,'test',mutant,'--json'],cwd=out,capture_output=True,text=True)
    assert m.returncode==1 and json.loads(m.stdout)['failed']>0
    e['rung2']['rejected']=['reverse direction']
    e['ok']=True
    print(e)

if __name__=='__main__':
    try: main()
    finally:
        if mode=='check': Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
